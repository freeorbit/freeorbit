//! The Guides part's SQL (FREE-STORE, D-APP-087): each run and its services,
//! the services asked Delete account, each list's ticks, the found and
//! checked guides, and the flags (GM-36 to GM-40), as
//! docs/plugins/uplink/data-model/guides.md says. It sits in `guide_store`, so
//! a service's guide tabs read it without importing `services::guides`
//! (NAME-016); the Guides tab names it `guides::store`.

use std::collections::BTreeMap;

pub use super::runs::{Run, RunKind, RunService, RunState, ServiceState};
use freeorbit_plugin_api::{rusqlite, PluginError};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use specta::Type;

use crate::services::catalog::TaskId;

/// Start a run of these services, each with its estimate, in order.
pub fn start_run(
    conn: &Connection,
    kind: RunKind,
    started: &str,
    cap_cents: u32,
    services: &[(String, u32)],
) -> Result<i64, PluginError> {
    conn.execute(
        "INSERT INTO guide_run (kind, started_on, cap_cents, state)
         VALUES (?1, ?2, ?3, 'running')",
        params![kind.id(), started, cap_cents],
    )?;
    let run = conn.last_insert_rowid();
    let mut insert = conn.prepare_cached(
        "INSERT INTO guide_run_service (guide_run_id, service_id, position, state, estimate_cents)
         SELECT ?1, id, ?3, 'waiting', ?4 FROM service WHERE organization = ?2",
    )?;
    for (position, (organization, estimate)) in services.iter().enumerate() {
        insert.execute(params![run, organization, position as i64, estimate])?;
    }
    Ok(run)
}

/// Record how one service stands, and add what it cost to the run.
pub fn set_service(
    conn: &Connection,
    run: i64,
    organization: &str,
    state: ServiceState,
    reason: Option<&str>,
    cost_micros: u64,
) -> Result<(), PluginError> {
    conn.execute(
        "UPDATE guide_run_service
         SET state = ?3, reason = ?4, cost_microdollars = cost_microdollars + ?5
         WHERE guide_run_id = ?1
           AND service_id = (SELECT id FROM service WHERE organization = ?2)",
        params![run, organization, state.id(), reason, cost_micros as i64],
    )?;
    conn.execute(
        "UPDATE guide_run SET spent_microdollars = spent_microdollars + ?2 WHERE id = ?1",
        params![run, cost_micros as i64],
    )?;
    Ok(())
}

/// End a run. A service still searching when it ends fails as stopped.
pub fn end_run(
    conn: &Connection,
    run: i64,
    state: RunState,
    said: Option<&str>,
) -> Result<(), PluginError> {
    conn.execute(
        "UPDATE guide_run SET state = ?2, refusal_text = ?3 WHERE id = ?1",
        params![run, state.id(), said],
    )?;
    conn.execute(
        "UPDATE guide_run_service SET state = 'failed', reason = 'Stopped before it finished.'
         WHERE guide_run_id = ?1 AND state = 'searching'",
        params![run],
    )?;
    Ok(())
}

/// A run the app's exit cut short is marked stopped at the next start, and
/// keeps what it found (GM-37.12).
pub fn stop_cut_runs(conn: &Connection) -> Result<(), PluginError> {
    let cut: Vec<i64> = conn
        .prepare("SELECT id FROM guide_run WHERE state = 'running'")?
        .query_map([], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    for run in cut {
        end_run(conn, run, RunState::Stopped, None)?;
    }
    Ok(())
}

/// The user saw how a run ended, so its summary is not shown again (ERR-069).
pub fn mark_seen(conn: &Connection, run: i64) -> Result<(), PluginError> {
    conn.execute(
        "UPDATE guide_run SET is_seen = 1 WHERE id = ?1",
        params![run],
    )?;
    Ok(())
}

/// Ask a run to start nothing more; what started finishes (GM-37).
pub fn ask_stop(conn: &Connection, run: i64) -> Result<(), PluginError> {
    conn.execute(
        "UPDATE guide_run SET is_stop_asked = 1 WHERE id = ?1",
        params![run],
    )?;
    Ok(())
}

/// Whether the user asked the run to stop.
pub fn stop_asked(conn: &Connection, run: i64) -> Result<bool, PluginError> {
    Ok(conn
        .query_row(
            "SELECT is_stop_asked FROM guide_run WHERE id = ?1",
            params![run],
            |row| row.get::<_, i64>(0),
        )
        .optional()?
        .is_some_and(|asked| asked != 0))
}

/// A run, or the latest when `id` is None.
pub fn run(conn: &Connection, id: Option<i64>) -> Result<Option<Run>, PluginError> {
    let head = conn
        .query_row(
            "SELECT id, started_on, cap_cents, spent_microdollars, state, refusal_text, kind, is_seen
             FROM guide_run WHERE (?1 IS NULL OR id = ?1) ORDER BY id DESC LIMIT 1",
            params![id],
            |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, Option<String>>(5)?,
                    row.get::<_, String>(6)?,
                    row.get::<_, i64>(7)? != 0,
                ))
            },
        )
        .optional()?;
    let Some((id, started, cap, spent, state, said, kind, seen)) = head else {
        return Ok(None);
    };
    let services = conn
        .prepare(
            "SELECT service.organization, guide_run_service.state, guide_run_service.reason,
                    guide_run_service.estimate_cents, guide_run_service.cost_microdollars
             FROM guide_run_service JOIN service ON service.id = guide_run_service.service_id
             WHERE guide_run_service.guide_run_id = ?1 ORDER BY guide_run_service.position",
        )?
        .query_map(params![id], |row| {
            Ok(RunService {
                organization: row.get(0)?,
                state: ServiceState::parse(&row.get::<_, String>(1)?),
                reason: row.get(2)?,
                estimate_cents: row.get::<_, i64>(3)?.clamp(0, i64::from(u32::MAX)) as u32,
                cost_micros: row.get::<_, i64>(4)?.max(0) as u64,
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok(Some(Run {
        id,
        kind: RunKind::parse(&kind),
        seen,
        started,
        cap_cents: cap.clamp(0, i64::from(u32::MAX)) as u32,
        spent_micros: spent.max(0) as u64,
        state: RunState::parse(&state),
        said,
        services,
    }))
}

/// The cap the last run used, for the next confirmation (GM-37.2).
pub fn last_cap(conn: &Connection) -> Result<Option<u32>, PluginError> {
    Ok(conn
        .query_row(
            "SELECT cap_cents FROM guide_run ORDER BY id DESC LIMIT 1",
            [],
            |row| row.get::<_, i64>(0),
        )
        .optional()?
        .map(|cap| cap.clamp(0, i64::from(u32::MAX)) as u32))
}

/// How many services finished, and their costs' total in microdollars,
/// for the user's own average (D-GM-073). Summed in the database, once a
/// read, so no row is carried out (PERF-087).
pub fn finished_costs(conn: &Connection) -> Result<(u64, u64), PluginError> {
    let (count, total) = conn
        .prepare_cached(
            "SELECT count(*), coalesce(sum(max(cost_microdollars, 0)), 0)
             FROM guide_run_service WHERE state = 'done'",
        )?
        .query_row([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)))?;
    Ok((count.max(0) as u64, total.max(0) as u64))
}

/// The services whose Find new row asks Delete account too (GM-36.4).
pub fn delete_asked(conn: &Connection) -> Result<std::collections::BTreeSet<String>, PluginError> {
    Ok(conn
        .prepare(
            "SELECT service.organization
             FROM guide_delete_ask JOIN service ON service.id = guide_delete_ask.service_id",
        )?
        .query_map([], |row| row.get(0))?
        .collect::<Result<_, _>>()?)
}

/// Ask Delete account for a service from its row, or stop asking it.
pub fn set_delete_asked(
    conn: &Connection,
    organization: &str,
    on: bool,
) -> Result<(), PluginError> {
    match on {
        true => conn.execute(
            "INSERT INTO guide_delete_ask (service_id)
             SELECT id FROM service WHERE organization = ?1
             ON CONFLICT (service_id) DO NOTHING",
            params![organization],
        )?,
        false => conn.execute(
            "DELETE FROM guide_delete_ask
             WHERE service_id = (SELECT id FROM service WHERE organization = ?1)",
            params![organization],
        )?,
    };
    Ok(())
}

impl TaskPicks {
    /// Whether the run asks this task; None for Unsubscribe, which no run picks.
    pub fn get(self, task: TaskId) -> Option<bool> {
        match task {
            TaskId::ChangeEmail => Some(self.change_email),
            TaskId::OtherEmails => Some(self.other_emails),
            TaskId::DeleteAccount => Some(self.delete_account),
            TaskId::Unsubscribe => None,
        }
    }

    fn set(&mut self, task: TaskId, on: bool) {
        match task {
            TaskId::ChangeEmail => self.change_email = on,
            TaskId::OtherEmails => self.other_emails = on,
            TaskId::DeleteAccount => self.delete_account = on,
            TaskId::Unsubscribe => {}
        }
    }
}

/// The tasks the next Find new run asks, for every ticked service (GM-36.12).
/// Change email and Other emails go where the category asks them; Delete
/// account goes to every listed service.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TaskPicks {
    pub change_email: bool,
    pub other_emails: bool,
    pub delete_account: bool,
}

impl Default for TaskPicks {
    /// As the category says, and Delete account off (D-GM-223).
    fn default() -> Self {
        Self {
            change_email: true,
            other_emails: true,
            delete_account: false,
        }
    }
}

/// The tasks the next Find new run asks, for every ticked service
/// (GM-36.12, D-GM-223): Change email, Other emails, Delete account.
pub fn task_picks(conn: &Connection) -> Result<TaskPicks, PluginError> {
    let mut picks = TaskPicks::default();
    let mut statement = conn.prepare("SELECT task, is_picked FROM guide_task_pick")?;
    let rows = statement.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, bool>(1)?))
    })?;
    for row in rows {
        let (id, on) = row?;
        let task = TaskId::parse(&id)
            .filter(|task| picks.get(*task).is_some())
            .ok_or_else(|| PluginError::Other(format!("`{id}` is not a task a run can pick")))?;
        picks.set(task, on);
    }
    Ok(picks)
}

/// Pick a task for the next Find new run, or leave it out.
pub fn set_task_pick(conn: &Connection, task: TaskId, on: bool) -> Result<(), PluginError> {
    conn.execute(
        "INSERT INTO guide_task_pick (task, is_picked) VALUES (?1, ?2)
         ON CONFLICT (task) DO UPDATE SET is_picked = excluded.is_picked",
        params![task.id(), on],
    )?;
    Ok(())
}

/// A list's ticks, once the user changed one; None until then (GM-36.3).
/// Find new's and Check existing's are kept apart, each its own table.
pub fn ticks(
    conn: &Connection,
    kind: RunKind,
) -> Result<Option<BTreeMap<String, bool>>, PluginError> {
    let sql = match kind {
        RunKind::Find => {
            "SELECT service.organization, guide_tick.is_ticked
             FROM guide_tick JOIN service ON service.id = guide_tick.service_id"
        }
        RunKind::Check => {
            "SELECT service.organization, guide_check_tick.is_ticked
             FROM guide_check_tick JOIN service ON service.id = guide_check_tick.service_id"
        }
    };
    let rows: Vec<(String, bool)> = conn
        .prepare(sql)?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<Result<_, _>>()?;
    Ok((!rows.is_empty()).then(|| rows.into_iter().collect()))
}

/// Save a list's ticks as the user left them; empty, the next list ticks
/// afresh.
pub fn set_ticks(
    conn: &Connection,
    kind: RunKind,
    ticks: &BTreeMap<String, bool>,
) -> Result<(), PluginError> {
    let (clear, insert) = match kind {
        RunKind::Find => (
            "DELETE FROM guide_tick",
            "INSERT INTO guide_tick (service_id, is_ticked)
             SELECT id, ?2 FROM service WHERE organization = ?1",
        ),
        RunKind::Check => (
            "DELETE FROM guide_check_tick",
            "INSERT INTO guide_check_tick (service_id, is_ticked)
             SELECT id, ?2 FROM service WHERE organization = ?1",
        ),
    };
    conn.execute(clear, [])?;
    let mut insert = conn.prepare_cached(insert)?;
    for (organization, ticked) in ticks {
        insert.execute(params![organization, ticked])?;
    }
    Ok(())
}

// Found guides, flags, and checked guides (GM-38, GM-39). The page names a
// task by its tab id: a built-in task's, or `own-<id>` for one the user added.

/// A found guide's row: the service and tab by the page's keys.
const FOUND_BY_TAB: &str = "service_id = (SELECT id FROM service WHERE organization = ?1) \
     AND (task = ?2 OR own_task_id = ?3)";

/// A found guide as stored: organization, tab id, guide JSON, run, found on,
/// checked on, and an own task's name.
pub(crate) type FoundRow = (
    String,
    String,
    String,
    i64,
    String,
    Option<String>,
    Option<String>,
);

/// Keep one found guide; it replaces an older one for that task, unchecked.
pub(crate) fn save_found(
    conn: &Connection,
    organization: &str,
    tab: &str,
    guide: &str,
    run: i64,
    found_on: &str,
) -> Result<(), PluginError> {
    let (task, own_task_id) = crate::services::store::task_of(tab);
    conn.execute(
        "INSERT INTO found_guide (service_id, task, own_task_id, guide_run_id, guide, found_on)
         SELECT id, ?2, ?3, ?4, ?5, ?6 FROM service WHERE organization = ?1
         ON CONFLICT (service_id, task) DO UPDATE SET
            guide = excluded.guide, guide_run_id = excluded.guide_run_id,
            found_on = excluded.found_on, checked_on = NULL
         ON CONFLICT (own_task_id) DO UPDATE SET
            guide = excluded.guide, guide_run_id = excluded.guide_run_id,
            found_on = excluded.found_on, checked_on = NULL",
        params![organization, task, own_task_id, run, guide, found_on],
    )?;
    Ok(())
}

/// Every found guide, or one service's.
pub(crate) fn found_rows(
    conn: &Connection,
    only: Option<&str>,
) -> Result<Vec<FoundRow>, PluginError> {
    Ok(conn
        .prepare_cached(
            "SELECT service.organization,
                    coalesce(found_guide.task, 'own-' || found_guide.own_task_id),
                    found_guide.guide, found_guide.guide_run_id, found_guide.found_on,
                    found_guide.checked_on, own_task.name
             FROM found_guide
             JOIN service ON service.id = found_guide.service_id
             LEFT JOIN own_task ON own_task.id = found_guide.own_task_id
             WHERE ?1 IS NULL OR service.organization = ?1",
        )?
        .query_map([only], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
                row.get(6)?,
            ))
        })?
        .collect::<Result<_, _>>()?)
}

/// The services with a found guide not checked yet, no larger than
/// `max_bytes` and in a stored guide's shape, read without parsing (PERF-035).
pub(crate) fn unchecked_found(
    conn: &Connection,
    max_bytes: usize,
) -> Result<std::collections::BTreeSet<String>, PluginError> {
    Ok(conn
        .prepare(
            "SELECT DISTINCT service.organization
             FROM found_guide JOIN service ON service.id = found_guide.service_id
             WHERE found_guide.checked_on IS NULL AND length(found_guide.guide) <= ?1
               AND json_extract(found_guide.guide, '$.coverage') IN ('covered', 'not-covered')",
        )?
        .query_map([max_bytes as i64], |row| row.get(0))?
        .collect::<Result<_, _>>()?)
}

/// One found guide's JSON.
pub(crate) fn found_json(
    conn: &Connection,
    organization: &str,
    tab: &str,
) -> Result<Option<String>, PluginError> {
    let (task, own_task_id) = crate::services::store::task_of(tab);
    // FOUND_BY_TAB is a constant above (FREE-SQL).
    Ok(conn
        .query_row(
            &format!("SELECT guide FROM found_guide WHERE {FOUND_BY_TAB}"),
            params![organization, task, own_task_id],
            |row| row.get(0),
        )
        .optional()?)
}

/// Date a found guide checked; with `guide`, its JSON is replaced too.
pub(crate) fn check_found(
    conn: &Connection,
    organization: &str,
    tab: &str,
    guide: Option<&str>,
    checked_on: &str,
) -> Result<(), PluginError> {
    let (task, own_task_id) = crate::services::store::task_of(tab);
    // FOUND_BY_TAB is a constant above (FREE-SQL).
    conn.prepare_cached(&format!(
        "UPDATE found_guide SET guide = coalesce(?4, guide), checked_on = ?5 WHERE {FOUND_BY_TAB}"
    ))?
    .execute(params![organization, task, own_task_id, guide, checked_on])?;
    Ok(())
}

/// Remove one found guide; how many went.
pub(crate) fn discard_found(
    conn: &Connection,
    organization: &str,
    tab: &str,
) -> Result<usize, PluginError> {
    let (task, own_task_id) = crate::services::store::task_of(tab);
    // FOUND_BY_TAB is a constant above (FREE-SQL).
    Ok(conn
        .prepare_cached(&format!("DELETE FROM found_guide WHERE {FOUND_BY_TAB}"))?
        .execute(params![organization, task, own_task_id])?)
}

/// A flag as stored: organization, task, flagged guide, reason, flagged on.
pub(crate) type FlagRow = (String, String, String, Option<String>, String);

/// Every flag, or one service's.
pub(crate) fn flag_rows(
    conn: &Connection,
    only: Option<&str>,
) -> Result<Vec<FlagRow>, PluginError> {
    Ok(conn
        .prepare_cached(
            "SELECT service.organization, guide_flag.task, guide_flag.flagged_guide,
                    guide_flag.reason, guide_flag.flagged_on
             FROM guide_flag JOIN service ON service.id = guide_flag.service_id
             WHERE ?1 IS NULL OR service.organization = ?1",
        )?
        .query_map([only], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ))
        })?
        .collect::<Result<_, _>>()?)
}

/// Flag a built-in task's guide, replacing any flag on it (GM-39.2).
pub(crate) fn save_flag(
    conn: &Connection,
    organization: &str,
    task: &str,
    flagged_guide: &str,
    reason: Option<&str>,
    flagged_on: &str,
) -> Result<(), PluginError> {
    conn.execute(
        "INSERT INTO guide_flag (service_id, task, flagged_guide, reason, flagged_on)
         SELECT id, ?2, ?3, ?4, ?5 FROM service WHERE organization = ?1
         ON CONFLICT (service_id, task) DO UPDATE SET
            flagged_guide = excluded.flagged_guide, reason = excluded.reason,
            flagged_on = excluded.flagged_on",
        params![organization, task, flagged_guide, reason, flagged_on],
    )?;
    Ok(())
}

/// Take a flag off (GM-39.6).
pub(crate) fn delete_flag(
    conn: &Connection,
    organization: &str,
    task: &str,
) -> Result<(), PluginError> {
    conn.execute(
        "DELETE FROM guide_flag
         WHERE service_id = (SELECT id FROM service WHERE organization = ?1) AND task = ?2",
        params![organization, task],
    )?;
    Ok(())
}

/// The days and sources checks gave our guides, as (organization, task,
/// checked on, sources JSON), or one service's.
pub(crate) fn checked_rows(
    conn: &Connection,
    only: Option<&str>,
) -> Result<Vec<(String, String, String, String)>, PluginError> {
    Ok(conn
        .prepare_cached(
            "SELECT service.organization, checked_guide.task, checked_guide.checked_on,
                    checked_guide.sources
             FROM checked_guide JOIN service ON service.id = checked_guide.service_id
             WHERE ?1 IS NULL OR service.organization = ?1",
        )?
        .query_map([only], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })?
        .collect::<Result<_, _>>()?)
}

/// A check found our guide still matches: date it, with the pages read now.
pub(crate) fn save_checked(
    conn: &Connection,
    organization: &str,
    task: &str,
    checked_on: &str,
    sources: &str,
) -> Result<(), PluginError> {
    conn.execute(
        "INSERT INTO checked_guide (service_id, task, checked_on, sources)
         SELECT id, ?2, ?3, ?4 FROM service WHERE organization = ?1
         ON CONFLICT (service_id, task) DO UPDATE SET
            checked_on = excluded.checked_on, sources = excluded.sources",
        params![organization, task, checked_on, sources],
    )?;
    Ok(())
}
