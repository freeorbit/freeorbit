//! Finish (GM-21, GM-22, GM-23): watch for missed services, take a final
//! Takeout backup, then keep Gmail dormant or delete it on Google's page.
//! The plugin never deletes anything at Google.

pub(crate) mod store;
pub mod watch;

use freeorbit_plugin_api::rusqlite::Connection;
use freeorbit_plugin_api::{JobSnapshot, PluginContext, PluginError};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::services::checklist::ServiceStatus;

pub const JOB_PART: &str = "finish";
/// Google's own page for deleting Gmail or the account (GM-23).
pub const DELETE_PAGE: &str = "https://myaccount.google.com/delete-services-or-account";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum BackupState {
    NotStarted,
    Done,
    Skipped,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum RetireChoice {
    Dormant,
    Deleted,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Finish {
    pub watch: watch::Watch,
    pub backup: BackupState,
    /// `YYYY-MM-DD` the backup was marked or skipped.
    pub backup_on: Option<String>,
    pub retired: Option<RetireChoice>,
    pub retired_on: Option<String>,
    /// Checklist rows still To do, including services added by name.
    #[specta(type = specta_typescript::Number)]
    pub to_do: u64,
    pub gmail: Option<String>,
    pub delete_page: String,
    /// Forwarding is on in Gmail, so Delete warns that mail sent there stops
    /// reaching the user (GM-23.10).
    pub forwarding_on: bool,
    /// Move's Check the copy is settled, an accepted count difference
    /// included (GM-23.11). When not, Delete warns (GM-23.10).
    pub move_checked: bool,
}

/// The Finish page: the backup, the watch, and retiring.
pub fn view(ctx: &PluginContext, jobs: &[JobSnapshot]) -> Result<Finish, PluginError> {
    let watch = watch::view(ctx, jobs)?;
    let forwarding_on = crate::moving::review::forward(ctx)?.turned_on;
    let move_checked = crate::moving::view::is_checked(ctx, jobs)?;
    let (rows, _) = crate::services::scan::load_visible(ctx)?;
    let to_do = rows
        .iter()
        .filter(|row| row.status == ServiceStatus::Todo)
        .count() as u64;
    let (backup, retire, gmail) = ctx.with_db(|conn| {
        Ok((
            store::backup(conn)?,
            store::retire(conn)?,
            crate::takeout::store::owner(conn)?,
        ))
    })?;
    let backup_state = match backup.as_ref().map(|(s, _)| s.as_str()) {
        Some("done") => BackupState::Done,
        Some("skipped") => BackupState::Skipped,
        _ => BackupState::NotStarted,
    };
    let retired = match retire.as_ref().map(|(c, _)| c.as_str()) {
        Some("dormant") => Some(RetireChoice::Dormant),
        Some("deleted") => Some(RetireChoice::Deleted),
        _ => None,
    };
    Ok(Finish {
        watch,
        backup: backup_state,
        backup_on: backup.map(|(_, day)| day),
        retired,
        retired_on: retire.map(|(_, day)| day),
        to_do,
        gmail,
        delete_page: DELETE_PAGE.to_owned(),
        forwarding_on,
        move_checked,
    })
}

/// Mark the final backup done, or skip it after the confirmation (GM-22).
pub fn set_backup(ctx: &PluginContext, state: BackupState) -> Result<(), PluginError> {
    let text = match state {
        BackupState::NotStarted => None,
        BackupState::Done => Some("done"),
        BackupState::Skipped => Some("skipped"),
    };
    ctx.with_db(|conn| Ok(store::save_backup(conn, text, &today(ctx))?))
}

/// Keep Gmail dormant, or record that deletion was started on Google's page.
/// Either finishes the journey. Retire waits for the backup step (GM-22).
pub fn retire(ctx: &PluginContext, choice: RetireChoice) -> Result<(), PluginError> {
    ctx.with_db(|conn| {
        if !backup_set(conn)? {
            return Err(PluginError::Other(
                "Take the final backup, or skip it, before you retire Gmail.".into(),
            ));
        }
        let text = match choice {
            RetireChoice::Dormant => "dormant",
            RetireChoice::Deleted => "deleted",
        };
        store::save_retire(conn, text, &today(ctx))?;
        crate::provider::store::finish_journey(conn)?;
        Ok(())
    })
}

/// The app's today, `YYYY-MM-DD`, so a test state's backup and retire days
/// match the page's today (D-WF-045), not the computer's clock.
fn today(ctx: &PluginContext) -> String {
    crate::mail::day::Clock::today_text(ctx)
}

fn backup_set(conn: &Connection) -> Result<bool, PluginError> {
    Ok(store::backup(conn)?.is_some())
}
