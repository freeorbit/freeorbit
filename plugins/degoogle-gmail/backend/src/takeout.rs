//! Bring in a Takeout archive (GM-01) and summarise it (GM-02).
//! The archive is read in place. Forgetting drops the plugin's copy of the
//! path and the summary, and does not change the file.

use std::collections::{BTreeMap, BTreeSet};

use dealphabet_plugin_api::rusqlite::{params, OptionalExtension};
use dealphabet_plugin_api::{JobRun, JobSnapshot, JobState, PluginContext, PluginError};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::archive::{self, Resume};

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
    pub phase: ReadPhase,
    #[specta(type = specta_typescript::Number)]
    pub done: u64,
    #[specta(type = specta_typescript::Number)]
    pub total: u64,
    pub message: String,
    pub summary: Option<TakeoutSummary>,
}

/// Forget the read archive and everything taken from it: the summary, the
/// scan, and the move's saved files, checks, and folder choices. A new
/// archive is a new snapshot, so none of that applies to it.
pub fn clear(ctx: &PluginContext) -> Result<(), PluginError> {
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
             DELETE FROM tell_pick;",
        )?;
        crate::copy::clear(conn)?;
        Ok(())
    })
}

pub fn summary(ctx: &PluginContext) -> Result<Option<TakeoutSummary>, PluginError> {
    ctx.with_db(load_summary)
}

pub fn status(
    ctx: &PluginContext,
    job: Option<&JobSnapshot>,
) -> Result<PrepareStatus, PluginError> {
    let file = ctx.file(FILE_KEY)?;
    let summary = summary(ctx)?;
    let (done, total, message) = match job {
        Some(job) => (job.done, job.total, job.message.clone()),
        None => (0, 0, String::new()),
    };
    let phase = if summary.is_some() {
        ReadPhase::Ready
    } else if matches!(job.map(|job| job.state), Some(JobState::Running)) {
        ReadPhase::Running
    } else if matches!(job.map(|job| job.state), Some(JobState::Paused)) {
        ReadPhase::Paused
    } else if matches!(job.map(|job| job.state), Some(JobState::Failed)) {
        ReadPhase::Failed
    } else if file.is_some() {
        ReadPhase::Noted
    } else {
        ReadPhase::None
    };
    Ok(PrepareStatus {
        file_name: file.as_ref().map(|file| file.name.clone()),
        file_bytes: file.as_ref().map(|file| file.bytes).unwrap_or(0),
        file_parts: file.as_ref().map(|file| file.parts).unwrap_or(0),
        phase,
        done,
        total,
        message,
        summary,
    })
}

/// Read the picked archive for the shape check, saving nothing.
pub fn inspect(ctx: &PluginContext) -> Result<archive::Snapshot, PluginError> {
    let info = ctx
        .file(FILE_KEY)?
        .ok_or_else(|| PluginError::Other("Choose a Takeout archive first.".into()))?;
    let kind = archive::kind_of(&info.name).map_err(PluginError::Other)?;
    let mut files = ctx.open_file(FILE_KEY)?;
    let fresh = Resume {
        messages: 0,
        domains: BTreeSet::new(),
        folder_sets: BTreeMap::new(),
    };
    archive::read_files(&mut files, kind, &fresh, &mut || false, &mut |_, _| {})
        .map_err(PluginError::Other)
}

/// Read the picked archive. A pause keeps the messages already counted.
pub fn read(ctx: &PluginContext, pause: &mut dyn FnMut() -> bool) -> Result<JobRun, PluginError> {
    if summary(ctx)?.is_some() {
        return Ok(JobRun::Finished);
    }
    let resume = load_resume(ctx)?;
    let info = ctx
        .file(FILE_KEY)?
        .ok_or_else(|| PluginError::Other("Choose a Takeout archive first.".into()))?;
    let mut files = ctx.open_file(FILE_KEY)?;
    if files.is_empty() {
        return Err(PluginError::Other("Choose a Takeout archive first.".into()));
    }
    let kind = archive::kind_of(&info.name).map_err(PluginError::Other)?;
    let snap = archive::read_files(&mut files, kind, &resume, pause, &mut |done, total| {
        ctx.report(done, total, "Reading the archive");
    })
    .map_err(PluginError::Other)?;
    if snap.paused {
        save_progress(ctx, snap.messages, &snap.domains)?;
        save_folder_sets(ctx, &snap.folder_sets)?;
        return Ok(JobRun::Paused);
    }
    save_summary(ctx, &snap)?;
    save_folder_sets(ctx, &snap.folder_sets)?;
    ctx.with_db(|conn| {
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
        conn.execute("DELETE FROM takeout_owner", [])?;
        if let Some(owner) = &snap.owner {
            conn.execute(
                "INSERT INTO takeout_owner (id, address) VALUES (1, ?1)",
                params![owner],
            )?;
        }
        conn.execute("DELETE FROM takeout_calendar", [])?;
        for (name, events) in &snap.calendar_list {
            conn.execute(
                "INSERT OR REPLACE INTO takeout_calendar (name, events) VALUES (?1, ?2)",
                params![name, *events as i64],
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
    ctx: &PluginContext,
    messages: u64,
    domains: &BTreeSet<String>,
) -> Result<(), PluginError> {
    ctx.with_db(|conn| {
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
    })
}

fn save_summary(ctx: &PluginContext, snap: &archive::Snapshot) -> Result<(), PluginError> {
    let missing = snap.missing.join(",");
    ctx.with_db(|conn| {
        conn.execute(
            "INSERT INTO takeout_summary
                (id, messages, mailbox_bytes, contacts, calendars, service_estimate, missing)
             VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(id) DO UPDATE SET
                messages = ?1, mailbox_bytes = ?2, contacts = ?3, calendars = ?4,
                service_estimate = ?5, missing = ?6",
            params![
                snap.messages as i64,
                snap.mailbox_bytes as i64,
                snap.contacts as i64,
                snap.calendars as i64,
                snap.domains.len() as i64,
                missing,
            ],
        )?;
        conn.execute("DELETE FROM takeout_progress", [])?;
        conn.execute("DELETE FROM takeout_domain", [])?;
        Ok(())
    })
}

fn load_summary(
    conn: &dealphabet_plugin_api::rusqlite::Connection,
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
    conn: &dealphabet_plugin_api::rusqlite::Connection,
) -> Result<BTreeMap<String, u64>, PluginError> {
    let mut stmt = conn.prepare("SELECT folders, messages FROM takeout_folder_set")?;
    let rows = stmt
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)? as u64))
        })?
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    Ok(rows)
}

fn save_folder_sets(ctx: &PluginContext, sets: &BTreeMap<String, u64>) -> Result<(), PluginError> {
    ctx.with_db(|conn| {
        conn.execute("DELETE FROM takeout_folder_set", [])?;
        for (folders, messages) in sets {
            conn.execute(
                "INSERT INTO takeout_folder_set (folders, messages) VALUES (?1, ?2)",
                params![folders, *messages as i64],
            )?;
        }
        Ok(())
    })
}
