//! Whether a plugin's journey has started (APP-09). Each plugin keeps it in
//! one row of its own `journey` table, which its first migration creates:
//! `CREATE TABLE journey (id INTEGER PRIMARY KEY CHECK (id = 1), status TEXT NOT NULL);`

use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::context::PluginContext;
use crate::error::PluginError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum JourneyStatus {
    NotStarted,
    InProgress,
    Finished,
}

impl PluginContext {
    /// Whether this plugin's journey has started, from its own database.
    pub fn journey_status(&self) -> Result<JourneyStatus, PluginError> {
        self.with_db(status)
    }

    /// Opening the plugin records the journey as in progress (APP-09).
    /// A finished journey stays finished.
    pub fn start_journey(&self) -> Result<JourneyStatus, PluginError> {
        self.with_db(start)
    }
}

fn start(conn: &Connection) -> Result<JourneyStatus, PluginError> {
    conn.execute(
        "INSERT INTO journey (id, status) VALUES (1, 'in-progress')
         ON CONFLICT(id) DO NOTHING",
        [],
    )?;
    status(conn)
}

fn status(conn: &Connection) -> Result<JourneyStatus, PluginError> {
    let status: Option<String> = conn
        .query_row("SELECT status FROM journey WHERE id = 1", [], |row| {
            row.get(0)
        })
        .optional()?;
    Ok(match status.as_deref() {
        Some("in-progress") => JourneyStatus::InProgress,
        Some("finished") => JourneyStatus::Finished,
        _ => JourneyStatus::NotStarted,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_journey_starts_once_and_a_finished_one_stays_finished() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE journey (id INTEGER PRIMARY KEY CHECK (id = 1), status TEXT NOT NULL);",
        )
        .unwrap();
        assert_eq!(status(&conn).unwrap(), JourneyStatus::NotStarted);
        assert_eq!(start(&conn).unwrap(), JourneyStatus::InProgress);
        assert_eq!(start(&conn).unwrap(), JourneyStatus::InProgress);
        conn.execute("UPDATE journey SET status = 'finished'", [])
            .unwrap();
        assert_eq!(start(&conn).unwrap(), JourneyStatus::Finished);
    }
}
