//! App settings: typed columns in `app.sqlite`'s single rows, the Settings part's store (FREE-STORE, D-APP-091, docs/app/data-model.md#settings).
//! `app_setting` holds the user's choices and `app_state` what the app last did.
//! Each column's fresh-install default is in the schema.

use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::error::CoreError;

/// One setting: its table, its column, and the SQL that puts it back to its
/// fresh-install default. Every name is a constant here, never user text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Setting {
    table: &'static str,
    column: &'static str,
    default: &'static str,
}

impl Setting {
    /// A user's choice, in `app_setting`.
    pub(crate) const fn choice(column: &'static str, default: &'static str) -> Self {
        Self {
            table: "app_setting",
            column,
            default,
        }
    }

    /// Something the app last did, in `app_state`; null until it happens.
    const fn state(column: &'static str) -> Self {
        Self {
            table: "app_state",
            column,
            default: "NULL",
        }
    }
}

pub const PRIVACY_ACCEPTED: Setting = Setting::choice("is_privacy_accepted", "0");
pub const ASSISTANT_ON: Setting = Setting::choice("is_assistant_on", "0");
pub const APPEARANCE: Setting = Setting::choice("appearance", "'dark'");
pub const ACCENT: Setting = Setting::choice("accent", "'amber'");
pub const OLLAMA_ADDRESS: Setting = Setting::choice("ollama_address", "'http://127.0.0.1:11434'");
pub const DEFAULT_MODEL: Setting = Setting::choice("default_model", "NULL");
pub const UPDATE_CHECK: Setting = Setting::choice("is_update_check_on", "0");
pub const CLAUDE_CONFIRMED: Setting = Setting::choice("is_claude_confirmed", "0");
pub const LAUNCH_WHEN_PAUSED: Setting = Setting::choice("launch_when_paused", "'ask'");
pub const LAST_BACKUP: Setting = Setting::state("last_backup_at");
pub const RESTORED_FROM: Setting = Setting::state("restored_backup_made_at");
pub const LAST_UPDATE_CHECK: Setting = Setting::state("last_update_check_at");
pub const DOWNLOADING_MODEL: Setting = Setting::state("downloading_model_id");
pub const SETUP_STEP: Setting = Setting::state("setup_step");
pub const SUPPORT_NOTICE_ON: Setting = Setting::choice("is_support_notice_on", "1");
pub const SUPPORT_GIVEN: Setting = Setting::choice("is_support_given", "0");
pub const FIRST_RUN: Setting = Setting::state("first_run_at");
pub const FIRST_JOB_DONE: Setting = Setting::state("first_job_done_at");
pub const SUPPORT_NOT_NOW: Setting = Setting::state("support_not_now_at");

/// Make the single rows, so every read finds them. Run when the file opens.
pub(crate) fn ensure_rows(conn: &Connection) -> Result<(), CoreError> {
    conn.execute_batch(
        "INSERT OR IGNORE INTO app_setting (id) VALUES (1);
         INSERT OR IGNORE INTO app_state (id) VALUES (1);",
    )?;
    Ok(())
}

/// Now, as Unix seconds, for the instants kept in settings.
pub(crate) fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs())
}

/// One saved text setting; None when it is null.
pub fn get(conn: &Connection, setting: Setting) -> Result<Option<String>, CoreError> {
    let sql = format!(
        "SELECT {} FROM {} WHERE id = 1",
        setting.column, setting.table
    );
    Ok(conn
        .query_row(&sql, [], |row| row.get::<_, Option<String>>(0))
        .optional()?
        .flatten())
}

/// Put a setting back to its fresh-install default.
pub fn clear(conn: &Connection, setting: Setting) -> Result<(), CoreError> {
    let sql = format!(
        "UPDATE {} SET {} = {} WHERE id = 1",
        setting.table, setting.column, setting.default
    );
    conn.execute(&sql, [])?;
    Ok(())
}

/// Save one text setting.
pub fn set(conn: &Connection, setting: Setting, value: &str) -> Result<(), CoreError> {
    let sql = format!(
        "UPDATE {} SET {} = ?1 WHERE id = 1",
        setting.table, setting.column
    );
    conn.execute(&sql, params![value])?;
    Ok(())
}

/// One saved flag; false when its row is missing.
pub fn get_flag(conn: &Connection, setting: Setting) -> Result<bool, CoreError> {
    let sql = format!(
        "SELECT {} FROM {} WHERE id = 1",
        setting.column, setting.table
    );
    Ok(conn
        .query_row(&sql, [], |row| row.get::<_, bool>(0))
        .optional()?
        .unwrap_or(false))
}

/// Save one flag.
pub fn set_flag(conn: &Connection, setting: Setting, on: bool) -> Result<(), CoreError> {
    let sql = format!(
        "UPDATE {} SET {} = ?1 WHERE id = 1",
        setting.table, setting.column
    );
    conn.execute(&sql, params![on])?;
    Ok(())
}

/// An instant setting, as Unix seconds.
pub fn get_instant(conn: &Connection, setting: Setting) -> Result<Option<u64>, CoreError> {
    let sql = format!(
        "SELECT CAST(unixepoch({}) AS INTEGER) FROM {} WHERE id = 1",
        setting.column, setting.table
    );
    Ok(conn
        .query_row(&sql, [], |row| row.get::<_, Option<i64>>(0))
        .optional()?
        .flatten()
        .and_then(|seconds| u64::try_from(seconds).ok()))
}

/// Save an instant, given as Unix seconds, as ISO 8601 UTC text (FREE-TIME).
pub fn set_instant(conn: &Connection, setting: Setting, seconds: u64) -> Result<(), CoreError> {
    let sql = format!(
        "UPDATE {} SET {} = strftime('%Y-%m-%dT%H:%M:%SZ', ?1, 'unixepoch') WHERE id = 1",
        setting.table, setting.column
    );
    conn.execute(&sql, params![i64::try_from(seconds).unwrap_or(i64::MAX)])?;
    Ok(())
}

/// Whether the user confirmed sending to this cloud address.
pub fn is_cloud_confirmed(conn: &Connection, address: &str) -> Result<bool, CoreError> {
    Ok(conn
        .query_row(
            "SELECT 1 FROM cloud_address_confirmed WHERE address = ?1",
            params![address],
            |_| Ok(()),
        )
        .optional()?
        .is_some())
}

/// The user confirmed sending to this cloud address.
pub fn confirm_cloud(conn: &Connection, address: &str) -> Result<(), CoreError> {
    conn.execute(
        "INSERT OR IGNORE INTO cloud_address_confirmed (address) VALUES (?1)",
        params![address],
    )?;
    Ok(())
}

/// Whether a local model was downloaded and seen to answer.
pub fn is_model_ready(conn: &Connection, model_id: &str) -> Result<bool, CoreError> {
    Ok(conn
        .query_row(
            "SELECT 1 FROM local_model_ready WHERE model_id = ?1",
            params![model_id],
            |_| Ok(()),
        )
        .optional()?
        .is_some())
}

/// Note a local model as ready, or forget it.
pub fn set_model_ready(conn: &Connection, model_id: &str, ready: bool) -> Result<(), CoreError> {
    if ready {
        conn.execute(
            "INSERT OR IGNORE INTO local_model_ready (model_id) VALUES (?1)",
            params![model_id],
        )?;
    } else {
        conn.execute(
            "DELETE FROM local_model_ready WHERE model_id = ?1",
            params![model_id],
        )?;
    }
    Ok(())
}

/// The cloud service's address and model, set together, or both cleared.
pub fn set_cloud(conn: &Connection, cloud: Option<(&str, &str)>) -> Result<(), CoreError> {
    let (address, model) = cloud.unzip();
    conn.execute(
        "UPDATE app_setting SET cloud_address = ?1, cloud_model = ?2 WHERE id = 1",
        params![address, model],
    )?;
    Ok(())
}

/// The cloud service's address and model, when one is set.
pub fn cloud(conn: &Connection) -> Result<Option<(String, String)>, CoreError> {
    Ok(conn
        .query_row(
            "SELECT cloud_address, cloud_model FROM app_setting
             WHERE id = 1 AND cloud_address IS NOT NULL",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?)
}

/// One stored choice: an enum, its setting, and its value names in order, the
/// default first. `name()` gives a value's stored word and `read()` the stored
/// value, or the default for one the app does not know (MOD-315).
macro_rules! choice {
    ($(#[$doc:meta])* $name:ident, $column:literal, $default:literal, $($rest:tt)+) => {
        $crate::storage::settings::choice!(
            $(#[$doc])* $name,
            key $crate::storage::settings::Setting::choice($column, $default),
            $($rest)+
        );
    };
    ($(#[$doc:meta])* $name:ident, key $key:expr, $($(#[$vdoc:meta])* $variant:ident = $text:literal),+ $(,)?) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, specta::Type)]
        #[serde(rename_all = "kebab-case")]
        pub enum $name {
            $($(#[$vdoc])* $variant),+
        }

        impl $name {
            pub(crate) const KEY: $crate::storage::settings::Setting = $key;
            const ALL: &'static [($name, &'static str)] = &[$(($name::$variant, $text)),+];

            /// The text the choice is stored and shown as.
            pub fn name(self) -> &'static str {
                Self::ALL.iter().find(|(v, _)| *v == self).map(|(_, t)| *t).unwrap_or("")
            }

            /// The stored choice, or the first one when nothing, or a value this build
            /// does not know, is stored.
            pub(crate) fn read(conn: &rusqlite::Connection) -> Result<Self, $crate::error::CoreError> {
                let stored = $crate::storage::settings::get(conn, Self::KEY)?;
                Ok(Self::ALL
                    .iter()
                    .find(|(_, text)| stored.as_deref() == Some(*text))
                    .map(|(v, _)| *v)
                    .unwrap_or(Self::ALL[0].0))
            }
        }
    };
}
pub(crate) use choice;

choice!(
    /// Light or Dark (APP-22). Dark until the user changes it.
    Appearance,
    key APPEARANCE,
    Dark = "dark",
    Light = "light"
);

choice!(
    /// A built-in accent (APP-22). Amber until the user changes it (D-DS-203).
    Accent,
    key ACCENT,
    Amber = "amber",
    Blue = "blue",
    Sage = "sage",
    Violet = "violet"
);

choice!(
    /// What launch does with a paused move (APP-11.6). Ask me until the user changes it (D-APP-092).
    LaunchWhenPaused,
    key LAUNCH_WHEN_PAUSED,
    /// Offer to resume, on the Resume page.
    Ask = "ask",
    /// Open the last used journey, unless its plugin is off or waiting.
    Resume = "resume",
    /// Open the catalog.
    Catalog = "catalog"
);

/// Where the first-run setup is (APP-46, D-APP-145).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum SetupStep {
    /// Freeorbit or Breeze, light or dark, and the accent.
    Look,
    /// Text size, density, Reduce motion, and the title bar.
    Comfort,
    /// Check for updates when the app opens.
    Updates,
    /// The note that the assistant is off.
    Assistant,
    /// Finished or skipped, or an install from before the setup.
    Done,
}

/// The stored word for a setup step.
pub fn setup_step_name(step: SetupStep) -> &'static str {
    match step {
        SetupStep::Look => "look",
        SetupStep::Comfort => "comfort",
        SetupStep::Updates => "updates",
        SetupStep::Assistant => "assistant",
        SetupStep::Done => "done",
    }
}

fn setup_step(conn: &Connection) -> Result<Option<SetupStep>, CoreError> {
    Ok(match get(conn, SETUP_STEP)?.as_deref() {
        Some("look") => Some(SetupStep::Look),
        Some("comfort") => Some(SetupStep::Comfort),
        Some("updates") => Some(SetupStep::Updates),
        Some("assistant") => Some(SetupStep::Assistant),
        Some("done") => Some(SetupStep::Done),
        _ => None,
    })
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
    /// Amber on a fresh install (APP-22, D-DS-203).
    pub accent: Accent,
    /// Every APP-26 and APP-39 choice, as `Look` lists them. Defaults on a fresh install.
    pub look: crate::app::look::Look,
    /// Ask on a fresh install (APP-11.6).
    pub launch_when_paused: LaunchWhenPaused,
    /// Null on a fresh install until the setup's first Next (APP-46).
    pub setup_step: Option<SetupStep>,
}

/// What the shell needs at launch.
pub fn app_state(conn: &Connection) -> Result<AppState, CoreError> {
    Ok(AppState {
        privacy_accepted: get_flag(conn, PRIVACY_ACCEPTED)?,
        assistant_on: get_flag(conn, ASSISTANT_ON)?,
        appearance: Appearance::read(conn)?,
        accent: Accent::read(conn)?,
        look: crate::app::look::read(conn)?,
        launch_when_paused: LaunchWhenPaused::read(conn)?,
        setup_step: setup_step(conn)?,
    })
}

/// The local month a moment falls in, `YYYY-MM`, by SQLite's own calendar.
pub(crate) fn local_month(db: &Connection, at_seconds: u64) -> Result<String, CoreError> {
    Ok(db.query_row(
        "SELECT strftime('%Y-%m', ?1, 'unixepoch', 'localtime')",
        params![at_seconds as i64],
        |row| row.get(0),
    )?)
}

/// Add to a month's Claude spend, in millionths of a dollar (APP-44).
pub(crate) fn add_spend(
    db: &Connection,
    month: &str,
    micros: u64,
    estimated_micros: u64,
) -> Result<(), CoreError> {
    db.execute(
        "INSERT INTO claude_spend (month, spent_usd_micros, estimated_usd_micros) VALUES (?1, ?2, ?3)
         ON CONFLICT(month) DO UPDATE SET
           spent_usd_micros = spent_usd_micros + excluded.spent_usd_micros,
           estimated_usd_micros = estimated_usd_micros + excluded.estimated_usd_micros",
        params![month, micros as i64, estimated_micros as i64],
    )?;
    Ok(())
}

/// Every month with Claude spend, newest first: month, spent, and estimated micros.
pub(crate) fn spend_months(db: &Connection) -> Result<Vec<(String, i64, i64)>, CoreError> {
    let mut statement = db.prepare(
        "SELECT month, spent_usd_micros, estimated_usd_micros FROM claude_spend ORDER BY month DESC",
    )?;
    let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
    Ok(rows.collect::<Result<_, _>>()?)
}
