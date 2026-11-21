//! What core keeps for updates: the lines each plugin was approved with, and
//! whether the user allows the update check (APP-05, APP-20).
//!
//! The check compares a plugin's manifest with what was approved, so it does
//! not depend on where the plugin came from. Accounts and hosts count, since
//! they reach outside this computer, and so do lists handed to or taken from
//! another plugin. A storage line or an optional AI action is not a reason to
//! hold a plugin back.

use freeorbit_plugin_api::{AccountAccess, Manifest};
use rusqlite::Connection;

use crate::storage::plugins;
use crate::{storage::settings, Core, CoreError, PermissionError};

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
        plugins::approve_line(conn, &manifest.id, &line)?;
    }
    Ok(())
}

impl Core {
    /// What an updated plugin asks for that the user has not accepted.
    pub(crate) fn new_lines(&self, manifest: &Manifest) -> Result<Vec<String>, CoreError> {
        let db = self.app_db()?;
        // Only a missing row means not installed; a failed read is an error,
        // so a plugin is never let on past lines it has not shown (SEC-054).
        let installed = plugins::flags(&db, &manifest.id)?.is_some_and(|(installed, _)| installed);
        if !installed {
            return Ok(Vec::new());
        }
        let approved = plugins::approved_lines(&db, &manifest.id)?;
        Ok(required_lines(manifest)
            .into_iter()
            .filter(|(line, _)| !approved.contains(line))
            .map(|(_, label)| label)
            .collect())
    }

    /// At launch, turn off any plugin with a line the user has not accepted.
    pub(crate) fn hold_plugins_with_new_lines(&self) -> Result<(), CoreError> {
        for plugin in &self.plugins {
            let manifest = plugin.manifest();
            if !self.new_lines(manifest)?.is_empty() {
                plugins::set_enabled(&*self.app_db()?, &manifest.id, false)?;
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
        plugins::set_enabled(&db, plugin_id, true)
    }

    /// Whether the user allows the check at launch. Off until they do (APP-20).
    pub fn update_check_allowed(&self) -> Result<bool, CoreError> {
        settings::get_flag(&*self.app_db()?, settings::UPDATE_CHECK)
    }

    /// Allow or stop the update check.
    pub fn set_update_check(&self, allowed: bool) -> Result<(), CoreError> {
        settings::set_flag(&*self.app_db()?, settings::UPDATE_CHECK, allowed)
    }

    /// When the app last asked for an update, as Unix seconds.
    pub fn last_update_check(&self) -> Result<Option<u32>, CoreError> {
        let seconds = settings::get_instant(&*self.app_db()?, settings::LAST_UPDATE_CHECK)?;
        Ok(seconds.and_then(|seconds| seconds.try_into().ok()))
    }

    /// Record that the check ran.
    pub fn note_update_check(&self) -> Result<(), CoreError> {
        settings::set_instant(
            &*self.app_db()?,
            settings::LAST_UPDATE_CHECK,
            settings::now_seconds(),
        )
    }
}
