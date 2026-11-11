//! What core keeps for updates: the lines each plugin was approved with, and
//! whether the user allows the update check (APP-05, APP-20).
//!
//! The check compares a plugin's manifest with what was approved, so it does
//! not depend on where the plugin came from. Accounts and hosts count, since
//! they reach outside this computer, and so do lists handed to or taken from
//! another plugin. A storage line or an optional AI action is not a reason to
//! hold a plugin back.

use freeorbit_plugin_api::{AccountAccess, Manifest};
use rusqlite::{params, Connection, OptionalExtension};

use crate::{app::settings, Core, CoreError, PermissionError};

/// Each line that needs the user's approval: a stable key, and its wording.
fn required_lines(manifest: &Manifest) -> Vec<(String, String)> {
    let accounts = manifest.accounts.iter().map(|account| {
        let access = match account.access {
            AccountAccess::ReadOnly => "read-only",
            AccountAccess::ReadWrite => "read-write",
        };
        (
            format!("account:{}:{access}", account.id),
            format!("Account: {}, {access}", account.label),
        )
    });
    let hosts = manifest.hosts.iter().map(|host| {
        (
            format!(
                "host:{}:{}",
                host.id,
                host.host.as_deref().unwrap_or("user-entered")
            ),
            format!("Network: {}", host.reason),
        )
    });
    // A list handed to or taken from another plugin stays on this computer,
    // but it is a new way for data to move, so it is asked about (APP-37, SEC-051).
    let hands_over = manifest.hands_over.iter().map(|kind| {
        (
            format!("hands-over:{}:{}", kind.kind, kind.fields.join(",")),
            format!("Hands over: {}", kind.label),
        )
    });
    let takes = manifest.takes.iter().map(|kind| {
        (
            format!(
                "takes:{}:{}:{}",
                kind.kind,
                kind.fields.join(","),
                kind.from.join(",")
            ),
            format!("Takes: {}", kind.label),
        )
    });
    accounts
        .chain(hosts)
        .chain(hands_over)
        .chain(takes)
        .collect()
}

/// Store every required line as approved.
pub(crate) fn record_lines(conn: &Connection, manifest: &Manifest) -> Result<(), CoreError> {
    for (line, _) in required_lines(manifest) {
        conn.execute(
            "INSERT OR IGNORE INTO approved_line (plugin_id, line) VALUES (?1, ?2)",
            params![manifest.id, line],
        )?;
    }
    conn.execute(
        "UPDATE plugin_state SET lines_recorded = 1 WHERE id = ?1",
        params![manifest.id],
    )?;
    Ok(())
}

impl Core {
    /// What an updated plugin asks for that the user has not accepted.
    pub(crate) fn new_lines(&self, manifest: &Manifest) -> Result<Vec<String>, CoreError> {
        let db = self.app_db()?;
        let recorded: bool = db
            .query_row(
                "SELECT lines_recorded FROM plugin_state WHERE id = ?1 AND installed = 1",
                params![manifest.id],
                |row| row.get(0),
            )
            // Only a missing row means not recorded; a failed read is an error,
            // so a plugin is never let on past lines it has not shown (SEC-054).
            .optional()?
            .unwrap_or(false);
        if !recorded {
            return Ok(Vec::new());
        }
        let mut query =
            db.prepare("SELECT 1 FROM approved_line WHERE plugin_id = ?1 AND line = ?2")?;
        let mut lines = Vec::new();
        for (line, label) in required_lines(manifest) {
            if !query.exists(params![manifest.id, line])? {
                lines.push(label);
            }
        }
        Ok(lines)
    }

    /// At launch, turn off any plugin with a line the user has not accepted.
    /// A plugin from before lines were kept starts from what it asks for now.
    pub(crate) fn hold_plugins_with_new_lines(&self) -> Result<(), CoreError> {
        for plugin in &self.plugins {
            let manifest = plugin.manifest();
            {
                let db = self.app_db()?;
                let unrecorded = db.query_row(
                    "SELECT COUNT(*) FROM plugin_state
                     WHERE id = ?1 AND installed = 1 AND lines_recorded = 0",
                    params![manifest.id],
                    |row| row.get::<_, i64>(0),
                )?;
                if unrecorded > 0 {
                    record_lines(&db, manifest)?;
                }
            }
            if !self.new_lines(manifest)?.is_empty() {
                self.app_db()?.execute(
                    "UPDATE plugin_state SET enabled = 0 WHERE id = ?1",
                    params![manifest.id],
                )?;
                self.pause_plugin_jobs(&manifest.id)?;
            }
        }
        Ok(())
    }

    /// The user accepted the new lines, so the plugin turns on (APP-05).
    pub fn accept_new_lines(&self, plugin_id: &str) -> Result<(), CoreError> {
        let manifest = self.plugin(plugin_id)?.manifest().clone();
        if !self.flags(plugin_id)?.installed {
            return Err(PermissionError::NotInstalled(plugin_id.to_owned()).into());
        }
        let db = self.app_db()?;
        record_lines(&db, &manifest)?;
        db.execute(
            "UPDATE plugin_state SET enabled = 1 WHERE id = ?1",
            params![plugin_id],
        )?;
        Ok(())
    }

    /// Whether the user allows the check at launch. Off until they do (APP-20).
    pub fn update_check_allowed(&self) -> Result<bool, CoreError> {
        let value = settings::get(&*self.app_db()?, settings::UPDATE_CHECK)?;
        Ok(value.as_deref() == Some("on"))
    }

    /// Allow or stop the update check.
    pub fn set_update_check(&self, allowed: bool) -> Result<(), CoreError> {
        settings::set(
            &*self.app_db()?,
            settings::UPDATE_CHECK,
            if allowed { "on" } else { "off" },
        )
    }

    /// When the app last asked for an update, as Unix seconds.
    pub fn last_update_check(&self) -> Result<Option<u32>, CoreError> {
        let value = settings::get(&*self.app_db()?, settings::LAST_UPDATE_CHECK)?;
        Ok(value.and_then(|text| text.parse().ok()))
    }

    /// Record that the check ran.
    pub fn note_update_check(&self) -> Result<(), CoreError> {
        settings::set(
            &*self.app_db()?,
            settings::LAST_UPDATE_CHECK,
            &settings::now_seconds().to_string(),
        )
    }
}
