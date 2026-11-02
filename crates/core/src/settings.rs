//! App settings: one row per key in `app.sqlite`. A missing key is the
//! fresh-install default, so a new setting needs no migration.

use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::error::CoreError;

pub const PRIVACY_ACCEPTED: &str = "privacy_accepted";
pub const ASSISTANT_ON: &str = "assistant_on";
pub const APPEARANCE: &str = "appearance";
pub const ACCENT: &str = "accent";
pub const LAST_BACKUP: &str = "last_backup";
pub const RESTORED_FROM: &str = "restored_from";
pub const OLLAMA_ADDRESS: &str = "ollama_address";
pub const DEFAULT_MODEL: &str = "default_model";
pub const CLOUD_ADDRESS: &str = "cloud_address";
pub const CLOUD_MODEL: &str = "cloud_model";
pub const TOOL_ADDRESS: &str = "tool_address";
pub const TOOL_NAME: &str = "tool_name";
pub const TOOL_TEXT: &str = "tool_text";
pub const DOWNLOADING_MODEL: &str = "downloading_model";
pub const UPDATE_CHECK: &str = "update_check";
pub const LAST_UPDATE_CHECK: &str = "last_update_check";

/// Light or Dark (APP-22). Dark until the user changes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum Appearance {
    Light,
    Dark,
}

/// A built-in accent (APP-22). Blue until the user changes it (decision 2026-10-30).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum Accent {
    Sage,
    Blue,
    Violet,
    Amber,
}

/// What the shell needs on launch to pick the first screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AppState {
    /// The privacy promise was shown and continued past (APP-01).
    pub privacy_accepted: bool,
    /// Off on a fresh install (APP-12).
    pub assistant_on: bool,
    /// Dark on a fresh install (APP-22).
    pub appearance: Appearance,
    /// Blue on a fresh install (APP-22).
    pub accent: Accent,
    /// Scheme, density, font, text size, and corners (APP-26). Defaults on a fresh install.
    pub look: crate::look::Look,
}

/// Now, as Unix seconds, for the dates kept in settings.
pub(crate) fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs())
}

/// One saved setting.
pub fn get(conn: &Connection, key: &str) -> Result<Option<String>, CoreError> {
    Ok(conn
        .query_row(
            "SELECT value FROM settings WHERE key = ?1",
            params![key],
            |row| row.get(0),
        )
        .optional()?)
}

/// Forget a setting, so it is back to its fresh-install default.
pub fn clear(conn: &Connection, key: &str) -> Result<(), CoreError> {
    conn.execute("DELETE FROM settings WHERE key = ?1", params![key])?;
    Ok(())
}

/// Save one setting.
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

/// The stored word for an appearance.
pub fn appearance_name(appearance: Appearance) -> &'static str {
    match appearance {
        Appearance::Light => "light",
        Appearance::Dark => "dark",
    }
}

/// The stored word for an accent.
pub fn accent_name(accent: Accent) -> &'static str {
    match accent {
        Accent::Sage => "sage",
        Accent::Blue => "blue",
        Accent::Violet => "violet",
        Accent::Amber => "amber",
    }
}

fn appearance(conn: &Connection) -> Result<Appearance, CoreError> {
    Ok(match get(conn, APPEARANCE)?.as_deref() {
        Some("light") => Appearance::Light,
        _ => Appearance::Dark,
    })
}

fn accent(conn: &Connection) -> Result<Accent, CoreError> {
    Ok(match get(conn, ACCENT)?.as_deref() {
        Some("sage") => Accent::Sage,
        Some("violet") => Accent::Violet,
        Some("amber") => Accent::Amber,
        _ => Accent::Blue,
    })
}

/// What the shell needs at launch.
pub fn app_state(conn: &Connection) -> Result<AppState, CoreError> {
    Ok(AppState {
        privacy_accepted: get_flag(conn, PRIVACY_ACCEPTED)?,
        assistant_on: get_flag(conn, ASSISTANT_ON)?,
        appearance: appearance(conn)?,
        accent: accent(conn)?,
        look: crate::look::read(conn)?,
    })
}
