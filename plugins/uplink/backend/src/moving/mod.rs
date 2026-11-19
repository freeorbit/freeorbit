//! The guided move (GM-07 to GM-10) for a provider this app cannot write to.
//! The plugin saves the mail, the contacts, and each calendar as files where
//! the user chose, from the Takeout archive. The user imports them with the
//! provider's own import and says when it is done. The check compares what
//! was saved with the count the user types from the provider.
//!
//! Gmail is never changed. The archive is only read.

use freeorbit_plugin_api::rusqlite::params;
use freeorbit_plugin_api::{PluginContext, PluginError};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::provider::providers::MailCopy;

pub(crate) mod copy;
pub(crate) mod review;
mod save;
pub(crate) mod view;
pub use save::run;

pub const MAIL_JOB: &str = "move-mail-file";
pub const CONTACTS_JOB: &str = "move-contacts-file";
pub const CALENDAR_JOB: &str = "move-calendar-files";
pub const JOB_PART: &str = "move";

/// The save-target keys the app records the user's choice under.
pub const MAIL_TARGET: &str = "move-mail-file";
pub const CONTACTS_TARGET: &str = "move-contacts-file";
pub const CALENDAR_TARGET: &str = "move-calendar-folder";

const CHECKPOINT_EVERY: u64 = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum MoveItem {
    Mail,
    Contacts,
    Calendar,
}

impl MoveItem {
    pub const ALL: [MoveItem; 3] = [MoveItem::Mail, MoveItem::Contacts, MoveItem::Calendar];

    /// The item's stored and command name, such as `mail`.
    pub fn id(self) -> &'static str {
        match self {
            MoveItem::Mail => "mail",
            MoveItem::Contacts => "contacts",
            MoveItem::Calendar => "calendar",
        }
    }

    /// The job that saves this item.
    pub fn job(self) -> &'static str {
        match self {
            MoveItem::Mail => MAIL_JOB,
            MoveItem::Contacts => CONTACTS_JOB,
            MoveItem::Calendar => CALENDAR_JOB,
        }
    }

    /// The job's title on screen.
    pub fn job_title(self) -> &'static str {
        match self {
            MoveItem::Mail => "Saving the mail file",
            MoveItem::Contacts => "Saving the contacts file",
            MoveItem::Calendar => "Saving the calendar files",
        }
    }

    /// The save target key for this item.
    pub fn target(self) -> &'static str {
        match self {
            MoveItem::Mail => MAIL_TARGET,
            MoveItem::Contacts => CONTACTS_TARGET,
            MoveItem::Calendar => CALENDAR_TARGET,
        }
    }

    /// Calendars are saved into a folder, one file each.
    pub fn saves_to_folder(self) -> bool {
        self == MoveItem::Calendar
    }

    fn from_job(kind: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|item| item.job() == kind)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum ItemState {
    NotStarted,
    Saving,
    Paused,
    Failed,
    Saved,
    Imported,
    Skipped,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ItemStatus {
    pub state: ItemState,
    /// What the saved file holds: messages, contacts, or events.
    #[specta(type = specta_typescript::Number)]
    pub saved: u64,
    /// While saving: how far it has got.
    #[specta(type = specta_typescript::Number)]
    pub done: u64,
    #[specta(type = specta_typescript::Number)]
    pub total: u64,
    pub message: String,
    /// The short name of the provider the user imported into, such as
    /// "Proton". It stays after a re-pick.
    pub imported_into: Option<String>,
    /// The mail went in by this app's IMAP copy, to a provider picked
    /// before the one now set up (GM-04.7).
    pub copied: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Choice {
    pub name: String,
    /// Messages in the folder, or events in the calendar.
    #[specta(type = specta_typescript::Number)]
    pub count: u64,
    pub included: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum CheckResult {
    /// Not saved, or skipped: nothing to compare.
    NotCounted,
    /// Saved. The provider's count is not typed yet.
    Waiting,
    Same,
    Differs,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CheckRow {
    pub item: MoveItem,
    pub skipped: bool,
    #[specta(type = Option<specta_typescript::Number>)]
    pub saved: Option<u64>,
    #[specta(type = Option<specta_typescript::Number>)]
    pub typed: Option<u64>,
    pub result: CheckResult,
    pub accepted: bool,
    /// The provider the count is from: the one the file was imported into.
    pub provider_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MoveProvider {
    pub name: String,
    pub site_name: String,
    pub mail_copy: MailCopy,
    pub mail_import: String,
    pub contacts_import: String,
    pub calendar_import: String,
    pub imap_host: Option<String>,
    pub app_password_page: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MoveState {
    /// The mail is read, from an archive or from Gmail, so there is something to move.
    pub ready: bool,
    /// Mail comes from Gmail over IMAP (GM-26), not from an archive.
    pub mail_from_gmail: bool,
    /// A Takeout archive is read, so there are contacts, calendars, and a
    /// mail file to save. False when only Gmail over IMAP was brought in.
    pub archive: bool,
    pub provider: Option<MoveProvider>,
    pub address: Option<String>,
    pub folders: Vec<Choice>,
    /// Distinct messages the mail file would hold with the folders as ticked.
    #[specta(type = specta_typescript::Number)]
    pub messages_in_file: u64,
    #[specta(type = specta_typescript::Number)]
    pub contacts: u64,
    pub calendars: Vec<Choice>,
    pub mail: ItemStatus,
    pub contacts_item: ItemStatus,
    pub calendar: ItemStatus,
    pub check: Vec<CheckRow>,
    /// Every row is the same, accepted, or not counted, and something was saved.
    pub check_done: bool,
    /// For a provider this app copies mail to over IMAP (chunk 14b).
    pub copy: Option<crate::moving::copy::CopyView>,
    /// Forwarding new mail, as the user set it in Gmail (GM-11).
    pub forward: crate::moving::review::Forward,
    /// The filters and labels to recreate or ignore (GM-12).
    pub review: crate::moving::review::Review,
}

/// Tick or untick a folder or a calendar. A saved file is not changed: the
/// next save uses the new choice.
pub fn choose(
    ctx: &PluginContext,
    kind: &str,
    name: &str,
    included: bool,
) -> Result<(), PluginError> {
    if kind != "folder" && kind != "calendar" {
        return Err(PluginError::Other(format!("no move choice `{kind}`")));
    }
    ctx.with_db(|conn| {
        conn.execute(
            "INSERT INTO move_choice (kind, name, included) VALUES (?1, ?2, ?3)
             ON CONFLICT(kind, name) DO UPDATE SET included = ?3",
            params![kind, name, included],
        )?;
        Ok(())
    })
}

/// Tick or clear every folder at once, in one commit. Ticking all leaves
/// Spam and the bin as they are, so junk comes in only by hand (D-GM-142).
pub fn choose_all_folders(ctx: &PluginContext, included: bool) -> Result<(), PluginError> {
    let names: Vec<String> = view::state(ctx, &[])?
        .folders
        .into_iter()
        .map(|folder| folder.name)
        .collect();
    choose_folders(ctx, &names, included)
}

/// [`choose_all_folders`] for these names.
fn choose_folders(
    ctx: &PluginContext,
    names: &[String],
    included: bool,
) -> Result<(), PluginError> {
    ctx.with_tx(|conn| {
        let mut stmt = conn.prepare_cached(
            "INSERT INTO move_choice (kind, name, included) VALUES ('folder', ?1, ?2)
             ON CONFLICT(kind, name) DO UPDATE SET included = ?2",
        )?;
        for name in names {
            if included && view::OFF_BY_DEFAULT.contains(&name.as_str()) {
                continue;
            }
            stmt.execute(params![name, included])?;
        }
        Ok(())
    })
}

/// Before a save job starts: forget the last save of this item, its
/// progress, and its check.
pub fn begin_save(ctx: &PluginContext, item: MoveItem) -> Result<(), PluginError> {
    ctx.with_db(|conn| {
        conn.execute("DELETE FROM move_item WHERE item = ?1", params![item.id()])?;
        conn.execute("DELETE FROM move_check WHERE item = ?1", params![item.id()])?;
        if item == MoveItem::Mail {
            conn.execute("DELETE FROM move_mail_progress", [])?;
        }
        Ok(())
    })
}

/// "I imported it", "Skip", or back to not started. An import records the
/// provider picked at that moment, so a later re-pick does not rename it.
pub fn mark(ctx: &PluginContext, item: MoveItem, state: ItemState) -> Result<(), PluginError> {
    let provider = crate::provider::setup::setup(ctx)?.map(|setup| setup.provider_id);
    ctx.with_db(|conn| {
        match state {
            ItemState::Imported => {
                let changed = conn.execute(
                    "UPDATE move_item SET state = 'imported', provider_id = ?2 WHERE item = ?1",
                    params![item.id(), provider],
                )?;
                if changed == 0 {
                    return Err(PluginError::Other(
                        "Save the file before you import it.".into(),
                    ));
                }
            }
            ItemState::Skipped => {
                conn.execute(
                    "INSERT INTO move_item (item, state, saved) VALUES (?1, 'skipped', 0)
                     ON CONFLICT(item) DO UPDATE SET state = 'skipped', saved = 0",
                    params![item.id()],
                )?;
                conn.execute("DELETE FROM move_check WHERE item = ?1", params![item.id()])?;
            }
            ItemState::NotStarted => {
                conn.execute("DELETE FROM move_item WHERE item = ?1", params![item.id()])?;
                conn.execute("DELETE FROM move_check WHERE item = ?1", params![item.id()])?;
            }
            _ => {
                return Err(PluginError::Other(
                    "That state is set by the save job.".into(),
                ))
            }
        }
        Ok(())
    })
}

/// The count the user typed from the provider, or none to clear it. A new
/// count clears an earlier "accept".
pub fn set_count(
    ctx: &PluginContext,
    item: MoveItem,
    typed: Option<u64>,
) -> Result<(), PluginError> {
    ctx.with_db(|conn| {
        conn.execute(
            "INSERT INTO move_check (item, typed, accepted) VALUES (?1, ?2, 0)
             ON CONFLICT(item) DO UPDATE SET typed = ?2, accepted = 0",
            params![item.id(), typed.map(|n| n as i64)],
        )?;
        Ok(())
    })
}

/// Accept a difference and go on (GM-10).
pub fn accept(ctx: &PluginContext, item: MoveItem) -> Result<(), PluginError> {
    ctx.with_db(|conn| {
        conn.execute(
            "UPDATE move_check SET accepted = 1 WHERE item = ?1",
            params![item.id()],
        )?;
        Ok(())
    })
}

#[cfg(test)]
mod choose_all_tests {
    use super::*;

    fn picked(ctx: &PluginContext) -> Vec<(String, bool)> {
        ctx.with_db(|conn| {
            let mut stmt = conn.prepare(
                "SELECT name, included FROM move_choice WHERE kind = 'folder' ORDER BY name",
            )?;
            let rows = stmt
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
                .collect::<Result<Vec<_>, _>>()?;
            Ok(rows)
        })
        .unwrap()
    }

    /// Select all leaves Spam and the bin as they were; Deselect all clears
    /// every folder (D-GM-142).
    #[test]
    fn select_all_leaves_junk_and_deselect_all_clears_everything() {
        let (_dir, core) = crate::installed();
        let ctx = core.context(crate::ID).unwrap();
        let names: Vec<String> = ["Inbox", "Receipts", "Spam", "Bin"]
            .map(String::from)
            .to_vec();
        choose_folders(&ctx, &names, false).unwrap();
        assert!(picked(&ctx).iter().all(|(_, on)| !on));
        choose_folders(&ctx, &names, true).unwrap();
        assert_eq!(
            picked(&ctx),
            [
                ("Bin".into(), false),
                ("Inbox".into(), true),
                ("Receipts".into(), true),
                ("Spam".into(), false)
            ]
        );
    }
}
