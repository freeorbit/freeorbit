//! Which step explanations the user hid (APP-23).
//! One row per plugin and step. An update does not clear them.
//! Deleting the plugin's data does.

use freeorbit_plugin_api::PluginError;
use rusqlite::{params, Connection};

use crate::error::CoreError;
use crate::Core;

/// The help strips this plugin's user has hidden.
pub fn hidden(db: &Connection, plugin_id: &str) -> Result<Vec<String>, CoreError> {
    let mut stmt =
        db.prepare("SELECT step_id FROM hidden_help WHERE plugin_id = ?1 ORDER BY step_id")?;
    let rows = stmt
        .query_map(params![plugin_id], |row| row.get(0))?
        .collect::<Result<Vec<String>, _>>()?;
    Ok(rows)
}

/// Hide or show one help strip, kept across restarts.
pub fn set_hidden(
    db: &Connection,
    plugin_id: &str,
    step_id: &str,
    hidden: bool,
) -> Result<(), CoreError> {
    if hidden {
        db.execute(
            "INSERT INTO hidden_help (plugin_id, step_id) VALUES (?1, ?2)
             ON CONFLICT(plugin_id, step_id) DO NOTHING",
            params![plugin_id, step_id],
        )?;
    } else {
        db.execute(
            "DELETE FROM hidden_help WHERE plugin_id = ?1 AND step_id = ?2",
            params![plugin_id, step_id],
        )?;
    }
    Ok(())
}

/// Forget a plugin's hidden help strips.
pub fn clear_plugin(db: &Connection, plugin_id: &str) -> Result<(), CoreError> {
    db.execute(
        "DELETE FROM hidden_help WHERE plugin_id = ?1",
        params![plugin_id],
    )?;
    Ok(())
}

impl Core {
    /// Step ids whose explanation this user hid (APP-23).
    pub fn hidden_help(&self, plugin_id: &str) -> Result<Vec<String>, CoreError> {
        self.require_on(plugin_id)?;
        let db = self.app_db()?;
        hidden(&db, plugin_id)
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
        set_hidden(&db, plugin_id, step_id, hidden)
    }
}
