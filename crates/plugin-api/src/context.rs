use std::sync::{Arc, Mutex};

use rusqlite::Connection;

use crate::error::PluginError;
use crate::files::{ApprovedFile, ApprovedFiles};
use crate::hosts::{ApprovedHost, ApprovedHosts};
use crate::jobs::JobProgress;
use crate::secrets::SecretStore;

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
}

impl PluginContext {
    pub fn new(
        plugin_id: String,
        db: Arc<Mutex<Connection>>,
        secrets: Arc<dyn SecretStore>,
        files: Arc<dyn ApprovedFiles>,
        hosts: Arc<dyn ApprovedHosts>,
        progress: Arc<dyn JobProgress>,
    ) -> Self {
        Self {
            plugin_id,
            db,
            secrets,
            files,
            hosts,
            progress,
        }
    }

    /// The server the user approved for a `user_entered` host line, if any.
    pub fn host(&self, host_id: &str) -> Result<Option<ApprovedHost>, PluginError> {
        self.hosts.host(&self.plugin_id, host_id)
    }

    /// The name and size of a file the user picked. There is no path.
    pub fn file(&self, key: &str) -> Result<Option<ApprovedFile>, PluginError> {
        self.files.info(&self.plugin_id, key)
    }

    /// Read-only handles for that file, in part order.
    pub fn open_file(&self, key: &str) -> Result<Vec<std::fs::File>, PluginError> {
        self.files.open(&self.plugin_id, key)
    }

    /// Write to the file the user picked in a save dialog under this key.
    pub fn create_file(&self, key: &str, append: bool) -> Result<std::fs::File, PluginError> {
        self.files.create(&self.plugin_id, key, append)
    }

    /// Write one file into the folder the user picked under this key.
    pub fn create_in_folder(&self, key: &str, name: &str) -> Result<std::fs::File, PluginError> {
        self.files.create_in(&self.plugin_id, key, name)
    }

    /// Tell the shell how far the current job has got.
    pub fn report(&self, done: u64, total: u64, message: &str) {
        self.progress.report(done, total, message);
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
        format!("dealphabet.{}", self.plugin_id)
    }
}

/// How a saved secret names its server.
fn server_tag(server: &ApprovedHost) -> String {
    format!("{}:{}", server.host, server.port)
}
