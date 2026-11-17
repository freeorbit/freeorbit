//! What Check existing keeps beside the guides: the user's flags, and the
//! dates a check gave our guides (GM-39). A flag's
//! reason stays on this machine: it is shown on its guide and nowhere else, and
//! never sent (D-GM-128).

use std::collections::BTreeMap;

use freeorbit_plugin_api::{rusqlite, PluginContext, PluginError};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use specta::Type;

use super::store::today;
use crate::services::catalog::{GuideSource, TaskId};

/// The longest flag reason kept.
const MAX_REASON_CHARS: usize = 500;

/// Which guide on a task a flag or a check is about. Never the user's own
/// (GM-39.10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum GuideWhich {
    Ours,
    Found,
}

impl GuideWhich {
    fn id(self) -> &'static str {
        match self {
            Self::Ours => "ours",
            Self::Found => "found",
        }
    }

    fn parse(id: &str) -> Self {
        match id {
            "found" => Self::Found,
            _ => Self::Ours,
        }
    }
}

/// A flag on one task's guide.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct GuideFlag {
    pub which: GuideWhich,
    /// The user's words, if any. Shown on its guide only.
    pub reason: Option<String>,
    /// `YYYY-MM-DD`, when it was flagged.
    pub flagged: String,
}

/// A date and sources a check gave our guide for a task, in place of the
/// shipped ones while newer (GM-39.4, GM-39.9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedOurs {
    pub checked: String,
    pub sources: Vec<GuideSource>,
}

/// Every flag, by service and task.
pub fn flags(ctx: &PluginContext) -> Result<BTreeMap<(String, TaskId), GuideFlag>, PluginError> {
    ctx.with_db(|conn| read_flags(conn, None))
}

/// One service's flags, read by its key (PERF-019).
pub fn flags_of(
    ctx: &PluginContext,
    organization: &str,
) -> Result<BTreeMap<(String, TaskId), GuideFlag>, PluginError> {
    ctx.with_db(|conn| read_flags(conn, Some(organization)))
}

fn read_flags(
    conn: &Connection,
    only: Option<&str>,
) -> Result<BTreeMap<(String, TaskId), GuideFlag>, PluginError> {
    let rows: Vec<(String, String, String, Option<String>, String)> = conn
        .prepare(
            "SELECT organization, task, which, reason, flagged FROM guide_flag
             WHERE ?1 IS NULL OR organization = ?1",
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
        .collect::<Result<_, _>>()?;
    Ok(rows
        .into_iter()
        .filter_map(|(organization, task, which, reason, flagged)| {
            let task = TaskId::parse(&task)?;
            Some((
                (organization, task),
                GuideFlag {
                    which: GuideWhich::parse(&which),
                    reason,
                    flagged,
                },
            ))
        })
        .collect())
}

/// Flag a task's guide as wrong, with an optional reason (GM-39.2).
pub fn flag(
    ctx: &PluginContext,
    organization: &str,
    task: TaskId,
    which: GuideWhich,
    reason: Option<&str>,
) -> Result<(), PluginError> {
    let reason = reason
        .map(str::trim)
        .filter(|r| !r.is_empty())
        .map(|r| r.chars().take(MAX_REASON_CHARS).collect::<String>());
    ctx.with_db(|conn| {
        conn.execute(
            "INSERT INTO guide_flag (organization, task, which, reason, flagged)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT (organization, task) DO UPDATE SET
               which = excluded.which, reason = excluded.reason, flagged = excluded.flagged",
            params![organization, task.id(), which.id(), reason, today(ctx)],
        )?;
        Ok(())
    })
}

/// Take a flag off; a check's answer does the same (GM-39.6).
pub fn unflag(conn: &Connection, organization: &str, task: TaskId) -> Result<(), PluginError> {
    conn.execute(
        "DELETE FROM guide_flag WHERE organization = ?1 AND task = ?2",
        params![organization, task.id()],
    )?;
    Ok(())
}

/// The dates and sources checks gave our guides, by service and task.
pub fn checked_ours(
    ctx: &PluginContext,
) -> Result<BTreeMap<(String, TaskId), CheckedOurs>, PluginError> {
    checked_ours_where(ctx, None)
}

/// One service's checks of our guides, read by its key (PERF-019).
pub fn checked_ours_of(
    ctx: &PluginContext,
    organization: &str,
) -> Result<BTreeMap<(String, TaskId), CheckedOurs>, PluginError> {
    checked_ours_where(ctx, Some(organization))
}

fn checked_ours_where(
    ctx: &PluginContext,
    only: Option<&str>,
) -> Result<BTreeMap<(String, TaskId), CheckedOurs>, PluginError> {
    ctx.with_db(|conn| {
        let rows: Vec<(String, String, String, String)> = conn
            .prepare(
                "SELECT organization, task, checked, sources FROM checked_guide
                 WHERE ?1 IS NULL OR organization = ?1",
            )?
            .query_map([only], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
            })?
            .collect::<Result<_, _>>()?;
        Ok(rows
            .into_iter()
            .filter_map(|(organization, task, checked, sources)| {
                let task = TaskId::parse(&task)?;
                let sources = serde_json::from_str(&sources).ok()?;
                Some(((organization, task), CheckedOurs { checked, sources }))
            })
            .collect())
    })
}

/// A check found our guide still matches: date it, with the pages read now.
pub fn keep_checked_ours(
    conn: &Connection,
    organization: &str,
    task: TaskId,
    sources: &[GuideSource],
    checked: &str,
) -> Result<(), PluginError> {
    let sources =
        serde_json::to_string(sources).map_err(|err| PluginError::Other(err.to_string()))?;
    conn.execute(
        "INSERT INTO checked_guide (organization, task, checked, sources) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (organization, task) DO UPDATE SET
           checked = excluded.checked, sources = excluded.sources",
        params![organization, task.id(), checked, sources],
    )?;
    Ok(())
}
