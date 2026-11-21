use std::sync::{Arc, Mutex};

use rusqlite::Connection;

use crate::error::PluginError;
use crate::files::{ApprovedFile, ApprovedFiles};
use crate::hosts::{ApprovedHost, ApprovedHosts};
use crate::jobs::JobProgress;
use crate::secrets::SecretStore;
use crate::web_task::{WebTask, WebTaskFailed, WebTaskReply, WebTasks};

/// What core hands a plugin for one call: its own database, its own secrets,
/// and files the user picked. A plugin never gets a raw path or another
/// plugin's data.
#[derive(Clone)]
pub struct PluginContext {
    plugin_id: String,
    db: Arc<Mutex<Connection>>,
    secrets: Arc<dyn SecretStore>,
    files: Arc<dyn ApprovedFiles>,
    hosts: Arc<dyn ApprovedHosts>,
    progress: Arc<dyn JobProgress>,
    web: Arc<dyn WebTasks>,
    /// The day this app runs on, shared with the app that made the context.
    today: AppDay,
    /// Kept alive for as long as this context or a copy of it lives: core
    /// counts the plugin in use until it drops, so a delete waits (SEC-101).
    _in_use: Option<Arc<dyn std::any::Any + Send + Sync>>,
}

/// The fixed day one app runs on, `YYYY-MM-DD`, or None for the clock's.
/// Each app holds its own, and every context it makes shares it, so apps in
/// one process never share a day (37g).
#[derive(Debug, Clone, Default)]
pub struct AppDay(Arc<Mutex<Option<String>>>);

impl AppDay {
    /// The day, or None for the clock's.
    pub fn get(&self) -> Option<String> {
        self.0.lock().ok().and_then(|day| day.clone())
    }

    /// Run on a fixed day, or on the clock's with None.
    pub fn set(&self, day: Option<String>) {
        if let Ok(mut held) = self.0.lock() {
            *held = day;
        }
    }
}

impl PluginContext {
    /// A plugin's handle to its own database, files, jobs, and keychain
    /// entries, made by core for one plugin and nothing wider.
    pub fn new(
        plugin_id: String,
        db: Arc<Mutex<Connection>>,
        secrets: Arc<dyn SecretStore>,
        files: Arc<dyn ApprovedFiles>,
        hosts: Arc<dyn ApprovedHosts>,
        progress: Arc<dyn JobProgress>,
        web: Arc<dyn WebTasks>,
    ) -> Self {
        Self {
            plugin_id,
            db,
            secrets,
            files,
            hosts,
            progress,
            web,
            today: AppDay::default(),
            _in_use: None,
        }
    }

    /// The same context, holding `token` until its last copy drops. Core
    /// uses it to know a plugin is in use (SEC-101).
    pub fn holding(mut self, token: Arc<dyn std::any::Any + Send + Sync>) -> Self {
        self._in_use = Some(token);
        self
    }

    /// The same context on its app's day, as core gives one (37g).
    pub fn with_today(mut self, today: AppDay) -> Self {
        self.today = today;
        self
    }

    /// The fixed day this app runs on, `YYYY-MM-DD`, when it has one, as
    /// tests and a debug app's start day set (D-WF-045, 37g).
    pub fn today(&self) -> Option<String> {
        self.today.get()
    }

    /// The server the user approved for a `user_entered` host line, if any.
    pub fn host(&self, host_id: &str) -> Result<Option<ApprovedHost>, PluginError> {
        self.hosts.host(&self.plugin_id, host_id)
    }

    /// The name and size of a file the user picked. There is no path.
    pub fn file(&self, key: &str) -> Result<Option<ApprovedFile>, PluginError> {
        self.files.info(&self.plugin_id, key)
    }

    /// Read-only handles for every file under the key, in list order.
    pub fn open_file(&self, key: &str) -> Result<Vec<std::fs::File>, PluginError> {
        self.files.open(&self.plugin_id, key)
    }

    /// Every file chosen under the key, in the order they were chosen.
    pub fn files(&self, key: &str) -> Result<Vec<ApprovedFile>, PluginError> {
        self.files.list(&self.plugin_id, key)
    }

    /// Read-only handles for the named entries under the key, in that order.
    pub fn open_entries(
        &self,
        key: &str,
        entries: &[u32],
    ) -> Result<Vec<std::fs::File>, PluginError> {
        self.files.open_entries(&self.plugin_id, key, entries)
    }

    /// The chosen files' exports' other files beside them, not chosen yet.
    pub fn offered_files(&self, key: &str) -> Result<Vec<crate::files::OfferedFile>, PluginError> {
        self.files.offered(&self.plugin_id, key)
    }

    /// Write the file the user picked in a save dialog under this key, whole
    /// or not at all: `write` fills its `.part`, which replaces the file when
    /// `write` succeeds and is removed when it fails.
    pub fn save_file<T>(
        &self,
        key: &str,
        write: impl FnOnce(&mut std::fs::File) -> Result<T, PluginError>,
    ) -> Result<T, PluginError> {
        let out = self.files.create(&self.plugin_id, key, false)?;
        self.whole(key, None, out, write)
    }

    /// Write one file into the folder the user picked under this key, whole
    /// or not at all, as [`Self::save_file`] does.
    pub fn save_in_folder<T>(
        &self,
        key: &str,
        name: &str,
        write: impl FnOnce(&mut std::fs::File) -> Result<T, PluginError>,
    ) -> Result<T, PluginError> {
        let out = self.files.create_in(&self.plugin_id, key, name)?;
        self.whole(key, Some(name), out, write)
    }

    /// Run `write` on the `.part`, then commit it, or discard it on any error.
    fn whole<T>(
        &self,
        key: &str,
        name: Option<&str>,
        mut out: std::fs::File,
        write: impl FnOnce(&mut std::fs::File) -> Result<T, PluginError>,
    ) -> Result<T, PluginError> {
        let done = write(&mut out).and_then(|value| {
            drop(out);
            self.files.commit(&self.plugin_id, key, name)?;
            Ok(value)
        });
        if done.is_err() {
            // The write's own error is the one to report.
            let _ = self.files.discard(&self.plugin_id, key, name);
        }
        done
    }

    /// Open the `.part` of the save target under this key, for a write that
    /// spans calls, such as a resumable save. Finish with
    /// [`Self::commit_file`] or [`Self::discard_file`].
    pub fn create_file(&self, key: &str, append: bool) -> Result<std::fs::File, PluginError> {
        self.files.create(&self.plugin_id, key, append)
    }

    /// Replace the save target with its complete `.part`.
    pub fn commit_file(&self, key: &str) -> Result<(), PluginError> {
        self.files.commit(&self.plugin_id, key, None)
    }

    /// Remove the save target's `.part`, leaving the target as it was.
    pub fn discard_file(&self, key: &str) -> Result<(), PluginError> {
        self.files.discard(&self.plugin_id, key, None)
    }

    /// Tell the shell how far the current job has got.
    pub fn report(&self, done: u64, total: u64, message: &str) {
        self.progress.report(done, total, message);
    }

    /// Run one fixed request to Claude with its web tools (APP-44). Core checks
    /// the task's tool line, holds the key, and counts the spend.
    pub fn web_task(&self, task: &WebTask) -> Result<WebTaskReply, WebTaskFailed> {
        self.web.run(&self.plugin_id, task)
    }

    pub fn plugin_id(&self) -> &str {
        &self.plugin_id
    }

    /// Run `f` with this plugin's database, holding its lock.
    pub fn with_db<T>(
        &self,
        f: impl FnOnce(&Connection) -> Result<T, PluginError>,
    ) -> Result<T, PluginError> {
        let conn = self.db.lock().map_err(|_| PluginError::StorageLock)?;
        f(&conn)
    }

    /// Run `f` in one transaction on this plugin's database: every write
    /// lands together, with one sync, or none does. Use it for any write of
    /// more than one row (PERF-002).
    pub fn with_tx<T>(
        &self,
        f: impl FnOnce(&Connection) -> Result<T, PluginError>,
    ) -> Result<T, PluginError> {
        let conn = self.db.lock().map_err(|_| PluginError::StorageLock)?;
        let tx = conn.unchecked_transaction()?;
        let out = f(&tx)?;
        tx.commit()?;
        Ok(out)
    }

    pub fn secret(&self, key: &str) -> Result<Option<String>, PluginError> {
        Ok(self.secrets.get(&self.service(), key)?)
    }

    pub fn set_secret(&self, key: &str, value: &str) -> Result<(), PluginError> {
        Ok(self.secrets.set(&self.service(), key, value)?)
    }

    /// A secret saved for an approved server. It comes back only while that
    /// server is still the approved one, so a restored backup that names
    /// another server never gets it (SEC-TRUST).
    pub fn server_secret(&self, host_id: &str, key: &str) -> Result<Option<String>, PluginError> {
        let (Some(server), Some(saved)) = (self.host(host_id)?, self.secret(key)?) else {
            return Ok(None);
        };
        Ok(saved
            .split_once('\n')
            .filter(|(for_server, _)| *for_server == server_tag(&server))
            .map(|(_, secret)| secret.to_owned()))
    }

    /// Save a secret for the server approved under `host_id`.
    pub fn set_server_secret(
        &self,
        host_id: &str,
        key: &str,
        value: &str,
    ) -> Result<(), PluginError> {
        let server = self
            .host(host_id)?
            .ok_or_else(|| PluginError::Other("That server is not approved.".into()))?;
        self.set_secret(key, &format!("{}\n{value}", server_tag(&server)))
    }

    pub fn delete_secret(&self, key: &str) -> Result<(), PluginError> {
        Ok(self.secrets.delete(&self.service(), key)?)
    }

    fn service(&self) -> String {
        format!("freeorbit.{}", self.plugin_id)
    }
}

/// How a saved secret names its server.
fn server_tag(server: &ApprovedHost) -> String {
    format!("{}:{}", server.host, server.port)
}
