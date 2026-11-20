//! The move page's state: what is ready, each item's status, and the check.

use std::collections::BTreeMap;

use freeorbit_plugin_api::{JobSnapshot, JobState, PluginContext, PluginError};

use super::{
    CheckResult, CheckRow, Choice, ItemState, ItemStatus, MoveItem, MoveProvider, MoveState,
};
use crate::mail::mbox;
use crate::provider::providers::{self, MailCopy};

/// A stored item: its state, what the saved file holds, and the provider it
/// was imported into.
type StoredItem = (String, u64, Option<String>);

/// Left out of the mail file until the user ticks them.
pub(crate) const OFF_BY_DEFAULT: &[&str] = &["Spam", "Trash", "Bin"];

/// The provider Move shows, and the new address, from the setup (MOD-105).
fn move_provider(
    ctx: &PluginContext,
) -> Result<(Option<MoveProvider>, Option<String>), PluginError> {
    let setup = crate::provider::setup::setup(ctx)?;
    let address = setup
        .as_ref()
        .and_then(|setup| setup.address.as_ref().map(|a| a.address.clone()));
    let provider = setup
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
    Ok((provider, address))
}

/// The mail file's folder names, in the Move page's order, read without the
/// rest of the view (MOD-232).
pub(crate) fn folder_names(ctx: &PluginContext) -> Result<Vec<String>, PluginError> {
    let (sets, choices) =
        ctx.with_db(|conn| Ok((crate::takeout::load_folder_sets(conn)?, load_choices(conn)?)))?;
    Ok(folder_choices(&sets, &choices)
        .into_iter()
        .map(|folder| folder.name)
        .collect())
}

/// Each folder with its message count and whether it is in the mail file, Spam and Trash off until ticked (MOD-105).
fn folder_choices(
    sets: &BTreeMap<String, u64>,
    choices: &BTreeMap<(String, String), bool>,
) -> Vec<Choice> {
    let mut folder_counts: BTreeMap<String, u64> = BTreeMap::new();
    for (key, count) in sets {
        for folder in mbox::folders_in_key(key) {
            *folder_counts.entry(folder).or_default() += count;
        }
    }
    order_folders(folder_counts)
        .into_iter()
        .map(|(name, count)| Choice {
            included: choices
                .get(&("folder".to_owned(), name.clone()))
                .copied()
                .unwrap_or(!OFF_BY_DEFAULT.contains(&name.as_str())),
            name,
            count,
        })
        .collect()
}

/// The whole Move part: what is in the archive, each item, the check, and the provider.
pub fn state(ctx: &PluginContext, jobs: &[JobSnapshot]) -> Result<MoveState, PluginError> {
    let summary = crate::takeout::summary(ctx)?;
    let (provider, address) = move_provider(ctx)?;
    let (sets, calendars_raw, choices) = ctx.with_db(|conn| {
        Ok((
            crate::takeout::load_folder_sets(conn)?,
            crate::takeout::load_calendars(conn)?,
            load_choices(conn)?,
        ))
    })?;
    let checked = the_check(ctx, jobs, provider.as_ref(), &sets, &choices)?;
    let folders = checked.folders;
    let review = crate::moving::review::review(
        ctx,
        &folders
            .iter()
            .map(|f| (f.name.clone(), f.count))
            .collect::<Vec<_>>(),
    )?;
    let messages_in_file = sets
        .iter()
        .filter(|(key, _)| {
            mbox::folders_in_key(key)
                .iter()
                .any(|f| folders.iter().any(|c| &c.name == f && c.included))
        })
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
    let (mail_from_gmail, extras) = ctx.with_db(|conn| {
        Ok((
            crate::gmail_imap::mail_is_from_gmail(conn)?,
            crate::takeout::archive_extras_read(conn)?,
        ))
    })?;
    Ok(MoveState {
        ready: summary.is_some(),
        mail_from_gmail,
        archive: if mail_from_gmail {
            extras
        } else {
            summary.is_some()
        },
        contacts: summary.as_ref().map(|s| s.contacts).unwrap_or(0),
        provider,
        address,
        folders,
        messages_in_file,
        calendars,
        mail: checked.mail,
        contacts_item: checked.contacts,
        calendar: checked.calendar,
        check: checked.check,
        check_done: checked.done,
        copy: checked.copy,
        forward: crate::moving::review::forward(ctx)?,
        review,
    })
}

/// Whether Move's Check the copy is settled, an accepted difference included
/// (GM-23.11), without building the rest of the Move page (MOD-180).
pub(crate) fn is_checked(ctx: &PluginContext, jobs: &[JobSnapshot]) -> Result<bool, PluginError> {
    let (provider, _) = move_provider(ctx)?;
    let (sets, choices) =
        ctx.with_db(|conn| Ok((crate::takeout::load_folder_sets(conn)?, load_choices(conn)?)))?;
    Ok(the_check(ctx, jobs, provider.as_ref(), &sets, &choices)?.done)
}

/// Each item's status and the check, which both the Move page and Finish read.
struct Checked {
    folders: Vec<Choice>,
    copy: Option<crate::moving::copy::CopyView>,
    mail: ItemStatus,
    contacts: ItemStatus,
    calendar: ItemStatus,
    check: Vec<CheckRow>,
    done: bool,
}

fn the_check(
    ctx: &PluginContext,
    jobs: &[JobSnapshot],
    provider: Option<&MoveProvider>,
    sets: &BTreeMap<String, u64>,
    choices: &BTreeMap<(String, String), bool>,
) -> Result<Checked, PluginError> {
    let (items, checks) = ctx.with_db(|conn| Ok((load_items(conn)?, load_checks(conn)?)))?;
    let folders = folder_choices(sets, choices);
    let copy = match provider {
        Some(p) if p.mail_copy == MailCopy::Imap => {
            Some(crate::moving::copy::view(ctx, &folders, jobs)?)
        }
        _ => None,
    };
    let status = |item: MoveItem| item_status(item, &items, jobs);
    let (mut mail, contacts, calendar) = (
        status(MoveItem::Mail),
        status(MoveItem::Contacts),
        status(MoveItem::Calendar),
    );
    if let (Some(copy), Some(p)) = (&copy, provider) {
        mail = copy_status(copy, &p.site_name);
    }
    if let Some(elsewhere) = copied_elsewhere_status(ctx)? {
        mail = elsewhere;
    }
    let check: Vec<CheckRow> = [
        (MoveItem::Mail, &mail),
        (MoveItem::Contacts, &contacts),
        (MoveItem::Calendar, &calendar),
    ]
    .into_iter()
    .map(|(item, status)| check_row(item, status, checks.get(item.id())))
    .collect();
    let done = check_done(copy.as_ref(), &mail, &contacts, &calendar, &check);
    Ok(Checked {
        folders,
        copy,
        mail,
        contacts,
        calendar,
        check,
        done,
    })
}

/// Done when mail is imported and its count settled, and contacts and
/// calendars are each settled the same way or skipped. Mail cannot be skipped
/// (GM-07).
fn check_done(
    copy: Option<&crate::moving::copy::CopyView>,
    mail: &ItemStatus,
    contacts: &ItemStatus,
    calendar: &ItemStatus,
    check: &[CheckRow],
) -> bool {
    let settled = |row: &CheckRow| {
        row.result == CheckResult::Same || (row.result == CheckResult::Differs && row.accepted)
    };
    let imported = |status: &ItemStatus| status.state == ItemState::Imported;
    let mail_settled = match copy {
        Some(copy) => copy.checked,
        None => imported(mail) && settled(&check[0]),
    };
    mail_settled
        && [(contacts, &check[1]), (calendar, &check[2])]
            .iter()
            .all(|(status, row)| row.skipped || (imported(status) && settled(row)))
}

/// Mail's status when this app copies it: from the copy job and the folders.
/// Mail copied before a re-pick stays where it went, and says so (GM-04.7).
fn copied_elsewhere_status(ctx: &PluginContext) -> Result<Option<ItemStatus>, PluginError> {
    let picked = crate::provider::setup::setup(ctx)?.map(|setup| setup.provider_id);
    let Some((id, copied)) = crate::moving::copy::copied_elsewhere(ctx, picked.as_deref())? else {
        return Ok(None);
    };
    let site = providers::get_in(providers::catalog(), &id)
        .map(|p| p.site_name.clone())
        .unwrap_or(id);
    Ok(Some(ItemStatus {
        state: ItemState::Imported,
        saved: copied,
        done: 0,
        total: 0,
        message: String::new(),
        imported_into: Some(site),
        copied: true,
    }))
}

fn copy_status(copy: &crate::moving::copy::CopyView, site: &str) -> ItemStatus {
    use crate::moving::copy::{CopyPhase, FolderState};
    let ticked: Vec<_> = copy.folders.iter().filter(|f| f.included).collect();
    let copied: u64 = ticked.iter().map(|f| f.copied).sum();
    let failed = ticked.iter().find(|f| f.state == FolderState::Failed);
    let state = match copy.phase {
        CopyPhase::Running => ItemState::Saving,
        CopyPhase::Paused => ItemState::Paused,
        CopyPhase::Failed => ItemState::Failed,
        CopyPhase::Done => ItemState::Imported,
        CopyPhase::Ready | CopyPhase::NotStarted => ItemState::NotStarted,
    };
    ItemStatus {
        state,
        saved: copied,
        done: copy.done,
        total: copy.total,
        message: failed.map(|f| f.message.clone()).unwrap_or_default(),
        imported_into: (state == ItemState::Imported).then(|| site.to_owned()),
        copied: false,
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
        copied: false,
    };
    if let Some(job) = job {
        let state = match job.state {
            JobState::Running => Some(ItemState::Saving),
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
                copied: false,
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

fn load_choices(
    conn: &freeorbit_plugin_api::rusqlite::Connection,
) -> Result<BTreeMap<(String, String), bool>, PluginError> {
    let mut stmt = conn.prepare("SELECT kind, name, included FROM move_choice")?;
    let rows = stmt
        .query_map([], |row| Ok(((row.get(0)?, row.get(1)?), row.get(2)?)))?
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    Ok(rows)
}

fn load_items(
    conn: &freeorbit_plugin_api::rusqlite::Connection,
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
    conn: &freeorbit_plugin_api::rusqlite::Connection,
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
            copied: false,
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
