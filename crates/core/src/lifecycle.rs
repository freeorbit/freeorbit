//! A plugin's lifecycle: install, turn on or off, uninstall, and delete its
//! data (APP-04 to APP-08).

use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use dealphabet_plugin_api::{Manifest, PluginError};
use rusqlite::{params, Connection};

use crate::{files, help, jobs, service_name, storage, updates, Core, CoreError, PermissionError};

impl Core {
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
            updates::record_lines(&tx, self.plugin(plugin_id)?.manifest())?;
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
        if enabled
            && !self
                .new_lines(self.plugin(plugin_id)?.manifest())?
                .is_empty()
        {
            return Err(CoreError::Refused(
                "This version asks for something new. Accept it to turn the plugin on.".into(),
            ));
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

    /// Forget the plugin's files, jobs, and hidden help.
    pub(crate) fn clear_plugin_work(&self, plugin_id: &str) -> Result<(), CoreError> {
        let db = self.app_db()?;
        files::forget_plugin(&db, plugin_id)?;
        jobs::delete_plugin(&db, plugin_id)?;
        help::clear_plugin(&db, plugin_id)?;
        Ok(())
    }

    /// The plugin's database, opened and migrated on first use.
    pub(crate) fn open_plugin_db(
        &self,
        plugin_id: &str,
    ) -> Result<Arc<Mutex<Connection>>, CoreError> {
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

    /// Drop the open handle to the plugin's database.
    pub(crate) fn close_plugin_db(&self, plugin_id: &str) -> Result<(), CoreError> {
        self.plugin_dbs
            .lock()
            .map_err(|_| CoreError::StorageLock)?
            .remove(plugin_id);
        Ok(())
    }

    /// The keychain keys this plugin has stored.
    pub(crate) fn recorded_keys(&self, plugin_id: &str) -> Result<Vec<String>, CoreError> {
        let db = self.app_db()?;
        let mut stmt = db.prepare("SELECT key FROM plugin_secret WHERE plugin_id = ?1")?;
        let keys = stmt
            .query_map(params![plugin_id], |row| row.get(0))?
            .collect::<Result<Vec<String>, _>>()?;
        Ok(keys)
    }

    /// Delete every keychain entry this plugin stored.
    pub(crate) fn clear_secrets(&self, plugin_id: &str) -> Result<(), CoreError> {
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
