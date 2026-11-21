//! The Journeys part's SQL and row mapping (FREE-STORE, D-APP-087, D-APP-091):
//! the tables `journey_place` and `hidden_help`, as
//! docs/app/data-model.md#journeys says.

use rusqlite::{params, Connection};
use serde::Serialize;
use specta::Type;

use crate::error::CoreError;

/// Where a journey was left (APP-09, APP-10, APP-11). An empty part is the
/// overview. The item is the step inside a part, empty until a part page sets it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct JourneyPlace {
    pub plugin_id: String,
    pub part: String,
    pub item: String,
}

/// Remember where a journey is; `use_order` puts it first among the paused
/// ones (APP-09, APP-11.4).
pub(crate) fn set_place(db: &Connection, place: &JourneyPlace) -> Result<(), CoreError> {
    db.execute(
        "INSERT INTO journey_place (plugin_id, part, item, use_order)
         VALUES (?1, ?2, ?3, (SELECT COALESCE(MAX(use_order), 0) + 1 FROM journey_place))
         ON CONFLICT(plugin_id) DO UPDATE SET part = ?2, item = ?3, use_order = excluded.use_order",
        params![place.plugin_id, place.part, place.item],
    )?;
    Ok(())
}

/// Each installed plugin's journey place, the last used first, and whether
/// the plugin is on (APP-11).
pub(crate) fn installed_places(db: &Connection) -> Result<Vec<(JourneyPlace, bool)>, CoreError> {
    let mut stmt = db.prepare(
        "SELECT journey_place.plugin_id, part, item, plugin.is_enabled
         FROM journey_place
         JOIN plugin ON plugin.id = journey_place.plugin_id
         WHERE plugin.is_installed = 1
         ORDER BY use_order DESC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            JourneyPlace {
                plugin_id: row.get(0)?,
                part: row.get(1)?,
                item: row.get(2)?,
            },
            row.get(3)?,
        ))
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Forget where a plugin's journey was left.
pub(crate) fn clear_place(db: &Connection, plugin_id: &str) -> Result<(), CoreError> {
    db.execute(
        "DELETE FROM journey_place WHERE plugin_id = ?1",
        params![plugin_id],
    )?;
    Ok(())
}

/// The help strips this plugin's user has hidden (APP-23).
pub fn hidden_help(db: &Connection, plugin_id: &str) -> Result<Vec<String>, CoreError> {
    let mut stmt =
        db.prepare("SELECT step_id FROM hidden_help WHERE plugin_id = ?1 ORDER BY step_id")?;
    let rows = stmt
        .query_map(params![plugin_id], |row| row.get(0))?
        .collect::<Result<Vec<String>, _>>()?;
    Ok(rows)
}

/// Hide or show one help strip, kept across restarts.
pub fn set_help_hidden(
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
pub fn clear_hidden_help(db: &Connection, plugin_id: &str) -> Result<(), CoreError> {
    db.execute(
        "DELETE FROM hidden_help WHERE plugin_id = ?1",
        params![plugin_id],
    )?;
    Ok(())
}
