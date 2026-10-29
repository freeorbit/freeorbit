//! Services every plugin shares: storage, permissions, and secrets. Jobs,
//! backup, updates, and the AI runner are added with their stories.
//!
//! Core never names a plugin. The shell passes the built-in plugins in.

mod error;
mod files;
mod help;
mod jobs;
pub mod permissions;
pub mod secrets;
pub mod settings;
pub mod storage;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use dealphabet_plugin_api::{
    ApprovedFile, Capability, JobSnapshot, Manifest, Plugin, PluginContext, PluginError,
    SilentProgress,
};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use specta::Type;

pub use error::{CoreError, PermissionError};
use permissions::PluginFlags;
use secrets::TrackedSecrets;
pub use secrets::{service_name, KeyringSecrets, MemorySecrets, SecretStore, TestFolderSecrets};
pub use settings::{Accent, AppState, Appearance};

/// Where plugin data is stored (APP-18). Moving the folder is a later step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DataFolder {
    pub path: String,
    /// Size of the folder, such as "12 KB" or "0 B".
    pub used_label: String,
}

/// Where a journey was left (APP-09, APP-10, APP-11). An empty part is the
/// overview. The item is the step inside a part, empty until a part page sets it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct JourneyPlace {
    pub plugin_id: String,
    pub part: String,
    pub item: String,
}

/// A plugin as the catalog shows it.
#[derive(Debug, Clone, Serialize, Type)]
pub struct PluginSummary {
    pub manifest: Manifest,
    pub installed: bool,
    pub enabled: bool,
    /// Optional AI tool ids the user declined at install. Empty when every
    /// optional tool was accepted. AI stays off either way (APP-04).
    pub declined_ai_tools: Vec<String>,
    /// Size of the plugin folder, such as "12 KB". Empty when the folder is gone (APP-08).
    pub stored_label: String,
}

pub struct Core {
    data_dir: PathBuf,
    app_db: Arc<Mutex<Connection>>,
    plugins: Vec<Arc<dyn Plugin>>,
    plugin_dbs: Arc<Mutex<HashMap<String, Arc<Mutex<Connection>>>>>,
    secrets: Arc<dyn SecretStore>,
    files: Arc<files::FileStore>,
    gate: Arc<jobs::Gate>,
    job_thread: Mutex<Option<JoinHandle<()>>>,
}

impl Core {
    pub fn open(
        data_dir: &Path,
        plugins: Vec<Arc<dyn Plugin>>,
        secrets: Arc<dyn SecretStore>,
    ) -> Result<Self, CoreError> {
        let mut seen = std::collections::HashSet::new();
        for plugin in &plugins {
            let id = &plugin.manifest().id;
            if !seen.insert(id.clone()) {
                return Err(CoreError::DuplicatePlugin(id.clone()));
            }
        }
        let app_db = Arc::new(Mutex::new(storage::open_app_db(data_dir)?));
        {
            let db = app_db.lock().map_err(|_| CoreError::StorageLock)?;
            jobs::pause_interrupted(&db)?;
        }
        let secrets = Arc::new(TrackedSecrets::new(secrets, app_db.clone()));
        let files = Arc::new(files::FileStore::new(app_db.clone()));
        let plugin_dbs = Arc::new(Mutex::new(HashMap::new()));
        let gate = Arc::new(jobs::Gate::new());
        let job_thread = jobs::spawn(jobs::JobEnv {
            app_db: app_db.clone(),
            plugins: plugins.clone(),
            plugin_dbs: plugin_dbs.clone(),
            secrets: secrets.clone(),
            files: files.clone(),
            data_dir: data_dir.to_owned(),
            gate: gate.clone(),
        });
        Ok(Self {
            data_dir: data_dir.to_owned(),
            app_db,
            plugins,
            plugin_dbs,
            secrets,
            files,
            gate,
            job_thread: Mutex::new(Some(job_thread)),
        })
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    pub fn app_state(&self) -> Result<AppState, CoreError> {
        let db = self.app_db()?;
        settings::app_state(&db)
    }

    /// The user continued past the privacy promise (APP-01). First run does
    /// not ask about AI, so the assistant stays off (APP-02).
    pub fn accept_privacy(&self) -> Result<(), CoreError> {
        let db = self.app_db()?;
        settings::set_flag(&db, settings::PRIVACY_ACCEPTED, true)
    }

    /// Turn advanced mode on or off (APP-19). Off on a fresh install.
    /// This does not turn the assistant on, and it does not change plugin data.
    pub fn set_advanced_mode(&self, on: bool) -> Result<AppState, CoreError> {
        let db = self.app_db()?;
        settings::set_flag(&db, settings::ADVANCED_MODE, on)?;
        settings::app_state(&db)
    }

    /// Store Light or Dark, and one built-in accent (APP-22).
    /// This does not change plugin data or the assistant.
    pub fn set_appearance(
        &self,
        appearance: Appearance,
        accent: Accent,
    ) -> Result<AppState, CoreError> {
        let db = self.app_db()?;
        settings::set(
            &db,
            settings::APPEARANCE,
            settings::appearance_name(appearance),
        )?;
        settings::set(&db, settings::ACCENT, settings::accent_name(accent))?;
        settings::app_state(&db)
    }

    /// The folder that holds app and plugin data, and how much of it is used (APP-18).
    pub fn data_folder(&self) -> Result<DataFolder, CoreError> {
        let bytes = storage::dir_size(&self.data_dir)?;
        let used_label = if bytes == 0 {
            "0 B".to_owned()
        } else {
            storage::format_bytes(bytes)
        };
        Ok(DataFolder {
            path: self.data_dir.display().to_string(),
            used_label,
        })
    }

    pub fn plugins(&self) -> Result<Vec<PluginSummary>, CoreError> {
        self.plugins
            .iter()
            .map(|plugin| {
                let manifest = plugin.manifest().clone();
                let flags = self.flags(&manifest.id)?;
                let declined_ai_tools = if flags.installed {
                    self.declined_ai_tools(&manifest)?
                } else {
                    Vec::new()
                };
                let stored_label = storage::format_bytes(storage::dir_size(&storage::plugin_dir(
                    &self.data_dir,
                    &manifest.id,
                ))?);
                Ok(PluginSummary {
                    manifest,
                    installed: flags.installed,
                    enabled: flags.enabled,
                    declined_ai_tools,
                    stored_label,
                })
            })
            .collect()
    }

    /// Record that the user approved this plugin's manifest (APP-04).
    ///
    /// `declined_lines` uses ids from the catalog: `account:<id>`, `host:<id>`,
    /// `storage:<index>`, and `ai:<id>`. A required line cancels the install
    /// and names that line. Declined optional AI tools are stored, and the
    /// plugin still installs. The assistant stays off.
    pub fn install(&self, plugin_id: &str, declined_lines: &[&str]) -> Result<(), CoreError> {
        let (version, declined_tools) = {
            let plugin = self.plugin(plugin_id)?;
            approve(plugin.manifest(), declined_lines)?
        };
        {
            let mut db = self.app_db()?;
            let tx = db.transaction()?;
            tx.execute(
                "INSERT INTO plugin_state (id, installed, enabled, approved_version)
                 VALUES (?1, 1, 1, ?2)
                 ON CONFLICT(id) DO UPDATE SET installed = 1, enabled = 1, approved_version = ?2",
                params![plugin_id, version],
            )?;
            tx.execute(
                "DELETE FROM declined_ai_tool WHERE plugin_id = ?1",
                params![plugin_id],
            )?;
            for tool_id in &declined_tools {
                tx.execute(
                    "INSERT INTO declined_ai_tool (plugin_id, tool_id) VALUES (?1, ?2)",
                    params![plugin_id, tool_id],
                )?;
            }
            tx.commit()?;
        }
        self.open_plugin_db(plugin_id)?;
        Ok(())
    }

    /// Turn a plugin off or on (APP-06). Its data stays either way.
    pub fn set_enabled(&self, plugin_id: &str, enabled: bool) -> Result<(), CoreError> {
        self.plugin(plugin_id)?;
        if !self.flags(plugin_id)?.installed {
            return Err(PermissionError::NotInstalled(plugin_id.to_owned()).into());
        }
        self.app_db()?.execute(
            "UPDATE plugin_state SET enabled = ?2 WHERE id = ?1",
            params![plugin_id, enabled],
        )?;
        if !enabled {
            self.pause_plugin_jobs(plugin_id)?;
        }
        Ok(())
    }

    /// Hide the plugin and remove its keychain entries (APP-07).
    ///
    /// The data folder stays unless `delete_data` is set. A later install
    /// opens that same folder, so the journey can resume.
    pub fn uninstall(&self, plugin_id: &str, delete_data: bool) -> Result<(), CoreError> {
        self.plugin(plugin_id)?;
        if !self.flags(plugin_id)?.installed {
            return Err(PermissionError::NotInstalled(plugin_id.to_owned()).into());
        }
        self.pause_plugin_jobs(plugin_id)?;
        self.close_plugin_db(plugin_id)?;
        self.clear_secrets(plugin_id)?;
        if delete_data {
            storage::remove_plugin_dir(&self.data_dir, plugin_id)?;
            self.clear_journey_place(plugin_id)?;
            self.clear_plugin_work(plugin_id)?;
        }
        self.app_db()?.execute(
            "UPDATE plugin_state SET installed = 0, enabled = 0 WHERE id = ?1",
            params![plugin_id],
        )?;
        Ok(())
    }

    /// Delete the plugin folder and its keychain entries (APP-08).
    ///
    /// Works while the plugin is installed, and after an uninstall that kept
    /// the folder. Nothing outside the data folder is touched.
    pub fn delete_data(&self, plugin_id: &str) -> Result<(), CoreError> {
        self.plugin(plugin_id)?;
        let installed = self.flags(plugin_id)?.installed;
        let has_files = storage::plugin_dir(&self.data_dir, plugin_id).exists();
        let has_keys = !self.recorded_keys(plugin_id)?.is_empty();
        if !installed && !has_files && !has_keys {
            return Err(PermissionError::NotInstalled(plugin_id.to_owned()).into());
        }
        self.pause_plugin_jobs(plugin_id)?;
        self.close_plugin_db(plugin_id)?;
        self.clear_secrets(plugin_id)?;
        storage::remove_plugin_dir(&self.data_dir, plugin_id)?;
        self.clear_journey_place(plugin_id)?;
        self.clear_plugin_work(plugin_id)?;
        Ok(())
    }

    /// Remember a file the user picked. The plugin can read it, and cannot see the path.
    pub fn note_file(
        &self,
        plugin_id: &str,
        key: &str,
        path: &Path,
    ) -> Result<ApprovedFile, CoreError> {
        self.require_on(plugin_id)?;
        let db = self.app_db()?;
        files::note_file(&db, plugin_id, key, path)
    }

    /// Remember where the user chose to save, a file or a folder. The plugin
    /// can write there and cannot see the path.
    pub fn note_save_target(
        &self,
        plugin_id: &str,
        key: &str,
        path: &Path,
        folder: bool,
    ) -> Result<(), CoreError> {
        self.require_on(plugin_id)?;
        let db = self.app_db()?;
        files::note_save_target(&db, plugin_id, key, path, folder)
    }

    /// Approve the server the user typed for a host line marked
    /// `user_entered` (an IMAP server). The plugin can then connect to it.
    pub fn approve_host(
        &self,
        plugin_id: &str,
        host_id: &str,
        host: &str,
        port: u16,
    ) -> Result<(), CoreError> {
        self.check(plugin_id, &Capability::Host(host_id.to_owned()))?;
        let entered = self
            .plugins
            .iter()
            .map(|p| p.manifest())
            .find(|m| m.id == plugin_id)
            .and_then(|m| m.hosts.iter().find(|h| h.id == host_id))
            .is_some_and(|h| h.user_entered);
        if !entered {
            return Err(CoreError::Plugin(
                dealphabet_plugin_api::PluginError::Other(format!(
                    "`{host_id}` is not a server the user enters"
                )),
            ));
        }
        let db = self.app_db()?;
        files::approve_host(&db, plugin_id, host_id, host, port)
    }

    /// Where a save target points, for the app to show the user.
    pub fn save_target(&self, plugin_id: &str, key: &str) -> Result<Option<PathBuf>, CoreError> {
        let db = self.app_db()?;
        files::save_target(&db, plugin_id, key)
    }

    /// Forget a picked file. The file on disk is left as it is.
    pub fn forget_file(&self, plugin_id: &str, key: &str) -> Result<(), CoreError> {
        self.require_on(plugin_id)?;
        let db = self.app_db()?;
        files::forget_file(&db, plugin_id, key)
    }

    /// Step ids whose explanation this user hid (APP-23).
    pub fn hidden_help(&self, plugin_id: &str) -> Result<Vec<String>, CoreError> {
        self.require_on(plugin_id)?;
        let db = self.app_db()?;
        help::hidden(&db, plugin_id)
    }

    /// Hide or show one step's explanation. A plugin update does not undo a hide.
    pub fn set_help_hidden(
        &self,
        plugin_id: &str,
        step_id: &str,
        hidden: bool,
    ) -> Result<(), CoreError> {
        self.require_on(plugin_id)?;
        let step_id = step_id.trim();
        if step_id.is_empty() || step_id.len() > 80 || step_id.chars().any(|c| c.is_control()) {
            return Err(CoreError::Plugin(PluginError::Other(
                "Choose a step.".into(),
            )));
        }
        let db = self.app_db()?;
        help::set_hidden(&db, plugin_id, step_id, hidden)
    }

    pub fn jobs(&self) -> Result<Vec<JobSnapshot>, CoreError> {
        let db = self.app_db()?;
        jobs::list(&db)
    }

    /// Start a job, or start it again from the beginning of the shell's row.
    /// The plugin keeps its own checkpoint unless it clears that itself.
    pub fn start_job(
        &self,
        plugin_id: &str,
        kind: &str,
        title: &str,
        part: &str,
    ) -> Result<JobSnapshot, CoreError> {
        self.require_on(plugin_id)?;
        let id = jobs::job_id(plugin_id, kind);
        self.gate.clear_pause(&id);
        let snap = {
            let db = self.app_db()?;
            jobs::start(&db, plugin_id, kind, title, part)?
        };
        self.gate.wake();
        Ok(snap)
    }

    /// Continue paused jobs for one plugin (APP-11).
    pub fn resume_jobs(&self, plugin_id: &str) -> Result<(), CoreError> {
        self.require_on(plugin_id)?;
        self.gate.clear_plugin(plugin_id);
        {
            let db = self.app_db()?;
            jobs::resume_plugin(&db, plugin_id)?;
        }
        self.gate.wake();
        Ok(())
    }

    /// Stop this plugin's running jobs at their next checkpoint (APP-06, APP-10).
    pub fn pause_plugin_jobs(&self, plugin_id: &str) -> Result<(), CoreError> {
        let ids: Vec<String> = {
            let db = self.app_db()?;
            jobs::list(&db)?
                .into_iter()
                .filter(|job| job.plugin_id == plugin_id)
                .map(|job| job.id)
                .collect()
        };
        for id in &ids {
            self.gate.pause(id);
        }
        {
            let db = self.app_db()?;
            jobs::pause_plugin(&db, plugin_id)?;
        }
        self.wait_until_idle(plugin_id);
        Ok(())
    }

    /// Drop one job row after it has stopped.
    pub fn delete_job(&self, plugin_id: &str, kind: &str) -> Result<(), CoreError> {
        let id = jobs::job_id(plugin_id, kind);
        self.gate.pause(&id);
        {
            let db = self.app_db()?;
            jobs::delete_job(&db, plugin_id, kind)?;
        }
        self.wait_until_idle(plugin_id);
        Ok(())
    }

    /// Remember where this journey is, as the user moves (APP-09, APP-10).
    ///
    /// The plugin must be installed and on. Quitting does not clear this, so
    /// the next launch can offer to resume (APP-11).
    pub fn set_journey_place(
        &self,
        plugin_id: &str,
        part: &str,
        item: &str,
    ) -> Result<JourneyPlace, CoreError> {
        self.plugin(plugin_id)?;
        let flags = self.flags(plugin_id)?;
        if !flags.installed {
            return Err(PermissionError::NotInstalled(plugin_id.to_owned()).into());
        }
        if !flags.enabled {
            return Err(PermissionError::TurnedOff(plugin_id.to_owned()).into());
        }
        self.app_db()?.execute(
            "INSERT INTO journey_place (plugin_id, part, item) VALUES (?1, ?2, ?3)
             ON CONFLICT(plugin_id) DO UPDATE SET part = ?2, item = ?3",
            params![plugin_id, part, item],
        )?;
        Ok(JourneyPlace {
            plugin_id: plugin_id.to_owned(),
            part: part.to_owned(),
            item: item.to_owned(),
        })
    }

    /// The journey to offer at launch. None when nothing is in progress, or
    /// the plugin is off or uninstalled. One plugin is offered; a later plugin
    /// with its own place waits until this one is no longer on.
    pub fn journey_place(&self) -> Result<Option<JourneyPlace>, CoreError> {
        let place = self
            .app_db()?
            .query_row(
                "SELECT journey_place.plugin_id, part, item
             FROM journey_place
             JOIN plugin_state ON plugin_state.id = journey_place.plugin_id
             WHERE plugin_state.installed = 1 AND plugin_state.enabled = 1
             LIMIT 1",
                [],
                |row| {
                    Ok(JourneyPlace {
                        plugin_id: row.get(0)?,
                        part: row.get(1)?,
                        item: row.get(2)?,
                    })
                },
            )
            .optional()?;
        Ok(place)
    }

    fn clear_journey_place(&self, plugin_id: &str) -> Result<(), CoreError> {
        self.app_db()?.execute(
            "DELETE FROM journey_place WHERE plugin_id = ?1",
            params![plugin_id],
        )?;
        Ok(())
    }

    pub fn check(&self, plugin_id: &str, capability: &Capability) -> Result<(), CoreError> {
        let manifest = self
            .plugins
            .iter()
            .map(|p| p.manifest())
            .find(|m| m.id == plugin_id);
        let flags = self.flags(plugin_id)?;
        permissions::check(manifest, plugin_id, flags, capability)?;
        Ok(())
    }

    /// The scoped context for one plugin call. Opens the plugin's database on
    /// first use and runs its migrations.
    pub fn context(&self, plugin_id: &str) -> Result<PluginContext, CoreError> {
        self.check(plugin_id, &Capability::Storage)?;
        let db = self.open_plugin_db(plugin_id)?;
        Ok(PluginContext::new(
            plugin_id.to_owned(),
            db,
            self.secrets.clone(),
            self.files.clone(),
            self.files.clone(),
            Arc::new(SilentProgress),
        ))
    }

    fn require_on(&self, plugin_id: &str) -> Result<(), CoreError> {
        self.plugin(plugin_id)?;
        let flags = self.flags(plugin_id)?;
        if !flags.installed {
            return Err(PermissionError::NotInstalled(plugin_id.to_owned()).into());
        }
        if !flags.enabled {
            return Err(PermissionError::TurnedOff(plugin_id.to_owned()).into());
        }
        Ok(())
    }

    fn wait_until_idle(&self, plugin_id: &str) {
        for _ in 0..200 {
            if !self.gate.busy_plugin(plugin_id) {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn clear_plugin_work(&self, plugin_id: &str) -> Result<(), CoreError> {
        let db = self.app_db()?;
        files::forget_plugin(&db, plugin_id)?;
        jobs::delete_plugin(&db, plugin_id)?;
        help::clear_plugin(&db, plugin_id)?;
        Ok(())
    }

    fn open_plugin_db(&self, plugin_id: &str) -> Result<Arc<Mutex<Connection>>, CoreError> {
        let plugin = self.plugin(plugin_id)?;
        let mut dbs = self.plugin_dbs.lock().map_err(|_| CoreError::StorageLock)?;
        if let Some(db) = dbs.get(plugin_id) {
            return Ok(db.clone());
        }
        let conn = storage::open_plugin_db(&self.data_dir, plugin_id, plugin.migrations())?;
        let db = Arc::new(Mutex::new(conn));
        dbs.insert(plugin_id.to_owned(), db.clone());
        Ok(db)
    }

    fn plugin(&self, plugin_id: &str) -> Result<&Arc<dyn Plugin>, CoreError> {
        self.plugins
            .iter()
            .find(|p| p.manifest().id == plugin_id)
            .ok_or_else(|| PermissionError::UnknownPlugin(plugin_id.to_owned()).into())
    }

    fn declined_ai_tools(&self, manifest: &Manifest) -> Result<Vec<String>, CoreError> {
        let db = self.app_db()?;
        let mut stmt = db.prepare("SELECT tool_id FROM declined_ai_tool WHERE plugin_id = ?1")?;
        let stored: HashSet<String> = stmt
            .query_map(params![manifest.id], |row| row.get(0))?
            .collect::<Result<_, _>>()?;
        Ok(manifest
            .ai_tools
            .iter()
            .filter(|tool| stored.contains(&tool.id))
            .map(|tool| tool.id.clone())
            .collect())
    }

    fn flags(&self, plugin_id: &str) -> Result<PluginFlags, CoreError> {
        let row = self
            .app_db()?
            .query_row(
                "SELECT installed, enabled FROM plugin_state WHERE id = ?1",
                params![plugin_id],
                |row| Ok((row.get::<_, bool>(0)?, row.get::<_, bool>(1)?)),
            )
            .optional()?;
        let (installed, enabled) = row.unwrap_or((false, false));
        Ok(PluginFlags { installed, enabled })
    }

    fn app_db(&self) -> Result<std::sync::MutexGuard<'_, Connection>, CoreError> {
        self.app_db.lock().map_err(|_| CoreError::StorageLock)
    }

    fn close_plugin_db(&self, plugin_id: &str) -> Result<(), CoreError> {
        self.plugin_dbs
            .lock()
            .map_err(|_| CoreError::StorageLock)?
            .remove(plugin_id);
        Ok(())
    }

    fn recorded_keys(&self, plugin_id: &str) -> Result<Vec<String>, CoreError> {
        let db = self.app_db()?;
        let mut stmt = db.prepare("SELECT key FROM plugin_secret WHERE plugin_id = ?1")?;
        let keys = stmt
            .query_map(params![plugin_id], |row| row.get(0))?
            .collect::<Result<Vec<String>, _>>()?;
        Ok(keys)
    }

    fn clear_secrets(&self, plugin_id: &str) -> Result<(), CoreError> {
        let keys = self.recorded_keys(plugin_id)?;
        let service = service_name(plugin_id);
        for key in keys {
            self.secrets
                .delete(&service, &key)
                .map_err(PluginError::from)?;
        }
        Ok(())
    }
}

impl Drop for Core {
    fn drop(&mut self) {
        self.gate.quit.store(true, Ordering::Relaxed);
        self.gate.wake();
        if let Ok(mut slot) = self.job_thread.lock() {
            if let Some(handle) = slot.take() {
                let _ = handle.join();
            }
        }
    }
}

/// Split declined catalog lines into a refusal, or the AI tool ids to store.
fn approve(
    manifest: &Manifest,
    declined_lines: &[&str],
) -> Result<(String, Vec<String>), CoreError> {
    let mut seen = HashSet::new();
    let mut required = Vec::new();
    let mut declined_tools = Vec::new();
    for line_id in declined_lines {
        if !seen.insert(*line_id) {
            continue;
        }
        match classify(manifest, line_id) {
            Some(Line::Required(label)) => required.push(label),
            Some(Line::AiTool(id)) => declined_tools.push(id),
            None => return Err(CoreError::UnknownLine((*line_id).to_owned())),
        }
    }
    if !required.is_empty() {
        let message = required
            .iter()
            .map(|label| format!("{label} is required."))
            .collect::<Vec<_>>()
            .join(" ");
        return Err(CoreError::RequiredLine(message));
    }
    let ordered = manifest
        .ai_tools
        .iter()
        .filter(|tool| declined_tools.iter().any(|id| id == &tool.id))
        .map(|tool| tool.id.clone())
        .collect();
    Ok((manifest.version.clone(), ordered))
}

enum Line {
    Required(String),
    AiTool(String),
}

fn classify(manifest: &Manifest, line_id: &str) -> Option<Line> {
    if let Some(id) = line_id.strip_prefix("ai:") {
        return manifest
            .ai_tools
            .iter()
            .find(|tool| tool.id == id)
            .map(|tool| Line::AiTool(tool.id.clone()));
    }
    if let Some(id) = line_id.strip_prefix("account:") {
        return manifest
            .accounts
            .iter()
            .find(|account| account.id == id)
            .map(|account| Line::Required(account.label.clone()));
    }
    if let Some(id) = line_id.strip_prefix("host:") {
        return manifest
            .hosts
            .iter()
            .find(|host| host.id == id)
            .map(|host| Line::Required(host.reason.clone()));
    }
    let index = line_id
        .strip_prefix("storage:")
        .and_then(|rest| rest.parse::<usize>().ok());
    if let Some(index) = index {
        return manifest.storage.get(index).cloned().map(Line::Required);
    }
    None
}
