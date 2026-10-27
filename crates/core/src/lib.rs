//! Services every plugin shares: storage, permissions, and secrets. Jobs,
//! backup, updates, and the AI runner are added with their stories.
//!
//! Core never names a plugin. The shell passes the built-in plugins in.

mod error;
pub mod permissions;
pub mod secrets;
pub mod settings;
pub mod storage;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use dealphabet_plugin_api::{Capability, Manifest, Plugin, PluginContext};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use specta::Type;

pub use error::{CoreError, PermissionError};
use permissions::PluginFlags;
pub use secrets::{KeyringSecrets, MemorySecrets, SecretStore};
pub use settings::AppState;

/// A plugin as the catalog shows it.
#[derive(Debug, Clone, Serialize, Type)]
pub struct PluginSummary {
    pub manifest: Manifest,
    pub installed: bool,
    pub enabled: bool,
}

pub struct Core {
    data_dir: PathBuf,
    app_db: Mutex<Connection>,
    plugins: Vec<Arc<dyn Plugin>>,
    plugin_dbs: Mutex<HashMap<String, Arc<Mutex<Connection>>>>,
    secrets: Arc<dyn SecretStore>,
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
        let app_db = storage::open_app_db(data_dir)?;
        Ok(Self {
            data_dir: data_dir.to_owned(),
            app_db: Mutex::new(app_db),
            plugins,
            plugin_dbs: Mutex::new(HashMap::new()),
            secrets,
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

    pub fn plugins(&self) -> Result<Vec<PluginSummary>, CoreError> {
        self.plugins
            .iter()
            .map(|plugin| {
                let manifest = plugin.manifest().clone();
                let flags = self.flags(&manifest.id)?;
                Ok(PluginSummary {
                    manifest,
                    installed: flags.installed,
                    enabled: flags.enabled,
                })
            })
            .collect()
    }

    /// Record that the user approved this plugin's manifest (APP-04).
    pub fn install(&self, plugin_id: &str) -> Result<(), CoreError> {
        let plugin = self.plugin(plugin_id)?;
        let version = plugin.manifest().version.clone();
        self.app_db()?.execute(
            "INSERT INTO plugin_state (id, installed, enabled, approved_version)
             VALUES (?1, 1, 1, ?2)
             ON CONFLICT(id) DO UPDATE SET installed = 1, enabled = 1, approved_version = ?2",
            params![plugin_id, version],
        )?;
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
        let plugin = self.plugin(plugin_id)?;
        let mut dbs = self.plugin_dbs.lock().map_err(|_| CoreError::StorageLock)?;
        let db = match dbs.get(plugin_id) {
            Some(db) => db.clone(),
            None => {
                let conn = storage::open_plugin_db(&self.data_dir, plugin_id, plugin.migrations())?;
                let db = Arc::new(Mutex::new(conn));
                dbs.insert(plugin_id.to_owned(), db.clone());
                db
            }
        };
        Ok(PluginContext::new(
            plugin_id.to_owned(),
            db,
            self.secrets.clone(),
        ))
    }

    fn plugin(&self, plugin_id: &str) -> Result<&Arc<dyn Plugin>, CoreError> {
        self.plugins
            .iter()
            .find(|p| p.manifest().id == plugin_id)
            .ok_or_else(|| PermissionError::UnknownPlugin(plugin_id.to_owned()).into())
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
