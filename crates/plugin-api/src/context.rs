use std::sync::{Arc, Mutex};

use rusqlite::Connection;

use crate::error::PluginError;
use crate::secrets::SecretStore;

/// What core hands a plugin for one call: its own database and its own
/// secrets. A plugin never gets a raw path or another plugin's data.
#[derive(Clone)]
pub struct PluginContext {
    plugin_id: String,
    db: Arc<Mutex<Connection>>,
    secrets: Arc<dyn SecretStore>,
}

impl PluginContext {
    pub fn new(
        plugin_id: String,
        db: Arc<Mutex<Connection>>,
        secrets: Arc<dyn SecretStore>,
    ) -> Self {
        Self {
            plugin_id,
            db,
            secrets,
        }
    }

    pub fn plugin_id(&self) -> &str {
        &self.plugin_id
    }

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

    pub fn delete_secret(&self, key: &str) -> Result<(), PluginError> {
        Ok(self.secrets.delete(&self.service(), key)?)
    }

    fn service(&self) -> String {
        format!("dealphabet.{}", self.plugin_id)
    }
}
