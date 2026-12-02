//! Reading the chosen Takeout files (GM-01, GM-02). The first read reads
//! every file chosen; a file added after it is read alone, and what it holds
//! is added to what was read (D-GM-152, D-GM-164). Mail comes from one
//! export (D-GM-151).

use std::collections::BTreeSet;

use freeorbit_plugin_api::rusqlite::Connection;
use freeorbit_plugin_api::{ApprovedFile, JobRun, PluginContext, PluginError};

use super::archive::{self, Class, Resume, Snapshot};
use super::chosen::{self, kinds_from};
use super::store::{self, FileState, StoredFile};
use super::{load_folder_sets, load_summary, write_folder_sets, write_summary};
use super::{TakeoutSummary, FILE_KEY};

/// Read the chosen files not read yet. A pause keeps the messages already
/// counted on the first read; a later read starts its files again. With
/// mail from Gmail over IMAP, the files add only their contacts, calendars,
/// and filters, and the mail summary stays Gmail's.
pub fn read(ctx: &PluginContext, pause: &mut dyn FnMut() -> bool) -> Result<JobRun, PluginError> {
    let beside_imap = ctx.with_db(crate::gmail_imap::mail_is_from_gmail)?;
    let first = if beside_imap {
        !ctx.with_db(|conn| Ok(super::store::extra_archive_read(conn)?))?
    } else {
        ctx.with_db(load_summary)?.is_none()
    };
    let listed = ctx.files(FILE_KEY)?;
    let stored = ctx.with_db(chosen::rows)?;
    let replacing = stored
        .iter()
        .find(|(_, file)| file.state == FileState::Replacing)
        .map(|(entry, _)| *entry);
    if let Some(entry) = replacing {
        return replace(ctx, entry, &listed, &stored, pause);
    }
    let unread: Vec<&ApprovedFile> = listed
        .iter()
        .filter(|file| {
            stored
                .get(&file.entry)
                .is_none_or(|file| file.state == FileState::Chosen)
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
            mark(conn, file.entry, classes, FileState::Read)?;
        }
        if let Some(export) = &export {
            store::save_mail_export(conn, export)?;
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
    stored: &std::collections::BTreeMap<u32, StoredFile>,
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
                .is_none_or(|file| file.state != FileState::Retired)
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
            mark(conn, file.entry, classes, FileState::Read)?;
        }
        for file in listed.iter().filter(|file| retired(file)) {
            mark(conn, file.entry, &[], FileState::Retired)?;
        }
        if let Some(export) = &export {
            store::save_mail_export(conn, export)?;
        }
        Ok(())
    })?;
    Ok(JobRun::Finished)
}

/// Record one file's state, and its kinds once read or any are known.
fn mark(
    conn: &Connection,
    entry: u32,
    classes: &[Class],
    state: FileState,
) -> Result<(), PluginError> {
    let kinds = (!classes.is_empty() || state == FileState::Read).then(|| kinds_from(classes));
    Ok(store::save_file(conn, entry, kinds.as_ref(), state)?)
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
    store::clear_progress(conn)?;
    // The services found are kept, so a later read's add to them.
    store::save_domains(conn, &snap.domains)?;
    write_folder_sets(conn, &snap.folder_sets)?;
    if first || store::owner(conn)?.is_none() {
        store::save_owner(conn, snap.owner.as_deref())?;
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
        store::clear_extras_read(conn)?;
    }
    let had_filters = store::has_filter_file(conn)?;
    store::save_has_filter_file(conn, (had_filters && !first) || snap.filters.is_some())?;
    store::add_filters(conn, snap.filters.as_deref().unwrap_or_default())?;
    store::add_contacts(conn, &snap.contact_list)?;
    store::add_calendars(conn, &snap.calendar_list)?;
    if beside_imap {
        store::save_extra_archive(conn)?;
        let (contacts, calendars) = if first {
            (snap.contacts, snap.calendars)
        } else {
            let old = load_summary(conn)?;
            (
                old.as_ref().map_or(0, |s| s.contacts) + snap.contacts,
                old.as_ref().map_or(0, |s| s.calendars) + snap.calendars,
            )
        };
        store::save_extra_counts(conn, contacts, calendars)?;
    }
    Ok(())
}

pub(super) fn load_resume(ctx: &PluginContext) -> Result<Resume, PluginError> {
    ctx.with_db(|conn| {
        Ok(Resume {
            messages: store::progress(conn)?.unwrap_or(0),
            domains: load_domains(conn)?,
            folder_sets: load_folder_sets(conn)?,
        })
    })
}

fn load_domains(conn: &Connection) -> Result<BTreeSet<String>, PluginError> {
    Ok(store::domains(conn)?)
}

fn save_progress(
    conn: &Connection,
    messages: u64,
    domains: &BTreeSet<String>,
) -> Result<(), PluginError> {
    store::save_progress(conn, messages)?;
    Ok(store::save_domains(conn, domains)?)
}
