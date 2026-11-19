//! What the Guides tab keeps for its runs: each run and its services, the
//! services asked Delete account, and each list's ticks (GM-36, GM-37). The
//! guides a run finds are in `guide_store`.

use std::collections::BTreeMap;

use freeorbit_plugin_api::{rusqlite, PluginError};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use specta::Type;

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
