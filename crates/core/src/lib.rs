//! Services every plugin shares: storage, permissions, and secrets. Jobs,
//! backup, updates, and the AI runner are added with their stories.
//!
//! Core never names a plugin. The shell passes the built-in plugins in.

mod assistant;
mod backup;
mod data_copy;
pub mod data_location;
mod error;
mod files;
mod help;
mod jobs;
mod journey;
mod lifecycle;
pub mod look;
mod model_fetch;
pub mod models;
pub mod permissions;
pub mod secrets;
pub mod settings;
pub mod storage;
mod updates;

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

pub use assistant::{AssistantSettings, FoundModels, ModelChoice, DEFAULT_OLLAMA_ADDRESS};
pub use error::{CoreError, PermissionError};
pub use journey::JourneyPlace;
pub use look::{Corners, Density, Font, Look, Scheme, TextSize};
use permissions::PluginFlags;
use secrets::TrackedSecrets;
pub use secrets::{service_name, KeyringSecrets, MemorySecrets, SecretStore, TestFolderSecrets};
pub use settings::{Accent, AppState, Appearance};

/// Where plugin data is stored (APP-18), and when it was last backed up (APP-21).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DataFolder {
    pub path: String,
    /// Size of the folder, such as "12 KB" or "0 B".
    pub used_label: String,
    /// When the last backup was made, as Unix seconds.
    pub last_backup: Option<u32>,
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
    /// Lines an update added that the user has not accepted. The plugin stays
    /// off until they do (APP-05).
    pub new_lines: Vec<String>,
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
    catalog: Mutex<models::Catalog>,
    download: Arc<models::DownloadControl>,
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
        let core = Self {
            data_dir: data_dir.to_owned(),
            app_db,
            plugins,
            plugin_dbs,
            secrets,
            files,
            gate,
            job_thread: Mutex::new(Some(job_thread)),
            catalog: Mutex::new(models::shipped_catalog()),
            download: Arc::new(models::DownloadControl::default()),
        };
        core.hold_plugins_with_new_lines()?;
        core.resume_model_download()?;
        Ok(core)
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

    /// Store the user's own look (APP-26). This does not change plugin data
    /// or the assistant.
    pub fn set_look(&self, look: &look::Look) -> Result<AppState, CoreError> {
        let db = self.app_db()?;
        look::write(&db, look)?;
        settings::app_state(&db)
    }

    /// Put every appearance choice back to its default: Light or Dark, the
    /// accent, and the APP-26 look.
    pub fn reset_appearance(&self) -> Result<AppState, CoreError> {
        let db = self.app_db()?;
        for key in [settings::APPEARANCE, settings::ACCENT]
            .iter()
            .chain(look::KEYS)
        {
            settings::clear(&db, key)?;
        }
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
        let bytes = data_copy::data_size(&self.data_dir)?;
        let used_label = if bytes == 0 {
            "0 B".to_owned()
        } else {
            storage::format_bytes(bytes)
        };
        Ok(DataFolder {
            path: self.data_dir.display().to_string(),
            used_label,
            last_backup: self.last_backup()?,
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
                let new_lines = self.new_lines(&manifest)?;
                Ok(PluginSummary {
                    manifest,
                    installed: flags.installed,
                    enabled: flags.enabled,
                    declined_ai_tools,
                    stored_label,
                    new_lines,
                })
            })
            .collect()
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
}

impl Drop for Core {
    fn drop(&mut self) {
        self.gate.quit.store(true, Ordering::Relaxed);
        self.gate.wake();
        self.download.pause();
        if let Ok(mut slot) = self.job_thread.lock() {
            if let Some(handle) = slot.take() {
                let _ = handle.join();
            }
        }
    }
}
