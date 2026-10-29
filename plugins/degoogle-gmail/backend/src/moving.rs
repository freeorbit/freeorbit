//! The guided move (GM-07 to GM-10) for a provider this app cannot write to.
//! The plugin saves the mail, the contacts, and each calendar as files where
//! the user chose, from the Takeout archive. The user imports them with the
//! provider's own import and says when it is done. The check compares what
//! was saved with the count the user types from the provider.
//!
//! Gmail is never changed. The archive is only read.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufWriter, Seek, SeekFrom, Write};

use dealphabet_plugin_api::rusqlite::{params, OptionalExtension};
use dealphabet_plugin_api::{JobRun, JobSnapshot, JobState, PluginContext, PluginError};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::archive::{self, Class};
use crate::mbox::{self, CopyMark};
use crate::providers::{self, MailCopy};

pub const MAIL_JOB: &str = "move-mail-file";
pub const CONTACTS_JOB: &str = "move-contacts-file";
pub const CALENDAR_JOB: &str = "move-calendar-files";
pub const JOB_PART: &str = "move";

/// The save-target keys the app records the user's choice under.
pub const MAIL_TARGET: &str = "move-mail-file";
pub const CONTACTS_TARGET: &str = "move-contacts-file";
pub const CALENDAR_TARGET: &str = "move-calendar-folder";

/// Left out of the mail file until the user ticks them.
/// A stored item: its state, what the saved file holds, and the provider it
/// was imported into.
type StoredItem = (String, u64, Option<String>);

const OFF_BY_DEFAULT: &[&str] = &["Spam", "Trash"];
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

    pub fn id(self) -> &'static str {
        match self {
            MoveItem::Mail => "mail",
            MoveItem::Contacts => "contacts",
            MoveItem::Calendar => "calendar",
        }
    }

    pub fn job(self) -> &'static str {
        match self {
            MoveItem::Mail => MAIL_JOB,
            MoveItem::Contacts => CONTACTS_JOB,
            MoveItem::Calendar => CALENDAR_JOB,
        }
    }

    pub fn job_title(self) -> &'static str {
        match self {
            MoveItem::Mail => "Saving the mail file",
            MoveItem::Contacts => "Saving the contacts file",
            MoveItem::Calendar => "Saving the calendar files",
        }
    }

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
    /// The archive is read, so there is something to move.
    pub ready: bool,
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
    pub copy: Option<crate::copy::CopyView>,
    /// Forwarding new mail, as the user set it in Gmail (GM-11).
    pub forward: crate::review::Forward,
    /// The filters and labels to recreate or ignore (GM-12).
    pub review: crate::review::Review,
}

pub fn state(ctx: &PluginContext, jobs: &[JobSnapshot]) -> Result<MoveState, PluginError> {
    let summary = crate::takeout::summary(ctx)?;
    let provider = crate::setup::setup(ctx)?;
    let address = provider
        .as_ref()
        .and_then(|setup| setup.address.as_ref().map(|a| a.address.clone()));
    let provider = provider
        .and_then(|setup| providers::get_in(providers::catalog(), &setup.provider_id))
        .map(|p| MoveProvider {
            name: p.name.clone(),
            site_name: p.site_name.clone(),
            mail_copy: p.mail_copy,
            mail_import: p.mail_import.clone(),
            contacts_import: p.contacts_import.clone(),
            calendar_import: p.calendar_import.clone(),
            imap_host: p.imap_host.clone(),
            app_password_page: p.app_password_page.clone(),
        });
    let (sets, calendars_raw, choices, items, checks) = ctx.with_db(|conn| {
        let sets = crate::takeout::load_folder_sets(conn)?;
        let mut stmt = conn.prepare("SELECT name, events FROM takeout_calendar ORDER BY name")?;
        let calendars = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)? as u64))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok((
            sets,
            calendars,
            load_choices(conn)?,
            load_items(conn)?,
            load_checks(conn)?,
        ))
    })?;

    let mut folder_counts: BTreeMap<String, u64> = BTreeMap::new();
    for (key, count) in &sets {
        for folder in mbox::folders_in_key(key) {
            *folder_counts.entry(folder).or_default() += count;
        }
    }
    let folder_on = |name: &str| {
        choices
            .get(&("folder".to_owned(), name.to_owned()))
            .copied()
            .unwrap_or(!OFF_BY_DEFAULT.contains(&name))
    };
    let folders: Vec<Choice> = order_folders(folder_counts)
        .into_iter()
        .map(|(name, count)| Choice {
            included: folder_on(&name),
            name,
            count,
        })
        .collect();
    let review = crate::review::review(
        ctx,
        &folders
            .iter()
            .map(|f| (f.name.clone(), f.count))
            .collect::<Vec<_>>(),
    )?;
    let copy = match &provider {
        Some(p) if p.mail_copy == MailCopy::Imap => Some(crate::copy::view(ctx, &folders, jobs)?),
        _ => None,
    };
    let messages_in_file = sets
        .iter()
        .filter(|(key, _)| mbox::folders_in_key(key).iter().any(|f| folder_on(f)))
        .map(|(_, count)| count)
        .sum();
    let calendars = calendars_raw
        .into_iter()
        .map(|(name, count)| Choice {
            included: choices
                .get(&("calendar".to_owned(), name.clone()))
                .copied()
                .unwrap_or(true),
            name,
            count,
        })
        .collect();

    let status = |item: MoveItem| item_status(item, &items, jobs);
    let (mut mail, contacts_item, calendar) = (
        status(MoveItem::Mail),
        status(MoveItem::Contacts),
        status(MoveItem::Calendar),
    );
    if let (Some(copy), Some(p)) = (&copy, &provider) {
        mail = copy_status(copy, &p.site_name);
    }
    let check: Vec<CheckRow> = [
        (MoveItem::Mail, &mail),
        (MoveItem::Contacts, &contacts_item),
        (MoveItem::Calendar, &calendar),
    ]
    .into_iter()
    .map(|(item, status)| check_row(item, status, checks.get(item.id())))
    .collect();
    // Done when mail is imported and its count settled, and contacts and
    // calendars are each settled the same way or skipped. Mail cannot be
    // skipped (GM-07).
    let settled = |row: &CheckRow| {
        row.result == CheckResult::Same || (row.result == CheckResult::Differs && row.accepted)
    };
    let imported = |status: &ItemStatus| status.state == ItemState::Imported;
    let mail_settled = match &copy {
        Some(copy) => copy.checked,
        None => imported(&mail) && settled(&check[0]),
    };
    let check_done = mail_settled
        && [(&contacts_item, &check[1]), (&calendar, &check[2])]
            .iter()
            .all(|(status, row)| row.skipped || (imported(status) && settled(row)));
    Ok(MoveState {
        ready: summary.is_some(),
        contacts: summary.as_ref().map(|s| s.contacts).unwrap_or(0),
        provider,
        address,
        folders,
        messages_in_file,
        calendars,
        mail,
        contacts_item,
        calendar,
        check,
        check_done,
        copy,
        forward: crate::review::forward(ctx)?,
        review,
    })
}

/// Mail's status when this app copies it: from the copy job and the folders.
fn copy_status(copy: &crate::copy::CopyView, site: &str) -> ItemStatus {
    use crate::copy::FolderState;
    let ticked: Vec<_> = copy.folders.iter().filter(|f| f.included).collect();
    let copied: u64 = ticked.iter().map(|f| f.copied).sum();
    let state = if copy.running {
        ItemState::Saving
    } else if copy.paused {
        ItemState::Paused
    } else if ticked.iter().any(|f| f.state == FolderState::Failed) {
        ItemState::Failed
    } else if !ticked.is_empty() && ticked.iter().all(|f| f.state == FolderState::Copied) {
        ItemState::Imported
    } else {
        ItemState::NotStarted
    };
    ItemStatus {
        state,
        saved: copied,
        done: copy.done,
        total: copy.total,
        message: String::new(),
        imported_into: (state == ItemState::Imported).then(|| site.to_owned()),
    }
}

/// Inbox, Sent, and Archived first, then the user's folders, then Spam and
/// Trash.
fn order_folders(counts: BTreeMap<String, u64>) -> Vec<(String, u64)> {
    let rank = |name: &str| match name {
        "Inbox" => 0,
        "Sent" => 1,
        "Drafts" => 2,
        "Archived" => 3,
        "Spam" => 5,
        "Trash" => 6,
        _ => 4,
    };
    let mut rows: Vec<(String, u64)> = counts.into_iter().collect();
    rows.sort_by(|a, b| (rank(&a.0), &a.0).cmp(&(rank(&b.0), &b.0)));
    rows
}

fn item_status(
    item: MoveItem,
    items: &BTreeMap<String, StoredItem>,
    jobs: &[JobSnapshot],
) -> ItemStatus {
    let job = jobs.iter().find(|job| job.kind == item.job());
    let stored = items.get(item.id());
    let base = |state, saved, imported_into| ItemStatus {
        state,
        saved,
        done: 0,
        total: 0,
        message: String::new(),
        imported_into,
    };
    if let Some(job) = job {
        let state = match job.state {
            JobState::Running | JobState::Queued => Some(ItemState::Saving),
            JobState::Paused => Some(ItemState::Paused),
            JobState::Failed => Some(ItemState::Failed),
            _ => None,
        };
        if let Some(state) = state {
            return ItemStatus {
                state,
                saved: 0,
                done: job.done,
                total: job.total,
                message: job.message.clone(),
                imported_into: None,
            };
        }
    }
    match stored {
        Some((state, saved, provider)) => {
            let state = match state.as_str() {
                "saved" => ItemState::Saved,
                "imported" => ItemState::Imported,
                "skipped" => ItemState::Skipped,
                _ => ItemState::NotStarted,
            };
            let imported_into = (state == ItemState::Imported)
                .then_some(provider.as_deref())
                .flatten()
                .map(|id| {
                    providers::get_in(providers::catalog(), id)
                        .map(|p| p.site_name.clone())
                        .unwrap_or_else(|| id.to_owned())
                });
            base(state, *saved, imported_into)
        }
        None => base(ItemState::NotStarted, 0, None),
    }
}

fn check_row(
    item: MoveItem,
    status: &ItemStatus,
    stored: Option<&(Option<u64>, bool)>,
) -> CheckRow {
    let skipped = status.state == ItemState::Skipped;
    let has_file = matches!(status.state, ItemState::Saved | ItemState::Imported);
    let saved = has_file.then_some(status.saved);
    let typed = stored.and_then(|(typed, _)| *typed);
    let accepted = stored.is_some_and(|(_, accepted)| *accepted);
    let result = match (saved, typed) {
        (None, _) => CheckResult::NotCounted,
        (Some(_), None) => CheckResult::Waiting,
        (Some(saved), Some(typed)) if saved == typed => CheckResult::Same,
        _ => CheckResult::Differs,
    };
    CheckRow {
        item,
        skipped,
        saved,
        typed,
        result,
        accepted,
        provider_name: status.imported_into.clone(),
    }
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
    let provider = crate::setup::setup(ctx)?.map(|setup| setup.provider_id);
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

/// Run one save job.
pub fn run(
    ctx: &PluginContext,
    kind: &str,
    pause: &mut dyn FnMut() -> bool,
) -> Result<JobRun, PluginError> {
    let item =
        MoveItem::from_job(kind).ok_or_else(|| PluginError::Other(format!("no job `{kind}`")))?;
    let info = ctx
        .file(crate::takeout::FILE_KEY)?
        .ok_or_else(|| PluginError::Other("Choose a Takeout archive first.".into()))?;
    let kind = archive::kind_of(&info.name).map_err(PluginError::Other)?;
    let mut files = ctx.open_file(crate::takeout::FILE_KEY)?;
    match item {
        MoveItem::Mail => save_mail(ctx, &mut files, kind, pause),
        MoveItem::Contacts => save_contacts(ctx, &mut files, kind),
        MoveItem::Calendar => save_calendars(ctx, &mut files, kind),
    }
}

fn finish(ctx: &PluginContext, item: MoveItem, saved: u64) -> Result<JobRun, PluginError> {
    ctx.with_db(|conn| {
        conn.execute(
            "INSERT INTO move_item (item, state, saved) VALUES (?1, 'saved', ?2)
             ON CONFLICT(item) DO UPDATE SET state = 'saved', saved = ?2",
            params![item.id(), saved as i64],
        )?;
        if item == MoveItem::Mail {
            conn.execute("DELETE FROM move_mail_progress", [])?;
        }
        Ok(())
    })?;
    Ok(JobRun::Finished)
}

fn save_mail(
    ctx: &PluginContext,
    files: &mut [std::fs::File],
    kind: &str,
    pause: &mut dyn FnMut() -> bool,
) -> Result<JobRun, PluginError> {
    let state = state(ctx, &[])?;
    let included: BTreeSet<String> = state
        .folders
        .iter()
        .filter(|f| f.included)
        .map(|f| f.name.clone())
        .collect();
    let total = crate::takeout::summary(ctx)?
        .map(|s| s.messages)
        .unwrap_or(0);
    let start = ctx.with_db(|conn| {
        Ok(conn
            .query_row(
                "SELECT seen, written, bytes FROM move_mail_progress WHERE id = 1",
                [],
                |row| {
                    Ok(CopyMark {
                        seen: row.get::<_, i64>(0)? as u64,
                        written: row.get::<_, i64>(1)? as u64,
                        bytes: row.get::<_, i64>(2)? as u64,
                    })
                },
            )
            .optional()?)
    })?;
    let resuming = start.is_some();
    let mut mark = start.unwrap_or_default();
    let mut out = ctx.create_file(MAIL_TARGET, resuming)?;
    if resuming {
        // A crash after the last checkpoint may have left part of a message.
        out.set_len(mark.bytes)?;
        out.seek(SeekFrom::End(0))?;
    }
    let mut out = BufWriter::new(out);
    let mut skip = mark.seen;
    let mut paused = false;
    let mut save = |mark: CopyMark| -> std::io::Result<()> {
        ctx.report(mark.seen, total, "Saving the mail file");
        ctx.with_db(|conn| {
            conn.execute(
                "INSERT INTO move_mail_progress (id, seen, written, bytes) VALUES (1, ?1, ?2, ?3)
                 ON CONFLICT(id) DO UPDATE SET seen = ?1, written = ?2, bytes = ?3",
                params![mark.seen as i64, mark.written as i64, mark.bytes as i64],
            )?;
            Ok(())
        })
        .map_err(std::io::Error::other)
    };
    archive::each_entry(files, kind, Class::Mail, &mut |_, entry| {
        paused = mbox::copy_messages(
            entry,
            &mut skip,
            &mut mark,
            CHECKPOINT_EVERY,
            pause,
            &mut |folders| folders.iter().any(|f| included.contains(f)),
            &mut out,
            &mut save,
        )
        .map_err(|err| err.to_string())?;
        Ok(paused)
    })
    .map_err(PluginError::Other)?;
    out.flush()?;
    save(mark)?;
    if paused {
        return Ok(JobRun::Paused);
    }
    finish(ctx, MoveItem::Mail, mark.written)
}

/// One vCard file. When the archive has an "All Contacts" file, only that is
/// saved, because Takeout repeats each contact in its group files.
fn save_contacts(
    ctx: &PluginContext,
    files: &mut [std::fs::File],
    kind: &str,
) -> Result<JobRun, PluginError> {
    let mut parts: Vec<(String, Vec<u8>)> = Vec::new();
    archive::each_entry(files, kind, Class::Contacts, &mut |path, entry| {
        let mut bytes = Vec::new();
        entry
            .read_to_end(&mut bytes)
            .map_err(|err| err.to_string())?;
        parts.push((path.to_owned(), bytes));
        Ok(false)
    })
    .map_err(PluginError::Other)?;
    let all: Vec<&(String, Vec<u8>)> = parts
        .iter()
        .filter(|(path, _)| {
            path.rsplit('/')
                .next()
                .is_some_and(|f| f.starts_with("All Contacts"))
        })
        .collect();
    let chosen: Vec<&(String, Vec<u8>)> = if all.is_empty() {
        parts.iter().collect()
    } else {
        all
    };
    let mut out = BufWriter::new(ctx.create_file(CONTACTS_TARGET, false)?);
    let mut cards = 0u64;
    for (_, bytes) in chosen {
        cards += count_lines(bytes, "BEGIN:VCARD");
        out.write_all(bytes)?;
        if !bytes.ends_with(b"\n") {
            out.write_all(b"\n")?;
        }
    }
    out.flush()?;
    finish(ctx, MoveItem::Contacts, cards)
}

/// One iCal file per ticked calendar, named after the calendar.
fn save_calendars(
    ctx: &PluginContext,
    files: &mut [std::fs::File],
    kind: &str,
) -> Result<JobRun, PluginError> {
    let state = state(ctx, &[])?;
    let off: BTreeSet<String> = state
        .calendars
        .iter()
        .filter(|c| !c.included)
        .map(|c| c.name.clone())
        .collect();
    let mut events = 0u64;
    let mut written: BTreeSet<String> = BTreeSet::new();
    let result = archive::each_entry(files, kind, Class::Calendars, &mut |path, entry| {
        let name = archive::calendar_name(path);
        if off.contains(&name) {
            return Ok(false);
        }
        let mut bytes = Vec::new();
        entry
            .read_to_end(&mut bytes)
            .map_err(|err| err.to_string())?;
        let mut file_name = format!("{}.ics", safe_name(&name));
        let mut n = 2;
        while written.contains(&file_name) {
            file_name = format!("{} {n}.ics", safe_name(&name));
            n += 1;
        }
        let mut out = ctx
            .create_in_folder(CALENDAR_TARGET, &file_name)
            .map_err(|err| err.to_string())?;
        out.write_all(&bytes).map_err(|err| err.to_string())?;
        written.insert(file_name);
        events += count_lines(&bytes, "BEGIN:VEVENT");
        Ok(false)
    });
    result.map_err(PluginError::Other)?;
    finish(ctx, MoveItem::Calendar, events)
}

/// A calendar name as a plain file name.
fn safe_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if matches!(c, '/' | '\\' | '\0' | ':') {
                '-'
            } else {
                c
            }
        })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.');
    if trimmed.is_empty() {
        "calendar".to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn count_lines(bytes: &[u8], marker: &str) -> u64 {
    bytes
        .split(|b| *b == b'\n')
        .filter(|line| {
            let line = line.strip_suffix(b"\r").unwrap_or(line);
            line.eq_ignore_ascii_case(marker.as_bytes())
        })
        .count() as u64
}

fn load_choices(
    conn: &dealphabet_plugin_api::rusqlite::Connection,
) -> Result<BTreeMap<(String, String), bool>, PluginError> {
    let mut stmt = conn.prepare("SELECT kind, name, included FROM move_choice")?;
    let rows = stmt
        .query_map([], |row| Ok(((row.get(0)?, row.get(1)?), row.get(2)?)))?
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    Ok(rows)
}

fn load_items(
    conn: &dealphabet_plugin_api::rusqlite::Connection,
) -> Result<BTreeMap<String, StoredItem>, PluginError> {
    let mut stmt = conn.prepare("SELECT item, state, saved, provider_id FROM move_item")?;
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get(0)?,
                (row.get(1)?, row.get::<_, i64>(2)? as u64, row.get(3)?),
            ))
        })?
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    Ok(rows)
}

fn load_checks(
    conn: &dealphabet_plugin_api::rusqlite::Connection,
) -> Result<BTreeMap<String, (Option<u64>, bool)>, PluginError> {
    let mut stmt = conn.prepare("SELECT item, typed, accepted FROM move_check")?;
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get(0)?,
                (row.get::<_, Option<i64>>(1)?.map(|n| n as u64), row.get(2)?),
            ))
        })?
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_calendar_name_becomes_a_plain_file_name() {
        assert_eq!(safe_name("Work/Team: 2026"), "Work-Team- 2026");
        assert_eq!(safe_name(".."), "calendar");
    }

    #[test]
    fn markers_are_counted_on_their_own_line() {
        let bytes = b"BEGIN:VCARD\r\nFN:A\r\nEND:VCARD\nBEGIN:vcard\nNOTE:BEGIN:VCARD\n";
        assert_eq!(count_lines(bytes, "BEGIN:VCARD"), 2);
    }

    #[test]
    fn folders_put_the_usual_ones_first() {
        let counts = BTreeMap::from([
            ("Spam".to_owned(), 1),
            ("Receipts".to_owned(), 2),
            ("Inbox".to_owned(), 3),
            ("Archived".to_owned(), 4),
        ]);
        let names: Vec<String> = order_folders(counts).into_iter().map(|(n, _)| n).collect();
        assert_eq!(names, ["Inbox", "Archived", "Receipts", "Spam"]);
    }

    #[test]
    fn a_difference_waits_until_it_is_accepted() {
        let saved = ItemStatus {
            state: ItemState::Imported,
            saved: 10,
            done: 0,
            total: 0,
            message: String::new(),
            imported_into: Some("Proton".into()),
        };
        let row = check_row(MoveItem::Mail, &saved, Some(&(Some(9), false)));
        assert_eq!(row.result, CheckResult::Differs);
        assert!(!row.accepted);
        let row = check_row(MoveItem::Mail, &saved, Some(&(Some(10), false)));
        assert_eq!(row.result, CheckResult::Same);
        let skipped = ItemStatus {
            state: ItemState::Skipped,
            ..saved
        };
        assert_eq!(
            check_row(MoveItem::Mail, &skipped, None).result,
            CheckResult::NotCounted
        );
    }
}
