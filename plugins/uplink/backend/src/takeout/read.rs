//! Reading the chosen Takeout files (GM-01, GM-02). The first read reads
//! every file chosen; a file added after it is read alone, and what it holds
//! is added to what was read (D-GM-152, D-GM-164). Mail comes from one
//! export (D-GM-151).

use std::collections::BTreeSet;

use freeorbit_plugin_api::rusqlite::{params, Connection, OptionalExtension};
use freeorbit_plugin_api::{ApprovedFile, JobRun, PluginContext, PluginError};

use super::archive::{self, Class, Resume, Snapshot};
use super::chosen::{self, kinds_from};
use super::{
    archive_extras_read, load_folder_sets, load_summary, write_folder_sets, write_summary,
};
use super::{TakeoutSummary, FILE_KEY};

/// Read the chosen files not read yet. A pause keeps the messages already
/// counted on the first read; a later read starts its files again. With
/// mail from Gmail over IMAP, the files add only their contacts, calendars,
/// and filters, and the mail summary stays Gmail's.
pub fn read(ctx: &PluginContext, pause: &mut dyn FnMut() -> bool) -> Result<JobRun, PluginError> {
    let beside_imap = ctx.with_db(crate::gmail_imap::mail_is_from_gmail)?;
    let first = if beside_imap {
        !ctx.with_db(archive_extras_read)?
    } else {
        ctx.with_db(load_summary)?.is_none()
    };
    let listed = ctx.files(FILE_KEY)?;
    let stored = ctx.with_db(chosen::rows)?;
    let replacing = stored
        .iter()
        .find(|(_, (_, state))| state == "replacing")
        .map(|(entry, _)| *entry);
    if let Some(entry) = replacing {
        return replace(ctx, entry, &listed, &stored, pause);
    }
    let unread: Vec<&ApprovedFile> = listed
        .iter()
        .filter(|file| {
            stored
                .get(&file.entry)
                .is_none_or(|(_, state)| state == "chosen")
        })
        .collect();
    if unread.is_empty() {
        return if listed.is_empty() {
            Err(PluginError::Other(archive::CHOOSE_ARCHIVE.to_owned()))
        } else {
            Ok(JobRun::Finished)
        };
    }
    let resume = match (first, beside_imap) {
        (true, false) => load_resume(ctx)?,
        (false, false) => ctx.with_db(|conn| {
            // Carry what was read, so the services and folders found add up.
            Ok(Resume {
                messages: 0,
                domains: load_domains(conn)?,
                folder_sets: load_folder_sets(conn)?,
            })
        })?,
        _ => Resume::fresh(),
    };
    let entries: Vec<u32> = unread.iter().map(|file| file.entry).collect();
    let mut files = archive::open_entries(ctx, FILE_KEY, &entries)?;
    let snap = archive::read_files(&mut files, &resume, pause, &mut |done, total| {
        ctx.report(done, total, "Reading the archive");
    })?;
    let export = if beside_imap {
        None
    } else {
        let before = ctx.with_db(chosen::mail_export)?;
        one_mail_export(before, &unread, &snap.file_classes)?
    };
    if snap.paused {
        if first && !beside_imap {
            // One commit, so a pause saves all of it or none (ERR-074).
            ctx.with_tx(|conn| {
                save_progress(conn, snap.messages, &snap.domains)?;
                write_folder_sets(conn, &snap.folder_sets)
            })?;
        }
        return Ok(JobRun::Paused);
    }
    // What the read found, its files marked read, and the mail's export land
    // in one commit: a quit between them cannot strand half a read (ERR-074).
    ctx.with_tx(|conn| {
        if !beside_imap {
            save_mail(conn, &snap, first)?;
        }
        save_extras(conn, &snap, first, beside_imap)?;
        for (file, classes) in unread.iter().zip(&snap.file_classes) {
            mark(conn, file.entry, classes, "read")?;
        }
        if let Some(export) = &export {
            conn.execute(
                "INSERT INTO takeout_mail_export (id, export) VALUES (1, ?1)
                 ON CONFLICT(id) DO UPDATE SET export = ?1",
                params![export],
            )?;
        }
        Ok(())
    })?;
    Ok(JobRun::Finished)
}

/// Read every file but the old export's, from the start, for mail from the
/// waiting file's export. Nothing read before changes until this read is
/// whole: a pause or a failure leaves the mail, summary, and checklist from
/// before (GM-01.16). A pause starts this read again.
fn replace(
    ctx: &PluginContext,
    waiting: u32,
    listed: &[ApprovedFile],
    stored: &std::collections::BTreeMap<u32, (Option<String>, String)>,
    pause: &mut dyn FnMut() -> bool,
) -> Result<JobRun, PluginError> {
    let new = listed
        .iter()
        .find(|file| file.entry == waiting)
        .map(|file| file.export.clone())
        .unwrap_or_default();
    let old = ctx.with_db(chosen::mail_export)?;
    let retired = |file: &ApprovedFile| {
        old.as_deref()
            .is_some_and(|old| old.eq_ignore_ascii_case(&file.export))
            && !file.export.eq_ignore_ascii_case(&new)
    };
    let kept: Vec<&ApprovedFile> = listed
        .iter()
        .filter(|file| !retired(file))
        .filter(|file| {
            stored
                .get(&file.entry)
                .is_none_or(|(_, state)| state != "retired")
        })
        .collect();
    let entries: Vec<u32> = kept.iter().map(|file| file.entry).collect();
    let mut files = archive::open_entries(ctx, FILE_KEY, &entries)?;
    let snap = archive::read_files(&mut files, &Resume::fresh(), pause, &mut |done, total| {
        ctx.report(done, total, "Reading the archive");
    })?;
    let export = one_mail_export(None, &kept, &snap.file_classes)?;
    if snap.paused {
        return Ok(JobRun::Paused);
    }
    ctx.with_tx(|conn| {
        super::clear_read(conn)?;
        save_mail(conn, &snap, true)?;
        save_extras(conn, &snap, true, false)?;
        for (file, classes) in kept.iter().zip(&snap.file_classes) {
            mark(conn, file.entry, classes, "read")?;
        }
        for file in listed.iter().filter(|file| retired(file)) {
            mark(conn, file.entry, &[], "retired")?;
        }
        if let Some(export) = &export {
            conn.execute(
                "INSERT INTO takeout_mail_export (id, export) VALUES (1, ?1)
                 ON CONFLICT(id) DO UPDATE SET export = ?1",
                params![export],
            )?;
        }
        Ok(())
    })?;
    Ok(JobRun::Finished)
}

/// Record one file's kinds and state.
fn mark(conn: &Connection, entry: u32, classes: &[Class], state: &str) -> Result<(), PluginError> {
    conn.execute(
        "INSERT INTO takeout_file (entry, kinds, state) VALUES (?1, ?2, ?3)
         ON CONFLICT(entry) DO UPDATE SET kinds = COALESCE(?2, kinds), state = ?3",
        params![
            entry,
            (!classes.is_empty() || state == "read").then(|| kinds_from(classes)
                .into_iter()
                .collect::<Vec<_>>()
                .join(",")),
            state
        ],
    )?;
    Ok(())
}

/// The one export the mail comes from: the read's, or the first file found
/// with mail. A file with mail from another is refused, and nothing read
/// is kept (D-GM-151). A `.tgz` is checked here, once read, since it could
/// not be peeked at before.
fn one_mail_export(
    before: Option<String>,
    files: &[&ApprovedFile],
    classes: &[Vec<Class>],
) -> Result<Option<String>, PluginError> {
    let mut export = before;
    for (file, classes) in files.iter().zip(classes) {
        if !classes.contains(&Class::Mail) {
            continue;
        }
        match &export {
            Some(known) if !known.eq_ignore_ascii_case(&file.export) => {
                return Err(PluginError::Other(format!(
                    "{} holds mail from another export. Mail comes from one export, so remove it, or forget the archive and choose again.",
                    file.name
                )));
            }
            Some(_) => {}
            None => export = Some(file.export.clone()),
        }
    }
    Ok(export)
}

/// The mail's summary, folders, services, and owner. A later read adds its
/// counts to the first read's.
fn save_mail(conn: &Connection, snap: &Snapshot, first: bool) -> Result<(), PluginError> {
    let present = present_kinds(snap);
    let summary = match load_summary(conn)?.filter(|_| !first) {
        Some(old) => TakeoutSummary {
            messages: old.messages + snap.messages,
            mailbox_bytes: old.mailbox_bytes + snap.mailbox_bytes,
            contacts: old.contacts + snap.contacts,
            calendars: old.calendars + snap.calendars,
            service_estimate: snap.domains.len() as u64,
            missing: old
                .missing
                .into_iter()
                .filter(|kind| !present.contains(kind.as_str()))
                .collect(),
        },
        None => TakeoutSummary {
            messages: snap.messages,
            mailbox_bytes: snap.mailbox_bytes,
            contacts: snap.contacts,
            calendars: snap.calendars,
            service_estimate: snap.domains.len() as u64,
            missing: snap.missing.clone(),
        },
    };
    write_summary(conn, &summary)?;
    conn.execute("DELETE FROM takeout_progress", [])?;
    // The services found are kept, so a later read's add to them.
    save_domains(conn, &snap.domains)?;
    write_folder_sets(conn, &snap.folder_sets)?;
    let owner: Option<String> = conn
        .query_row(
            "SELECT address FROM takeout_owner WHERE id = 1",
            [],
            |row| row.get(0),
        )
        .optional()?;
    if first || owner.is_none() {
        conn.execute("DELETE FROM takeout_owner", [])?;
        if let Some(owner) = &snap.owner {
            conn.execute(
                "INSERT INTO takeout_owner (id, address) VALUES (1, ?1)",
                params![owner],
            )?;
        }
    }
    Ok(())
}

/// The kinds the files read hold.
fn present_kinds(snap: &Snapshot) -> BTreeSet<&'static str> {
    let all: Vec<Class> = snap.file_classes.iter().flatten().copied().collect();
    kinds_from(&all)
}

/// Contacts, calendars, and filters. The first read replaces them; a later
/// one adds to them.
fn save_extras(
    conn: &Connection,
    snap: &Snapshot,
    first: bool,
    beside_imap: bool,
) -> Result<(), PluginError> {
    if first {
        conn.execute_batch(
            "DELETE FROM takeout_filter; DELETE FROM contact; DELETE FROM takeout_calendar;",
        )?;
    }
    let had_filters: bool = conn
        .query_row(
            "SELECT present FROM takeout_filter_file WHERE id = 1",
            [],
            |row| row.get(0),
        )
        .optional()?
        .unwrap_or(false);
    conn.execute(
        "INSERT INTO takeout_filter_file (id, present) VALUES (1, ?1)
         ON CONFLICT(id) DO UPDATE SET present = ?1",
        params![(had_filters && !first) || snap.filters.is_some()],
    )?;
    // Each query written out, so the sql schema check reads it (FREE-SQL);
    // the keys themselves are MOD-258's, for 38v.
    let next =
        |sql: &str| -> Result<i64, PluginError> { Ok(conn.query_row(sql, [], |row| row.get(0))?) };
    let start = next("SELECT COALESCE(MAX(n) + 1, 0) FROM takeout_filter")?;
    for (n, filter) in snap.filters.iter().flatten().enumerate() {
        conn.execute(
            "INSERT INTO takeout_filter (n, criteria, action, forwards) VALUES (?1, ?2, ?3, ?4)",
            params![
                start + n as i64,
                filter.criteria,
                filter.action,
                filter.forwards
            ],
        )?;
    }
    let start = next("SELECT COALESCE(MAX(n) + 1, 0) FROM contact")?;
    for (n, card) in snap.contact_list.iter().enumerate() {
        conn.execute(
            "INSERT INTO contact (n, name, emails) VALUES (?1, ?2, ?3)",
            params![start + n as i64, card.name, card.emails.join("\n")],
        )?;
    }
    for (name, events) in &snap.calendar_list {
        conn.execute(
            "INSERT OR REPLACE INTO takeout_calendar (name, events) VALUES (?1, ?2)",
            params![name, *events as i64],
        )?;
    }
    if beside_imap {
        conn.execute("INSERT OR REPLACE INTO archive_extras (id) VALUES (1)", [])?;
        let (contacts, calendars) = if first {
            (snap.contacts, snap.calendars)
        } else {
            let old = load_summary(conn)?;
            (
                old.as_ref().map_or(0, |s| s.contacts) + snap.contacts,
                old.as_ref().map_or(0, |s| s.calendars) + snap.calendars,
            )
        };
        let missing = [(contacts == 0, "contacts"), (calendars == 0, "calendars")]
            .iter()
            .filter(|(gone, _)| *gone)
            .map(|(_, name)| *name)
            .collect::<Vec<_>>()
            .join(",");
        conn.execute(
            "UPDATE takeout_summary SET contacts = ?1, calendars = ?2, missing = ?3",
            params![contacts as i64, calendars as i64, missing],
        )?;
    }
    Ok(())
}

pub(super) fn load_resume(ctx: &PluginContext) -> Result<Resume, PluginError> {
    ctx.with_db(|conn| {
        let messages: Option<i64> = conn
            .query_row(
                "SELECT messages FROM takeout_progress WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .optional()?;
        Ok(Resume {
            messages: messages.unwrap_or(0) as u64,
            domains: load_domains(conn)?,
            folder_sets: load_folder_sets(conn)?,
        })
    })
}

fn load_domains(conn: &Connection) -> Result<BTreeSet<String>, PluginError> {
    let mut stmt = conn.prepare("SELECT domain FROM takeout_domain")?;
    let domains = stmt
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<Result<BTreeSet<_>, _>>()?;
    Ok(domains)
}

fn save_progress(
    conn: &Connection,
    messages: u64,
    domains: &BTreeSet<String>,
) -> Result<(), PluginError> {
    conn.execute(
        "INSERT INTO takeout_progress (id, messages) VALUES (1, ?1)
         ON CONFLICT(id) DO UPDATE SET messages = ?1",
        params![messages as i64],
    )?;
    save_domains(conn, domains)
}

fn save_domains(conn: &Connection, domains: &BTreeSet<String>) -> Result<(), PluginError> {
    conn.execute("DELETE FROM takeout_domain", [])?;
    for domain in domains {
        conn.execute(
            "INSERT INTO takeout_domain (domain) VALUES (?1)",
            params![domain],
        )?;
    }
    Ok(())
}
