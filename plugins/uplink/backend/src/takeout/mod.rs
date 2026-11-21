//! Bring in a Takeout archive (GM-01) and summarise it (GM-02).
//! The archive is read in place. Forgetting drops the plugin's copy of the
//! path and the summary, and does not change the file.

use std::collections::BTreeMap;

use freeorbit_plugin_api::rusqlite::Connection;
use freeorbit_plugin_api::{JobSnapshot, JobState, PluginContext, PluginError};
use serde::{Deserialize, Serialize};
use specta::Type;

pub(crate) mod archive;
pub(crate) mod chosen;
pub(crate) mod contacts;
pub(crate) mod filters;
pub(crate) mod mail_pass;
mod read;
pub(crate) mod store;
mod tgz;

use archive::Resume;
pub use chosen::{ChosenFile, FilesAdded, OfferedArchiveFile, ReplaceAsk};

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
    /// The first chosen file's name, or with several, the export's.
    pub file_name: Option<String>,
    /// All the chosen files' sizes, added. A JavaScript number holds it exactly.
    #[specta(type = specta_typescript::Number)]
    pub file_bytes: u64,
    /// How many files are chosen.
    pub file_parts: u32,
    /// The one export every chosen file belongs to, to name them by; None
    /// with files of several exports or none.
    pub file_export: Option<String>,
    /// Files added after the read are being read (D-GM-152).
    pub reading_new: bool,
    /// The last chosen file's name when there are several, so the summary
    /// names the files it read (GM-01.8).
    pub file_last_part: Option<String>,
    /// A chosen file is no longer where it was chosen: moved or deleted.
    /// The step names it and offers to choose it again or forget the
    /// archive (GM-01.13).
    pub file_missing: bool,
    /// Each chosen file, what it holds, and whether it was read (D-GM-149).
    pub files: Vec<ChosenFile>,
    /// The chosen exports' other files beside them (D-GM-153).
    pub offered: Vec<OfferedArchiveFile>,
    /// Parts left out of a chosen set, by name (D-GM-150).
    pub gaps: Vec<String>,
    /// A file with another export's mail, waiting on the user (D-GM-152).
    pub replace: Option<ReplaceAsk>,
    /// Why the files last added were refused, each with its name (D-GM-151).
    pub refused: Vec<String>,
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
    ctx.with_db(clear_read)
}

/// `clear_all` within a transaction the caller holds: this part's tables,
/// and the scan, move, picks, and Gmail messages taken from what was read.
pub(crate) fn clear_read(conn: &Connection) -> Result<(), PluginError> {
    store::clear_read(conn)?;
    crate::services::store::clear_archive_scan(conn)?;
    crate::moving::store::clear_all(conn)?;
    crate::tell::store::clear_picks(conn)?;
    crate::gmail_imap::store::clear_messages(conn)?;
    crate::moving::copy::clear(conn)?;
    Ok(())
}

/// Forget what an archive added beside Gmail over IMAP, and say so in the summary.
fn clear_extras(conn: &Connection) -> Result<(), PluginError> {
    store::clear_extras(conn)?;
    crate::tell::store::clear_picks(conn)?;
    crate::moving::store::clear_contacts_and_calendars(conn)?;
    Ok(())
}

/// An archive brought in beside Gmail over IMAP has been read for its
/// contacts, calendars, and filters.
pub(crate) fn archive_extras_read(conn: &Connection) -> Result<bool, PluginError> {
    Ok(store::extra_archive_read(conn)?)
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
    let chosen = chosen::view(ctx)?;
    let file = chosen.files.first();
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
    let several = chosen.files.len() > 1;
    Ok(PrepareStatus {
        file_name: file.map(|file| file.name.clone()),
        file_bytes: chosen.files.iter().map(|file| file.bytes).sum(),
        file_parts: chosen.files.len() as u32,
        file_export: chosen.export.clone(),
        reading_new: summary.is_some()
            && archive_job.is_some_and(|job| job.state == JobState::Running),
        file_last_part: chosen
            .files
            .last()
            .filter(|_| several)
            .map(|file| file.name.clone()),
        file_missing: chosen.files.iter().any(|file| file.missing),
        files: chosen.files.clone(),
        offered: chosen.offered,
        gaps: chosen.gaps,
        replace: chosen.replace,
        refused: chosen.refused,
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
    let mut files = archive::open(ctx, FILE_KEY, archive::CHOOSE_ARCHIVE)?;
    archive::read_files(&mut files, &Resume::fresh(), &mut || false, &mut |_, _| {})
}

pub use read::read;

/// The one writer of the summary, for the archive read and Gmail's read.
pub(crate) fn write_summary(
    conn: &Connection,
    summary: &TakeoutSummary,
) -> Result<(), PluginError> {
    Ok(store::save_summary(conn, summary)?)
}

pub(crate) fn load_summary(conn: &Connection) -> Result<Option<TakeoutSummary>, PluginError> {
    Ok(store::summary(conn)?)
}

/// Messages per set of folders, kept through a pause and after the read.
pub(crate) fn load_folder_sets(conn: &Connection) -> Result<BTreeMap<String, u64>, PluginError> {
    Ok(store::folder_sets(conn)?)
}

/// Each calendar in the archive with its event count, by name (MOD-105).
pub(crate) fn load_calendars(conn: &Connection) -> Result<Vec<(String, u64)>, PluginError> {
    Ok(store::calendars(conn)?)
}

/// The one writer of the folder sets, for the archive read and Gmail's read.
pub(crate) fn write_folder_sets(
    conn: &Connection,
    sets: &BTreeMap<String, u64>,
) -> Result<(), PluginError> {
    Ok(store::save_folder_sets(conn, sets)?)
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

    /// PERF-048: how long Prepare's status takes with a chosen file in a
    /// 5,000-entry folder, against the 200 ms page budget: 2.6 ms in a debug
    /// build on 2026-11-21, so the offered list is not cached. Run by hand:
    /// `cargo test -p freeorbit-uplink time_prepare_status -- --ignored --nocapture`.
    #[test]
    #[ignore = "timing"]
    fn time_prepare_status_in_a_big_folder() {
        let (dir, core) = installed();
        let folder = dir.path().join("Downloads");
        std::fs::create_dir(&folder).unwrap();
        for n in 0..5_000 {
            std::fs::write(folder.join(format!("file-{n:04}.pdf")), b"x").unwrap();
        }
        for part in 2..=4 {
            let name = format!("takeout-20261019T081234Z-1-{part:03}.zip");
            std::fs::write(folder.join(name), b"x").unwrap();
        }
        let path = folder.join("takeout-20261019T081234Z-1-001.zip");
        std::fs::write(&path, b"x").unwrap();
        core.note_file(ID, super::FILE_KEY, &path).unwrap();
        let ctx = core.context(ID).unwrap();
        let start = std::time::Instant::now();
        for _ in 0..20 {
            let status = super::status(&ctx, None, None).unwrap();
            assert_eq!(status.offered.len(), 3);
        }
        println!(
            "prepare status, 5,000-entry folder: {:?} each",
            start.elapsed() / 20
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
}
