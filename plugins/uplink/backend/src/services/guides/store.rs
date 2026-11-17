//! What the Guides tab keeps: each run and its services, the guides found, and
//! the user's ticks in Find new (GM-36 to GM-38, GM-40). Found guides stay on
//! this machine (GM-38.5).

use std::collections::BTreeMap;

use freeorbit_plugin_api::{rusqlite, PluginContext, PluginError};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::services::catalog::{GuideSection, GuideSource, TaskId};

/// A found guide read back past this size is refused (GM-37.18).
const MAX_GUIDE_BYTES: usize = 262_144;

/// The app's today, `YYYY-MM-DD` in the user's zone, as found and checked
/// dates are kept (GM-38.11).
pub fn today(ctx: &PluginContext) -> String {
    crate::mail::day::Clock::today_text(ctx)
}

/// One found guide, as stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "coverage", rename_all = "kebab-case")]
pub enum StoredGuide {
    Covered {
        sections: Vec<GuideSection>,
        sources: Vec<GuideSource>,
    },
    NotCovered,
}

/// A found guide with its run and dates, `YYYY-MM-DD` in the user's zone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundGuide {
    pub organization: String,
    /// The tab's id: a built-in task's, or `own-<n>` for one the user added
    /// (GM-36.4).
    pub task: String,
    /// The task's name: a built-in task's label, or the name the user gave it.
    pub label: String,
    pub guide: StoredGuide,
    pub run: i64,
    pub found: String,
    pub checked: Option<String>,
}

/// How one service's part in a run stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum ServiceState {
    Waiting,
    Searching,
    Done,
    LeftOut,
    Failed,
}

impl ServiceState {
    fn id(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Searching => "searching",
            Self::Done => "done",
            Self::LeftOut => "left-out",
            Self::Failed => "failed",
        }
    }

    fn parse(id: &str) -> Self {
        match id {
            "searching" => Self::Searching,
            "done" => Self::Done,
            "left-out" => Self::LeftOut,
            "failed" => Self::Failed,
            _ => Self::Waiting,
        }
    }
}

/// How a run ended, or that it still goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum RunState {
    Running,
    Finished,
    /// The next service's estimate would have passed the cap (GM-37.13).
    AtCap,
    /// Stop, closing the app, AI off, or Claude disconnected (GM-37.4, GM-37.12, GM-37.14).
    Stopped,
    /// Claude refused the account (GM-37.8).
    Refused,
}

impl RunState {
    fn id(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Finished => "finished",
            Self::AtCap => "at-cap",
            Self::Stopped => "stopped",
            Self::Refused => "refused",
        }
    }

    fn parse(id: &str) -> Self {
        match id {
            "finished" => Self::Finished,
            "at-cap" => Self::AtCap,
            "stopped" => Self::Stopped,
            "refused" => Self::Refused,
            _ => Self::Running,
        }
    }
}

/// What a run does: find guides for services with none, or check existing
/// ones for newer steps (GM-39).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum RunKind {
    Find,
    Check,
}

impl RunKind {
    fn id(self) -> &'static str {
        match self {
            Self::Find => "find",
            Self::Check => "check",
        }
    }

    fn parse(id: &str) -> Self {
        match id {
            "check" => Self::Check,
            _ => Self::Find,
        }
    }
}

/// One service in a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunService {
    pub organization: String,
    pub state: ServiceState,
    pub reason: Option<String>,
    pub estimate_cents: u32,
    pub cost_micros: u64,
}

/// A run and its services, in the order they run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    pub id: i64,
    pub kind: RunKind,
    /// The user saw how it ended and went back to the list.
    pub seen: bool,
    pub started: String,
    pub cap_cents: u32,
    pub spent_micros: u64,
    pub state: RunState,
    /// Claude's own words, when it refused the account.
    pub said: Option<String>,
    pub services: Vec<RunService>,
}

/// Start a run of these services, each with its estimate, in order.
pub fn start_run(
    conn: &Connection,
    kind: RunKind,
    started: &str,
    cap_cents: u32,
    services: &[(String, u32)],
) -> Result<i64, PluginError> {
    conn.execute(
        "INSERT INTO guide_run (kind, started, cap_cents, state) VALUES (?1, ?2, ?3, 'running')",
        params![kind.id(), started, cap_cents],
    )?;
    let run = conn.last_insert_rowid();
    for (position, (organization, estimate)) in services.iter().enumerate() {
        conn.execute(
            "INSERT INTO guide_run_service (run, organization, position, state, estimate_cents)
             VALUES (?1, ?2, ?3, 'waiting', ?4)",
            params![run, organization, position as i64, estimate],
        )?;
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
        "UPDATE guide_run_service SET state = ?3, reason = ?4, cost_micros = cost_micros + ?5
         WHERE run = ?1 AND organization = ?2",
        params![run, organization, state.id(), reason, cost_micros as i64],
    )?;
    conn.execute(
        "UPDATE guide_run SET spent_micros = spent_micros + ?2 WHERE id = ?1",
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
        "UPDATE guide_run SET state = ?2, said = ?3 WHERE id = ?1",
        params![run, state.id(), said],
    )?;
    conn.execute(
        "UPDATE guide_run_service SET state = 'failed', reason = 'Stopped before it finished.'
         WHERE run = ?1 AND state = 'searching'",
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
    conn.execute("UPDATE guide_run SET seen = 1 WHERE id = ?1", params![run])?;
    Ok(())
}

/// Ask a run to start nothing more; what started finishes (GM-37).
pub fn ask_stop(conn: &Connection, run: i64) -> Result<(), PluginError> {
    conn.execute(
        "UPDATE guide_run SET stop_asked = 1 WHERE id = ?1",
        params![run],
    )?;
    Ok(())
}

/// Whether the user asked the run to stop.
pub fn stop_asked(conn: &Connection, run: i64) -> Result<bool, PluginError> {
    Ok(conn
        .query_row(
            "SELECT stop_asked FROM guide_run WHERE id = ?1",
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
            "SELECT id, started, cap_cents, spent_micros, state, said, kind, seen FROM guide_run
             WHERE (?1 IS NULL OR id = ?1) ORDER BY id DESC LIMIT 1",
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
            "SELECT organization, state, reason, estimate_cents, cost_micros FROM guide_run_service
             WHERE run = ?1 ORDER BY position",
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

/// Each finished service's cost, for the user's own average (D-GM-073).
pub fn finished_costs(conn: &Connection) -> Result<Vec<u64>, PluginError> {
    Ok(conn
        .prepare("SELECT cost_micros FROM guide_run_service WHERE state = 'done' ORDER BY rowid")?
        .query_map([], |row| row.get::<_, i64>(0))?
        .map(|cost| cost.map(|c| c.max(0) as u64))
        .collect::<Result<_, _>>()?)
}

/// Keep one found guide. It replaces an older found guide for that task.
pub fn keep_found(conn: &Connection, found: &FoundGuide) -> Result<(), PluginError> {
    let guide =
        serde_json::to_string(&found.guide).map_err(|err| PluginError::Other(err.to_string()))?;
    conn.execute(
        "INSERT INTO found_guide (organization, task, guide, run, found, checked)
         VALUES (?1, ?2, ?3, ?4, ?5, NULL)
         ON CONFLICT (organization, task) DO UPDATE SET
           guide = excluded.guide, run = excluded.run, found = excluded.found, checked = NULL",
        params![
            found.organization,
            found.task,
            guide,
            found.run,
            found.found
        ],
    )?;
    Ok(())
}

/// The services whose Find new row asks Delete account too (GM-36.4).
pub fn delete_asked(conn: &Connection) -> Result<std::collections::BTreeSet<String>, PluginError> {
    Ok(conn
        .prepare("SELECT organization FROM guide_delete_ask")?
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
            "INSERT OR IGNORE INTO guide_delete_ask (organization) VALUES (?1)",
            params![organization],
        )?,
        false => conn.execute(
            "DELETE FROM guide_delete_ask WHERE organization = ?1",
            params![organization],
        )?,
    };
    Ok(())
}

/// Every found guide, by service and task.
pub fn found_guides(
    ctx: &PluginContext,
) -> Result<BTreeMap<(String, String), FoundGuide>, PluginError> {
    ctx.with_db(|conn| read_found(conn, None))
}

/// One service's found guides, read by its key (PERF-019).
pub fn found_guides_of(
    ctx: &PluginContext,
    organization: &str,
) -> Result<BTreeMap<(String, String), FoundGuide>, PluginError> {
    ctx.with_db(|conn| read_found(conn, Some(organization)))
}

/// Every found guide in the database, or one service's. One too large or not
/// in its shape is left out (GM-37.18).
fn read_found(
    conn: &Connection,
    only: Option<&str>,
) -> Result<BTreeMap<(String, String), FoundGuide>, PluginError> {
    type Row = (
        String,
        String,
        String,
        i64,
        String,
        Option<String>,
        Option<String>,
    );
    let rows: Vec<Row> = conn
        .prepare(
            "SELECT f.organization, f.task, f.guide, f.run, f.found, f.checked, t.name
             FROM found_guide f
             LEFT JOIN own_task t ON t.organization = f.organization AND t.id = f.task
             WHERE ?1 IS NULL OR f.organization = ?1",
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
        .collect::<Result<_, _>>()?;
    let mut map = BTreeMap::new();
    for (organization, task, json, run, found, checked, own_name) in rows {
        // A found guide whose added task is gone is not shown; removing the
        // task also deletes it (ERR-071).
        let Some(label) = TaskId::parse(&task)
            .map(|t| t.label().to_owned())
            .or(own_name)
        else {
            continue;
        };
        if json.len() > MAX_GUIDE_BYTES {
            continue;
        }
        let Ok(guide) = serde_json::from_str(&json) else {
            continue;
        };
        map.insert(
            (organization.clone(), task.clone()),
            FoundGuide {
                organization,
                task,
                label,
                guide,
                run,
                found,
                checked,
            },
        );
    }
    Ok(map)
}

/// Mark found guides checked on `today` (GM-38.2, GM-40.3).
pub fn mark_checked(
    conn: &Connection,
    guides: &[(String, String)],
    today: &str,
) -> Result<(), PluginError> {
    for (organization, task) in guides {
        conn.execute(
            "UPDATE found_guide SET checked = ?3 WHERE organization = ?1 AND task = ?2",
            params![organization, task, today],
        )?;
    }
    Ok(())
}

/// A check found a found guide still matches: date it, with the pages read
/// now; its sections stay (GM-39.4).
pub fn recheck_found(
    conn: &Connection,
    organization: &str,
    task: &str,
    sources: &[GuideSource],
    today: &str,
) -> Result<(), PluginError> {
    let json: Option<String> = conn
        .query_row(
            "SELECT guide FROM found_guide WHERE organization = ?1 AND task = ?2",
            params![organization, task],
            |row| row.get(0),
        )
        .optional()?;
    let Some(mut guide) = json
        .filter(|json| json.len() <= MAX_GUIDE_BYTES)
        .and_then(|json| serde_json::from_str::<StoredGuide>(&json).ok())
    else {
        return Ok(());
    };
    if let StoredGuide::Covered { sources: kept, .. } = &mut guide {
        *kept = sources.to_vec();
    }
    let guide = serde_json::to_string(&guide).map_err(|err| PluginError::Other(err.to_string()))?;
    conn.execute(
        "UPDATE found_guide SET guide = ?3, checked = ?4 WHERE organization = ?1 AND task = ?2",
        params![organization, task, guide, today],
    )?;
    Ok(())
}

/// Remove found guides, and nothing else (GM-38.12).
pub fn discard(conn: &Connection, guides: &[(String, String)]) -> Result<usize, PluginError> {
    let mut gone = 0;
    for (organization, task) in guides {
        gone += conn.execute(
            "DELETE FROM found_guide WHERE organization = ?1 AND task = ?2",
            params![organization, task],
        )?;
    }
    Ok(gone)
}

/// The table that keeps a list's ticks: Find new's or Check existing's.
fn tick_table(kind: RunKind) -> &'static str {
    match kind {
        RunKind::Find => "guide_tick",
        RunKind::Check => "guide_check_tick",
    }
}

/// A list's ticks, once the user changed one; None until then (GM-36.3).
pub fn ticks(
    conn: &Connection,
    kind: RunKind,
) -> Result<Option<BTreeMap<String, bool>>, PluginError> {
    let rows: Vec<(String, bool)> = conn
        .prepare(&format!(
            "SELECT organization, ticked FROM {}",
            tick_table(kind)
        ))?
        .query_map([], |row| Ok((row.get(0)?, row.get::<_, i64>(1)? != 0)))?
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
    let table = tick_table(kind);
    conn.execute(&format!("DELETE FROM {table}"), [])?;
    let mut insert = conn.prepare_cached(&format!(
        "INSERT INTO {table} (organization, ticked) VALUES (?1, ?2)"
    ))?;
    for (organization, ticked) in ticks {
        insert.execute(params![organization, i64::from(*ticked)])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // GM-37.18: a found guide over 262,144 bytes is refused when read back.
    #[test]
    fn a_found_guide_past_the_size_is_not_read_back() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(concat!(
            "CREATE TABLE own_task (organization TEXT, id TEXT, name TEXT, position INTEGER);",
            include_str!("../../../migrations/0023-guides.sql")
        ))
        .unwrap();
        let small = FoundGuide {
            organization: "northbank.test".into(),
            task: "change-email".into(),
            label: "Change email".into(),
            guide: StoredGuide::NotCovered,
            run: 1,
            found: "2026-11-13".into(),
            checked: None,
        };
        keep_found(&conn, &small).unwrap();
        let big = "x".repeat(MAX_GUIDE_BYTES + 1);
        conn.execute(
            "INSERT INTO found_guide (organization, task, guide, run, found) VALUES ('big.test', 'change-email', ?1, 1, '2026-11-13')",
            params![big],
        )
        .unwrap();
        let read = read_found(&conn, None).unwrap();
        assert_eq!(read.len(), 1);
        assert!(read.contains_key(&("northbank.test".to_owned(), "change-email".to_owned())));
    }
}
