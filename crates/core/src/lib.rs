//! Services every plugin shares: storage, permissions, secrets, jobs, backup,
//! updates, and the assistant's link to a model runner.
//!
//! Core never names a plugin. The shell passes the built-in plugins in.

pub mod ai;
pub mod app;
pub mod changes;
pub mod data_folder;
mod error;
mod jobs;
mod net;
pub mod plugin_host;
mod real_path;
pub mod storage;
mod updates;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Instant;

use freeorbit_plugin_api::{Capability, Manifest, Plugin, PluginContext, SilentProgress};
use rusqlite::Connection;
use serde::Serialize;
use specta::Type;

use app::look;
use plugin_host::{files, permissions};
use storage::settings;

pub use ai::assistant::{AssistantSettings, FoundModels, ModelChoice, DEFAULT_OLLAMA_ADDRESS};
pub use app::look::{
    Corners, Density, Font, Look, LookName, Motion, Panels, Scheme, TextSize, TitleBar,
};
use app::secrets::TrackedSecrets;
pub use app::secrets::{
    service_name, FileSecrets, KeyringSecrets, MemorySecrets, SecretStore, TestFolderSecrets,
};
pub use app::sign_ins::{KeptSignIn, SignIn, SignIns, SignInsRemoved};
pub use app::support::SupportState;
pub use error::{CoreError, PermissionError};
pub use plugin_host::handover::{HandoverApproved, HandoverOffer, HandoverSent, HandoverTarget};
pub use plugin_host::journey::{PausedJourney, PluginReady};
use plugin_host::permissions::PluginFlags;
pub use storage::journeys::JourneyPlace;
pub use storage::settings::{Accent, AppState, Appearance, LaunchWhenPaused, SetupStep};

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
    /// Optional AI action ids the user declined at install. Empty when every
    /// optional action was accepted. AI stays off either way (APP-04).
    pub declined_ai_actions: Vec<String>,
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
    plugin_dbs: storage::PluginDbs,
    secrets: Arc<dyn SecretStore>,
    files: Arc<files::FileStore>,
    gate: Arc<jobs::Gate>,
    job_thread: Mutex<Option<JoinHandle<()>>>,
    catalog: Mutex<ai::local::catalog::Catalog>,
    download: Arc<ai::local::models::DownloadControl>,
    runner: Arc<ai::local::runner::Runner>,
    chats: Arc<ai::chat::Chats>,
    web_tasks: Arc<ai::claude::WebTaskRunner>,
    /// The plugins commands are using now, so a delete waits (SEC-101).
    in_use: Arc<plugin_host::in_use::InUse>,
    /// Hears every write, so pages refetch then (D-APP-081).
    changes: Arc<changes::Changes>,
    ticked: Mutex<HashMap<String, Instant>>,
    today: AppDay,
}

use freeorbit_plugin_api::AppDay;

/// In a debug build, `FREEORBIT_TODAY` starts the app on that day, as it
/// does for the page (D-WF-045). It is read once, when the app opens. The
/// shell gives the page the same day, by the same rule (MOD-397).
pub fn start_day() -> Option<String> {
    if !cfg!(debug_assertions) {
        return None;
    }
    let day = std::env::var("FREEORBIT_TODAY").ok()?;
    if is_day(&day) {
        return Some(day);
    }
    eprintln!("FREEORBIT_TODAY={day} is not a YYYY-MM-DD day, so the app runs on the clock's day.");
    None
}

/// A `YYYY-MM-DD` day with a month 1 to 12 and a day 1 to 31 (ERR-072).
fn is_day(day: &str) -> bool {
    let parts: Vec<&str> = day.split('-').collect();
    let number = |part: &str, len: usize| {
        (part.len() == len && part.bytes().all(|b| b.is_ascii_digit()))
            .then(|| part.parse::<u32>().ok())
            .flatten()
    };
    matches!(
        parts.as_slice(),
        [y, m, d] if number(y, 4).is_some()
            && number(m, 2).is_some_and(|m| (1..=12).contains(&m))
            && number(d, 2).is_some_and(|d| (1..=31).contains(&d))
    )
}

impl Core {
    /// Open the data folder: apply a staged restore, run migrations, and start the job thread.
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
        let changes = changes::Changes::start();
        let mut app_conn = storage::open_app_db(data_dir)?;
        changes.watch(&mut app_conn, changes::APP)?;
        let app_db = Arc::new(Mutex::new(app_conn));
        {
            let db = app_db.lock().map_err(|_| CoreError::StorageLock)?;
            crate::storage::jobs::pause_interrupted(&db)?;
        }
        let secrets = Arc::new(TrackedSecrets::new(secrets, app_db.clone()));
        let files = Arc::new(files::FileStore::new(app_db.clone()));
        let plugin_dbs = Arc::new(Mutex::new(HashMap::new()));
        let gate = Arc::new(jobs::Gate::new());
        let web_tasks = Arc::new(ai::claude::WebTaskRunner::new(
            app_db.clone(),
            secrets.clone(),
            plugins.iter().map(|plugin| {
                let manifest = plugin.manifest();
                (manifest.id.clone(), manifest.tool_uses.clone())
            }),
        ));
        let today = AppDay::default();
        today.set(start_day());
        let job_thread = jobs::spawn(jobs::JobEnv {
            app_db: app_db.clone(),
            plugins: plugins.clone(),
            plugin_dbs: plugin_dbs.clone(),
            secrets: secrets.clone(),
            files: files.clone(),
            data_dir: data_dir.to_owned(),
            gate: gate.clone(),
            web_tasks: web_tasks.clone(),
            today: today.clone(),
            changes: changes.clone(),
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
            in_use: Arc::default(),
            changes: changes.clone(),
            catalog: Mutex::new(ai::local::catalog::catalog_for(data_dir)),
            download: Arc::new(ai::local::models::DownloadControl::default()),
            runner: Arc::default(),
            chats: {
                let chats = Arc::new(ai::chat::Chats::default());
                chats.set_changes(&changes);
                chats
            },
            web_tasks,
            ticked: Mutex::new(HashMap::new()),
            today,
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
        settings::set_flag(&db, settings::PRIVACY_ACCEPTED, true)?;
        // APP-47: the support card's 30 days start at the first run.
        app::support::stamp_once(&db, settings::FIRST_RUN, settings::now_seconds())
    }

    /// Save where the first-run setup is: the step reached, or done once it
    /// is finished or skipped (APP-46). The choices themselves are saved as
    /// they are made, as in Settings.
    pub fn set_setup_step(&self, step: settings::SetupStep) -> Result<AppState, CoreError> {
        let db = self.app_db()?;
        settings::set(&db, settings::SETUP_STEP, settings::setup_step_name(step))?;
        settings::app_state(&db)
    }

    /// Store the user's own look (APP-26). This does not change plugin data
    /// or the assistant. One transaction, so the app database's lock is held
    /// for one commit, not one a choice (PERF-106).
    pub fn set_look(&self, look: &look::Look) -> Result<AppState, CoreError> {
        let db = self.app_db()?;
        let tx = db.unchecked_transaction()?;
        look::write(&tx, look)?;
        tx.commit()?;
        settings::app_state(&db)
    }

    /// Put every appearance choice back to its default: Light or Dark, the
    /// accent, and the APP-26 look.
    pub fn reset_appearance(&self) -> Result<AppState, CoreError> {
        let db = self.app_db()?;
        let tx = db.unchecked_transaction()?;
        for key in [settings::APPEARANCE, settings::ACCENT]
            .iter()
            .chain(look::KEYS)
        {
            settings::clear(&tx, *key)?;
        }
        tx.commit()?;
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
        let tx = db.unchecked_transaction()?;
        settings::set(&tx, settings::APPEARANCE, appearance.name())?;
        settings::set(&tx, settings::ACCENT, accent.name())?;
        tx.commit()?;
        settings::app_state(&db)
    }

    /// Store what launch does with a paused move (APP-11.6). Paused moves are kept.
    pub fn set_launch_when_paused(&self, choice: LaunchWhenPaused) -> Result<AppState, CoreError> {
        let db = self.app_db()?;
        settings::set(&db, settings::LAUNCH_WHEN_PAUSED, choice.name())?;
        settings::app_state(&db)
    }

    /// The folder that holds app and plugin data, and how much of it is used (APP-18).
    pub fn data_folder(&self) -> Result<DataFolder, CoreError> {
        let bytes = data_folder::copy::data_size(&self.data_dir)?;
        let used_label = if bytes == 0 {
            "0 B".to_owned()
        } else {
            storage::sizes::format_bytes(bytes)
        };
        Ok(DataFolder {
            path: self.data_dir.display().to_string(),
            used_label,
            last_backup: self.last_backup()?,
        })
    }

    /// Every built-in plugin, with whether it is installed and on.
    pub fn plugins(&self) -> Result<Vec<PluginSummary>, CoreError> {
        self.plugins
            .iter()
            .map(|plugin| {
                let manifest = plugin.manifest().clone();
                let flags = self.flags(&manifest.id)?;
                let declined_ai_actions = if flags.installed {
                    self.declined_ai_actions(&manifest)?
                } else {
                    Vec::new()
                };
                let stored_label = storage::sizes::format_bytes(storage::sizes::dir_size(
                    &storage::paths::plugin_dir(&self.data_dir, &manifest.id),
                )?);
                let new_lines = self.new_lines(&manifest)?;
                Ok(PluginSummary {
                    manifest,
                    installed: flags.installed,
                    enabled: flags.enabled,
                    declined_ai_actions,
                    stored_label,
                    new_lines,
                })
            })
            .collect()
    }

    /// Refuse a capability this plugin did not declare, or that is off.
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

    /// Hear each batch of changed data: which plugins, and which tables. The
    /// desktop app sends it to the window, where pages refetch (D-APP-081).
    pub fn on_changes(&self, listener: changes::Listener) {
        self.changes.set_listener(listener);
    }

    /// The scoped context for one plugin call. Opens the plugin's database on
    /// first use and runs its migrations.
    pub fn context(&self, plugin_id: &str) -> Result<PluginContext, CoreError> {
        self.check(plugin_id, &Capability::Storage)?;
        let in_use = self.in_use.enter(plugin_id)?;
        let db = self.open_plugin_db(plugin_id)?;
        Ok(PluginContext::new(
            plugin_id.to_owned(),
            db,
            self.secrets.clone(),
            self.files.clone(),
            self.files.clone(),
            Arc::new(SilentProgress),
            self.web_tasks.clone(),
        )
        .with_today(self.today.clone())
        .holding(Arc::new(in_use)))
    }

    /// Run this app on a fixed day, `YYYY-MM-DD`, or on the clock's with
    /// None. Test data uses it in place of a process-wide setting (37g).
    pub fn set_today(&self, day: Option<&str>) -> Result<(), CoreError> {
        if let Some(bad) = day.filter(|day| !is_day(day)) {
            return Err(CoreError::Plugin(freeorbit_plugin_api::PluginError::Other(
                format!("{bad} is not a YYYY-MM-DD day."),
            )));
        }
        self.today.set(day.map(str::to_owned));
        Ok(())
    }

    /// The fixed day this app runs on, when it has one.
    pub fn today(&self) -> Option<String> {
        self.today.get()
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

    fn plugin(&self, plugin_id: &str) -> Result<&Arc<dyn Plugin>, CoreError> {
        self.plugins
            .iter()
            .find(|p| p.manifest().id == plugin_id)
            .ok_or_else(|| PermissionError::UnknownPlugin(plugin_id.to_owned()).into())
    }

    /// The optional AI actions the user declined at install.
    pub(crate) fn declined_ai_actions(
        &self,
        manifest: &Manifest,
    ) -> Result<Vec<String>, CoreError> {
        let stored = storage::plugins::declined_ai_tools(&*self.app_db()?, &manifest.id)?;
        Ok(manifest
            .ai_actions
            .iter()
            .filter(|action| stored.contains(&action.id))
            .map(|action| action.id.clone())
            .collect())
    }

    fn flags(&self, plugin_id: &str) -> Result<PluginFlags, CoreError> {
        jobs::flags_query(&*self.app_db()?, plugin_id)
    }

    fn app_db(&self) -> Result<std::sync::MutexGuard<'_, Connection>, CoreError> {
        self.app_db.lock().map_err(|_| CoreError::StorageLock)
    }
}

impl Core {
    /// Stop what `Drop` stops, then close every database file, so SQLite
    /// folds its `-wal` back in and removes it. The app's process ends
    /// without dropping `Core`, so its quit calls this (D-APP-157). Anything
    /// that runs after it writes to an empty stand-in, never the files.
    pub fn close(&self) {
        self.stop_background();
        let swap = |db: &Mutex<Connection>| {
            if let (Ok(mut conn), Ok(spare)) = (db.lock(), Connection::open_in_memory()) {
                drop(std::mem::replace(&mut *conn, spare));
            }
        };
        swap(&self.app_db);
        if let Ok(dbs) = self.plugin_dbs.lock() {
            dbs.values().for_each(|db| swap(db));
        }
    }

    /// Stop the job thread, the download, and the model runner.
    fn stop_background(&self) {
        self.gate.quit.store(true, Ordering::Relaxed);
        self.gate.wake();
        self.download.pause();
        self.runner.stop();
        if let Ok(mut slot) = self.job_thread.lock() {
            if let Some(handle) = slot.take() {
                let _ = handle.join();
            }
        }
    }
}

impl Drop for Core {
    fn drop(&mut self) {
        self.stop_background();
    }
}
