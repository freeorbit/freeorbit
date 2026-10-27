//! App settings: one row per key in `app.sqlite`. A missing key is the
//! fresh-install default, so a new setting needs no migration.

use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use specta::Type;

use crate::error::CoreError;

pub const PRIVACY_ACCEPTED: &str = "privacy_accepted";
pub const ADVANCED_MODE: &str = "advanced_mode";
pub const ASSISTANT_ON: &str = "assistant_on";

/// What the shell needs on launch to pick the first screen and the sidebar notes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AppState {
    /// The privacy promise was shown and continued past (APP-01).
    pub privacy_accepted: bool,
    /// Off on a fresh install (APP-19).
    pub advanced_mode: bool,
    /// Off on a fresh install (APP-12).
    pub assistant_on: bool,
}

pub fn get(conn: &Connection, key: &str) -> Result<Option<String>, CoreError> {
    Ok(conn
        .query_row(
            "SELECT value FROM settings WHERE key = ?1",
            params![key],
            |row| row.get(0),
        )
        .optional()?)
}

pub fn set(conn: &Connection, key: &str, value: &str) -> Result<(), CoreError> {
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = ?2",
        params![key, value],
    )?;
    Ok(())
}

pub fn get_flag(conn: &Connection, key: &str) -> Result<bool, CoreError> {
    Ok(get(conn, key)?.as_deref() == Some("true"))
}

pub fn set_flag(conn: &Connection, key: &str, on: bool) -> Result<(), CoreError> {
    set(conn, key, if on { "true" } else { "false" })
}

pub fn app_state(conn: &Connection) -> Result<AppState, CoreError> {
    Ok(AppState {
        privacy_accepted: get_flag(conn, PRIVACY_ACCEPTED)?,
        advanced_mode: get_flag(conn, ADVANCED_MODE)?,
        assistant_on: get_flag(conn, ASSISTANT_ON)?,
    })
}
