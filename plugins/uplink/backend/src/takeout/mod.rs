//! Bring in a Takeout archive (GM-01) and summarise it (GM-02).
//! The archive is read in place. Forgetting drops the plugin's copy of the
//! path and the summary, and does not change the file.

use std::collections::{BTreeMap, BTreeSet};

use freeorbit_plugin_api::rusqlite::{params, Connection, OptionalExtension};
use freeorbit_plugin_api::{JobRun, JobSnapshot, JobState, PluginContext, PluginError};
use serde::{Deserialize, Serialize};
use specta::Type;

pub(crate) mod archive;
pub(crate) mod contacts;
pub(crate) mod filters;
pub(crate) mod mail_pass;
mod tgz;

use archive::Resume;

pub const FILE_KEY: &str = "takeout";
pub const JOB_KIND: &str = "takeout-read";
pub const JOB_TITLE: &str = "Reading your Takeout";
pub const JOB_PART: &str = "prepare";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TakeoutSummary {
    /// A JavaScript number holds these counts exactly.
    #[specta(type = specta_typescript::Number)]
    pub messages: u64,
    #[specta(type = specta_typescript::Number)]
    pub mailbox_bytes: u64,
    #[specta(type = specta_typescript::Number)]
    pub contacts: u64,
    #[specta(type = specta_typescript::Number)]
    pub calendars: u64,
    #[specta(type = specta_typescript::Number)]
    pub service_estimate: u64,
    /// Which of `mail`, `contacts`, and `calendars` were absent.
    pub missing: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum ReadPhase {
    None,
    Noted,
    Running,
    Paused,
    Failed,
    Ready,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PrepareStatus {
    pub file_name: Option<String>,
    /// A JavaScript number holds this size exactly.
    #[specta(type = specta_typescript::Number)]
    pub file_bytes: u64,
    pub file_parts: u32,
    /// The last part's name when the archive came in numbered parts, so the
    /// summary names the parts it read (GM-01.8). Parts run from 1 with no
    /// gap, so the first and last name them all.
    pub file_last_part: Option<String>,
    /// The picked archive is no longer where it was picked: moved or deleted.
    /// The step names it and offers to choose it again or forget it (GM-01.13).
    pub file_missing: bool,
    pub phase: ReadPhase,
    #[specta(type = specta_typescript::Number)]
    pub done: u64,
    #[specta(type = specta_typescript::Number)]
    pub total: u64,
    pub message: String,
    pub summary: Option<TakeoutSummary>,
    /// Mail comes from Gmail over IMAP (GM-26). `phase` is then Gmail's read.
    pub mail_from_gmail: bool,
    /// The Gmail connection, for the Advanced way in.
    pub gmail: crate::gmail_imap::GmailImap,
    /// Beside Gmail over IMAP: the archive read for contacts, calendars, and
    /// filters. `None` when no archive is picked.
    pub extras: Option<ReadPhase>,
    /// Why reading the archive stopped, beside mail from Gmail.
    pub extras_problem: Option<String>,
}

/// The name of part `parts` of an archive whose first part is `first`, such
/// as `takeout-003.zip` for `takeout-001.zip`. None for a single archive.
fn last_part(first: &str, parts: u32) -> Option<String> {
    if parts < 2 {
        return None;
    }
    let lower = first.to_ascii_lowercase();
    let ext = [".tar.gz", ".tgz", ".zip"]
        .into_iter()
        .find(|ext| lower.ends_with(ext))?;
    let stem = &first[..first.len() - ext.len()];
    let (head, number) = stem.rsplit_once('-')?;
    (number.len() == 3 && number.chars().all(|c| c.is_ascii_digit()))
        .then(|| format!("{head}-{parts:03}{}", &first[stem.len()..]))
}

/// Forget the archive. While Gmail over IMAP is connected, only what the
/// archive added is forgotten: contacts, calendars, and filters. Else
/// everything is, as `clear_all` says, and the archive is where mail comes from.
pub fn clear(ctx: &PluginContext) -> Result<(), PluginError> {
    if ctx.with_db(crate::gmail_imap::mail_is_from_gmail)? {
        if crate::gmail_imap::connected(ctx)? {
            return ctx.with_db(clear_extras);
        }
        // Gmail was disconnected, so the archive becomes where mail comes from.
        ctx.with_db(crate::gmail_imap::forget_gmail_as_mail)?;
    }
    clear_all(ctx)
}

/// Forget the read mail and everything taken from it: the summary, the
/// scan, and the move's saved files, checks, and folder choices. A new
/// archive, or a new Gmail connection, is a new snapshot, so none of that
/// applies to it.
pub(crate) fn clear_all(ctx: &PluginContext) -> Result<(), PluginError> {
    ctx.with_db(|conn| {
        conn.execute_batch(
            "DELETE FROM takeout_summary;
             DELETE FROM takeout_progress;
             DELETE FROM takeout_domain;
             DELETE FROM takeout_folder_set;
             DELETE FROM takeout_calendar;
             DELETE FROM found_service;
             DELETE FROM scan_progress;
             DELETE FROM move_item;
             DELETE FROM move_check;
             DELETE FROM move_mail_progress;
             DELETE FROM move_choice;
             DELETE FROM takeout_filter_file;
             DELETE FROM takeout_filter;
             DELETE FROM review_mark;
             DELETE FROM takeout_owner;
             DELETE FROM contact;
             DELETE FROM tell_pick;
             DELETE FROM archive_extras;
             DELETE FROM gmail_imap_message;",
        )?;
        crate::moving::copy::clear(conn)?;
        Ok(())
    })
}

/// Forget what an archive added beside Gmail over IMAP, and say so in the summary.
fn clear_extras(conn: &Connection) -> Result<(), PluginError> {
    conn.execute_batch(
        "DELETE FROM archive_extras;
         DELETE FROM contact;
         DELETE FROM tell_pick;
         DELETE FROM takeout_calendar;
         DELETE FROM takeout_filter_file;
         DELETE FROM takeout_filter;
         DELETE FROM move_item WHERE item IN ('contacts', 'calendar');
         UPDATE takeout_summary SET contacts = 0, calendars = 0, missing = 'contacts,calendars';",
    )?;
    Ok(())
}

/// An archive brought in beside Gmail over IMAP has been read for its
/// contacts, calendars, and filters.
pub(crate) fn archive_extras_read(conn: &Connection) -> Result<bool, PluginError> {
    Ok(conn
        .query_row("SELECT 1 FROM archive_extras WHERE id = 1", [], |_| Ok(()))
        .optional()?
        .is_some())
}

pub fn summary(ctx: &PluginContext) -> Result<Option<TakeoutSummary>, PluginError> {
    ctx.with_db(load_summary)
}

/// Where Prepare stands. `job` is the archive read, and `gmail_job` is
/// Gmail's read over IMAP.
pub fn status(
    ctx: &PluginContext,
    job: Option<&JobSnapshot>,
    gmail_job: Option<&JobSnapshot>,
) -> Result<PrepareStatus, PluginError> {
    let file = ctx.file(FILE_KEY)?;
    let summary = summary(ctx)?;
    let (mail_from_gmail, extras_read) = ctx.with_db(|conn| {
        Ok((
            crate::gmail_imap::mail_is_from_gmail(conn)?,
            archive_extras_read(conn)?,
        ))
    })?;
    let archive_job = job;
    let extras = (mail_from_gmail && file.is_some()).then(|| {
        if extras_read {
            ReadPhase::Ready
        } else {
            phase_of(archive_job, false, true)
        }
    });
    let extras_problem = archive_job
        .filter(|job| mail_from_gmail && job.state == JobState::Failed)
        .map(|job| job.message.clone());
    let job = if mail_from_gmail { gmail_job } else { job };
    let (done, total, message) = match job {
        Some(job) => (job.done, job.total, job.message.clone()),
        None => (0, 0, String::new()),
    };
    let phase = phase_of(job, summary.is_some(), file.is_some() && !mail_from_gmail);
    Ok(PrepareStatus {
        file_name: file.as_ref().map(|file| file.name.clone()),
        file_bytes: file.as_ref().map(|file| file.bytes).unwrap_or(0),
        file_parts: file.as_ref().map(|file| file.parts).unwrap_or(0),
        file_last_part: file
            .as_ref()
            .and_then(|file| last_part(&file.name, file.parts)),
        file_missing: file.as_ref().is_some_and(|file| file.missing),
        phase,
        done,
        total,
        message,
        summary,
        mail_from_gmail,
        gmail: crate::gmail_imap::view(ctx)?,
        extras,
        extras_problem,
    })
}

/// A read's phase from its job: ready once read, else what the job says,
/// else noted when there is something to read.
fn phase_of(job: Option<&JobSnapshot>, read: bool, noted: bool) -> ReadPhase {
    match job.map(|job| job.state) {
        _ if read => ReadPhase::Ready,
        Some(JobState::Running) => ReadPhase::Running,
        Some(JobState::Paused) => ReadPhase::Paused,
        Some(JobState::Failed) => ReadPhase::Failed,
        _ if noted => ReadPhase::Noted,
        _ => ReadPhase::None,
    }
}

/// Read the picked archive for the shape check, saving nothing.
pub fn inspect(ctx: &PluginContext) -> Result<archive::Snapshot, PluginError> {
    let (mut files, kind) = archive::open(ctx, FILE_KEY, archive::CHOOSE_ARCHIVE)?;
    archive::read_files(
        &mut files,
        kind,
        &Resume::fresh(),
        &mut || false,
        &mut |_, _| {},
    )
}

/// Read the picked archive. A pause keeps the messages already counted.
/// With mail coming from Gmail over IMAP, the archive adds only its
/// contacts, calendars, and filters, and the mail summary stays Gmail's.
pub fn read(ctx: &PluginContext, pause: &mut dyn FnMut() -> bool) -> Result<JobRun, PluginError> {
    let beside_imap = ctx.with_db(crate::gmail_imap::mail_is_from_gmail)?;
    let finished = if beside_imap {
        ctx.with_db(archive_extras_read)?
    } else {
        summary(ctx)?.is_some()
    };
    if finished {
        return Ok(JobRun::Finished);
    }
    let resume = if beside_imap {
        Resume::fresh()
    } else {
        load_resume(ctx)?
    };
    let (mut files, kind) = archive::open(ctx, FILE_KEY, archive::CHOOSE_ARCHIVE)?;
    let snap = archive::read_files(&mut files, kind, &resume, pause, &mut |done, total| {
        ctx.report(done, total, "Reading the archive");
    })?;
    if snap.paused {
        if !beside_imap {
            // One commit, so a pause saves all of it or none (ERR-074).
            ctx.with_tx(|conn| {
                save_progress(conn, snap.messages, &snap.domains)?;
                write_folder_sets(conn, &snap.folder_sets)
            })?;
        }
        return Ok(JobRun::Paused);
    }
    // The summary marks the read finished, so it lands in the same commit as
    // everything the read found: a quit between them cannot strand the job
    // with a summary and no contacts (ERR-074).
    ctx.with_tx(|conn| {
        if !beside_imap {
            save_summary(conn, &snap)?;
            write_folder_sets(conn, &snap.folder_sets)?;
        }
        conn.execute("DELETE FROM takeout_filter", [])?;
        conn.execute(
            "INSERT INTO takeout_filter_file (id, present) VALUES (1, ?1)
             ON CONFLICT(id) DO UPDATE SET present = ?1",
            params![snap.filters.is_some()],
        )?;
        for (n, filter) in snap.filters.iter().flatten().enumerate() {
            conn.execute(
                "INSERT INTO takeout_filter (n, criteria, action, forwards) VALUES (?1, ?2, ?3, ?4)",
                params![n as i64, filter.criteria, filter.action, filter.forwards],
            )?;
        }
        conn.execute("DELETE FROM contact", [])?;
        for (n, card) in snap.contact_list.iter().enumerate() {
            conn.execute(
                "INSERT INTO contact (n, name, emails) VALUES (?1, ?2, ?3)",
                params![n as i64, card.name, card.emails.join("\n")],
            )?;
        }
        if !beside_imap {
            conn.execute("DELETE FROM takeout_owner", [])?;
            if let Some(owner) = &snap.owner {
                conn.execute(
                    "INSERT INTO takeout_owner (id, address) VALUES (1, ?1)",
                    params![owner],
                )?;
            }
        }
        conn.execute("DELETE FROM takeout_calendar", [])?;
        for (name, events) in &snap.calendar_list {
            conn.execute(
                "INSERT OR REPLACE INTO takeout_calendar (name, events) VALUES (?1, ?2)",
                params![name, *events as i64],
            )?;
        }
        if beside_imap {
            conn.execute("INSERT OR REPLACE INTO archive_extras (id) VALUES (1)", [])?;
            let missing = [
                (snap.contacts == 0, "contacts"),
                (snap.calendars == 0, "calendars"),
            ]
            .iter()
            .filter(|(gone, _)| *gone)
            .map(|(_, name)| *name)
            .collect::<Vec<_>>()
            .join(",");
            conn.execute(
                "UPDATE takeout_summary SET contacts = ?1, calendars = ?2, missing = ?3",
                params![snap.contacts as i64, snap.calendars as i64, missing],
            )?;
        }
        Ok(())
    })?;
    Ok(JobRun::Finished)
}

fn load_resume(ctx: &PluginContext) -> Result<Resume, PluginError> {
    ctx.with_db(|conn| {
        let messages: Option<i64> = conn
            .query_row(
                "SELECT messages FROM takeout_progress WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .optional()?;
        let mut stmt = conn.prepare("SELECT domain FROM takeout_domain")?;
        let domains = stmt
            .query_map([], |row| row.get::<_, String>(0))?
            .collect::<Result<BTreeSet<_>, _>>()?;
        Ok(Resume {
            messages: messages.unwrap_or(0) as u64,
            domains,
            folder_sets: load_folder_sets(conn)?,
        })
    })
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
    conn.execute("DELETE FROM takeout_domain", [])?;
    for domain in domains {
        conn.execute(
            "INSERT INTO takeout_domain (domain) VALUES (?1)",
            params![domain],
        )?;
    }
    Ok(())
}

fn save_summary(conn: &Connection, snap: &archive::Snapshot) -> Result<(), PluginError> {
    write_summary(
        conn,
        &TakeoutSummary {
            messages: snap.messages,
            mailbox_bytes: snap.mailbox_bytes,
            contacts: snap.contacts,
            calendars: snap.calendars,
            service_estimate: snap.domains.len() as u64,
            missing: snap.missing.clone(),
        },
    )?;
    conn.execute("DELETE FROM takeout_progress", [])?;
    conn.execute("DELETE FROM takeout_domain", [])?;
    Ok(())
}

/// The one writer of the summary, for the archive read and Gmail's read.
pub(crate) fn write_summary(
    conn: &Connection,
    summary: &TakeoutSummary,
) -> Result<(), PluginError> {
    conn.execute(
        "INSERT INTO takeout_summary
            (id, messages, mailbox_bytes, contacts, calendars, service_estimate, missing)
         VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(id) DO UPDATE SET
            messages = ?1, mailbox_bytes = ?2, contacts = ?3, calendars = ?4,
            service_estimate = ?5, missing = ?6",
        params![
            summary.messages as i64,
            summary.mailbox_bytes as i64,
            summary.contacts as i64,
            summary.calendars as i64,
            summary.service_estimate as i64,
            summary.missing.join(","),
        ],
    )?;
    Ok(())
}

fn load_summary(
    conn: &freeorbit_plugin_api::rusqlite::Connection,
) -> Result<Option<TakeoutSummary>, PluginError> {
    let row = conn
        .query_row(
            "SELECT messages, mailbox_bytes, contacts, calendars, service_estimate, missing
             FROM takeout_summary WHERE id = 1",
            [],
            |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, i64>(4)?,
                    row.get::<_, String>(5)?,
                ))
            },
        )
        .optional()?;
    let Some((messages, mailbox_bytes, contacts, calendars, estimate, missing)) = row else {
        return Ok(None);
    };
    let missing = if missing.is_empty() {
        Vec::new()
    } else {
        missing.split(',').map(|part| part.to_owned()).collect()
    };
    Ok(Some(TakeoutSummary {
        messages: messages as u64,
        mailbox_bytes: mailbox_bytes as u64,
        contacts: contacts as u64,
        calendars: calendars as u64,
        service_estimate: estimate as u64,
        missing,
    }))
}

/// Messages per set of folders, kept through a pause and after the read.
pub(crate) fn load_folder_sets(
    conn: &freeorbit_plugin_api::rusqlite::Connection,
) -> Result<BTreeMap<String, u64>, PluginError> {
    let mut stmt = conn.prepare("SELECT folders, messages FROM takeout_folder_set")?;
    let rows = stmt
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)? as u64))
        })?
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    Ok(rows)
}

/// Each calendar in the archive with its event count, by name (MOD-105).
pub(crate) fn load_calendars(
    conn: &freeorbit_plugin_api::rusqlite::Connection,
) -> Result<Vec<(String, u64)>, PluginError> {
    let mut stmt = conn.prepare("SELECT name, events FROM takeout_calendar ORDER BY name")?;
    let rows = stmt
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)? as u64))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

/// The one writer of the folder sets, for the archive read and Gmail's read.
pub(crate) fn write_folder_sets(
    conn: &Connection,
    sets: &BTreeMap<String, u64>,
) -> Result<(), PluginError> {
    conn.execute("DELETE FROM takeout_folder_set", [])?;
    for (folders, messages) in sets {
        conn.execute(
            "INSERT INTO takeout_folder_set (folders, messages) VALUES (?1, ?2)",
            params![folders, *messages as i64],
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::{installed, ID};

    /// D-APP-079: how long a Takeout read takes to stop once paused, on an
    /// archive named by FREEORBIT_PERF_ARCHIVE (d27-huge, from
    /// `freeorbit-testdata generate uplink d27-huge`). Run by hand:
    /// `cargo test --release -p freeorbit-uplink time_a_paused_read -- --ignored --nocapture`.
    #[test]
    #[ignore = "timing: needs FREEORBIT_PERF_ARCHIVE"]
    fn time_a_paused_read() {
        use std::time::{Duration, Instant};
        let path = std::env::var("FREEORBIT_PERF_ARCHIVE").expect("FREEORBIT_PERF_ARCHIVE");
        let (_dir, core) = installed();
        core.note_file(ID, super::FILE_KEY, std::path::Path::new(&path))
            .unwrap();
        let ctx = core.context(ID).unwrap();
        let pause_at: u32 = std::env::var("FREEORBIT_PERF_PAUSE_AT")
            .map(|n| n.parse().unwrap())
            .unwrap_or(u32::MAX);
        let (mut calls, mut asked) = (0u32, None::<Instant>);
        let start = Instant::now();
        let run = super::read(&ctx, &mut || {
            calls += 1;
            if calls >= pause_at {
                asked.get_or_insert_with(Instant::now);
                return true;
            }
            false
        })
        .unwrap();
        let stopped = asked.map(|at| at.elapsed()).unwrap_or(Duration::ZERO);
        let domains: i64 = ctx
            .with_db(|conn| {
                Ok(conn.query_row("SELECT count(*) FROM takeout_domain", [], |r| r.get(0))?)
            })
            .unwrap_or(-1);
        println!(
            "read ran {:.1} s, {calls} pause checks, {domains} domains saved, {run:?}; pause to stop {} ms",
            start.elapsed().as_secs_f64(),
            stopped.as_millis()
        );
    }

    // GM-01.13: an archive moved after it was picked is named in the step's
    // status, which still loads, and a read says which file is gone.
    #[test]
    fn a_moved_archive_is_named_and_the_step_still_opens() {
        let (dir, core) = installed();
        let path = dir.path().join("takeout-001.zip");
        std::fs::write(&path, b"x").unwrap();
        core.note_file(ID, super::FILE_KEY, &path).unwrap();
        std::fs::remove_file(&path).unwrap();
        let ctx = core.context(ID).unwrap();
        let status = super::status(&ctx, None, None).unwrap();
        assert!(status.file_missing);
        assert_eq!(status.file_name.as_deref(), Some("takeout-001.zip"));
        let err = super::read(&ctx, &mut || false).unwrap_err().to_string();
        assert!(err.starts_with("takeout-001.zip is no longer"), "{err}");
    }

    // GM-01.5
    #[test]
    fn a_failed_read_leaves_no_summary() {
        let (dir, core) = installed();
        // A zip with no `Takeout/` folder: the reader's classes are in
        // takeout/archive.rs; this checks only that a failure keeps nothing.
        let path = dir.path().join("photos.zip");
        {
            use std::io::Write;
            let mut writer = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
            writer
                .start_file(
                    "Photos/IMG_0001.jpg",
                    zip::write::SimpleFileOptions::default(),
                )
                .unwrap();
            writer.write_all(b"\xFF\xD8\xFF\xD9").unwrap();
            writer.finish().unwrap();
        }
        core.note_file(ID, super::FILE_KEY, &path).unwrap();
        let ctx = core.context(ID).unwrap();
        let err = super::read(&ctx, &mut || false).unwrap_err();
        assert!(err.to_string().contains("does not look like"));
        assert!(super::summary(&ctx).unwrap().is_none());
    }

    // GM-01.8
    #[test]
    fn the_last_part_is_named_beside_the_first() {
        assert_eq!(
            super::last_part("takeout-20261028T000000Z-001.zip", 3).as_deref(),
            Some("takeout-20261028T000000Z-003.zip")
        );
        assert_eq!(
            super::last_part("Takeout-001.TAR.GZ", 12).as_deref(),
            Some("Takeout-012.TAR.GZ")
        );
        assert_eq!(super::last_part("takeout-001.zip", 1), None, "one archive");
        assert_eq!(super::last_part("takeout.zip", 2), None, "not numbered");
    }
}
