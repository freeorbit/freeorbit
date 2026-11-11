//! Which step explanations the user hid (APP-23).
//! One row per plugin and step. An update does not clear them.
//! Deleting the plugin's data does.

use rusqlite::{params, Connection};

use crate::error::CoreError;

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
