//! The Jobs part's SQL and row mapping (FREE-STORE, D-APP-087, D-APP-091):
//! the `job` table, as docs/app/data-model.md#jobs says. A job's id outside
//! the database is `<plugin>:<kind>`; the app's own jobs have a null plugin.

use freeorbit_plugin_api::{JobSnapshot, JobState};
use rusqlite::{params, Connection};

use crate::error::CoreError;

/// Record how far a job has got.
pub(crate) fn report(
    db: &Connection,
    id: &str,
    done: u64,
    total: u64,
    message: &str,
) -> Result<(), CoreError> {
    let (owner, kind) = owner_kind(id);
    db.execute(
        "UPDATE job SET done_count = ?3, total_count = ?4, message = ?5
         WHERE ifnull(plugin_id, '') = ?1 AND kind = ?2",
        params![owner, kind, done as i64, total as i64, message],
    )?;
    Ok(())
}

/// Mark a job failed, with the reason the user sees.
pub(crate) fn set_failed(db: &Connection, id: &str, message: &str) -> Result<(), CoreError> {
    let (owner, kind) = owner_kind(id);
    db.execute(
        "UPDATE job SET state = 'failed', message = ?3 WHERE ifnull(plugin_id, '') = ?1 AND kind = ?2",
        params![owner, kind, message],
    )?;
    Ok(())
}

/// Mark a job paused, so it can carry on later.
pub(crate) fn set_paused(db: &Connection, id: &str) -> Result<(), CoreError> {
    let (owner, kind) = owner_kind(id);
    db.execute(
        "UPDATE job SET state = 'paused' WHERE ifnull(plugin_id, '') = ?1 AND kind = ?2",
        params![owner, kind],
    )?;
    Ok(())
}

/// A quit leaves a running job paused, so the next launch can resume it.
pub fn pause_interrupted(db: &Connection) -> Result<(), CoreError> {
    db.execute(
        "UPDATE job SET state = 'paused' WHERE state = 'running'",
        [],
    )?;
    Ok(())
}

/// Every job, for the shell's status bar and the pages.
pub fn list(db: &Connection) -> Result<Vec<JobSnapshot>, CoreError> {
    let mut stmt = db.prepare(
        "SELECT ifnull(plugin_id, ?1), kind, title, part, state, done_count, total_count, message
         FROM job ORDER BY id",
    )?;
    let rows = stmt
        .query_map(params![APP_JOBS], |row| {
            let plugin_id: String = row.get(0)?;
            let kind: String = row.get(1)?;
            Ok(JobSnapshot {
                id: job_id(&plugin_id, &kind),
                plugin_id,
                kind,
                title: row.get(2)?,
                part: row.get(3)?,
                state: parse_state(&row.get::<_, String>(4)?),
                done: row.get::<_, i64>(5)? as u64,
                total: row.get::<_, i64>(6)? as u64,
                message: row.get(7)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

/// Put a job on the list as running, from no progress.
pub fn start(
    db: &Connection,
    plugin_id: &str,
    kind: &str,
    title: &str,
    part: &str,
) -> Result<JobSnapshot, CoreError> {
    let id = job_id(plugin_id, kind);
    db.execute(
        "INSERT INTO job (plugin_id, kind, state, title, part)
         VALUES (?1, ?2, 'running', ?3, ?4)
         ON CONFLICT(ifnull(plugin_id, ''), kind) DO UPDATE SET
            state = 'running', title = ?3, part = ?4, done_count = 0, total_count = 0, message = ''",
        params![super::owner_of(plugin_id), kind, title, part],
    )?;
    Ok(snapshot(db, &id)?.expect("the job was just written"))
}

/// Set this plugin's paused jobs running.
pub fn resume_plugin(db: &Connection, plugin_id: &str) -> Result<(), CoreError> {
    db.execute(
        "UPDATE job SET state = 'running' WHERE plugin_id = ?1 AND state = 'paused'",
        params![plugin_id],
    )?;
    Ok(())
}

/// Set this plugin's running jobs paused.
pub fn pause_plugin(db: &Connection, plugin_id: &str) -> Result<(), CoreError> {
    db.execute(
        "UPDATE job SET state = 'paused' WHERE plugin_id = ?1 AND state = 'running'",
        params![plugin_id],
    )?;
    Ok(())
}

/// Forget every job row of a plugin, for a delete or an uninstall (APP-08).
pub fn delete_plugin(db: &Connection, plugin_id: &str) -> Result<(), CoreError> {
    db.execute("DELETE FROM job WHERE plugin_id = ?1", params![plugin_id])?;
    Ok(())
}

/// Drop one job from the list.
pub fn delete_job(db: &Connection, plugin_id: &str, kind: &str) -> Result<(), CoreError> {
    db.execute(
        "DELETE FROM job WHERE ifnull(plugin_id, '') = ?1 AND kind = ?2",
        params![super::owner_of(plugin_id).unwrap_or(""), kind],
    )?;
    Ok(())
}

/// A job id's owner as the unique index reads it ('' for the app), and its kind.
fn owner_kind(id: &str) -> (&str, &str) {
    let (plugin_id, kind) = id.split_once(':').unwrap_or((id, ""));
    (super::owner_of(plugin_id).unwrap_or(""), kind)
}

pub(crate) fn snapshot(db: &Connection, id: &str) -> Result<Option<JobSnapshot>, CoreError> {
    Ok(list(db)?.into_iter().find(|job| job.id == id))
}

/// Set a job's state.
pub(crate) fn set_state(db: &Connection, id: &str, state: JobState) -> Result<(), CoreError> {
    let label = match state {
        JobState::Paused => "paused",
        JobState::Done => "done",
        JobState::Running => "running",
        JobState::Failed => "failed",
    };
    let (owner, kind) = owner_kind(id);
    db.execute(
        "UPDATE job SET state = ?3 WHERE ifnull(plugin_id, '') = ?1 AND kind = ?2",
        params![owner, kind, label],
    )?;
    Ok(())
}

/// Forget every job, as a restored backup must: none runs until the user
/// starts it again (SEC-TRUST).
pub(crate) fn delete_all(db: &Connection) -> Result<(), CoreError> {
    db.execute("DELETE FROM job", [])?;
    Ok(())
}

/// The owner of jobs that are the app's, not a plugin's. No plugin can use it.
pub(crate) const APP_JOBS: &str = freeorbit_plugin_api::RESERVED_ID;

/// A job's id outside the database, for a plugin's kind of job: one row per
/// kind. The row is keyed by its owner and kind (docs/app/data-model.md).
pub fn job_id(plugin_id: &str, kind: &str) -> String {
    format!("{plugin_id}:{kind}")
}

fn parse_state(value: &str) -> JobState {
    match value {
        "running" => JobState::Running,
        "paused" => JobState::Paused,
        "failed" => JobState::Failed,
        "done" => JobState::Done,
        _ => JobState::Failed,
    }
}
