//! The guides runs found, as kept on this machine (GM-37, GM-38.5): read by
//! a service's guide tabs, the Guides tab, the export, and the ship tool.

use std::collections::BTreeMap;

use freeorbit_plugin_api::{rusqlite, PluginContext, PluginError};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::services::catalog::{GuideSection, GuideSource, TaskId};

/// A found guide read back past this size is refused (GM-37.18).
const MAX_GUIDE_BYTES: usize = 262_144;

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

/// A tab's name: a built-in task's label, or the name the user gave their own
/// task. None for an own task that is gone.
pub fn tab_label(tab: &str, own_name: Option<String>) -> Option<String> {
    TaskId::parse(tab)
        .map(|t| t.label().to_owned())
        .or(own_name)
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
        let Some(label) = tab_label(&task, own_name) else {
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

/// The services with a found guide not checked yet, read without parsing
/// the guides (PERF-035). It leaves out what `read_found` does: a guide whose
/// added task is gone, one too large, and one not in a stored guide's shape.
pub fn unchecked_organizations(
    conn: &Connection,
) -> Result<std::collections::BTreeSet<String>, PluginError> {
    let rows: Vec<(String, String, bool)> = conn
        .prepare(
            "SELECT f.organization, f.task, t.name IS NOT NULL
             FROM found_guide f
             LEFT JOIN own_task t ON t.organization = f.organization AND t.id = f.task
             WHERE f.checked IS NULL AND length(f.guide) <= ?1 AND json_valid(f.guide)
               AND json_extract(f.guide, '$.coverage') IN ('covered', 'not-covered')",
        )?
        .query_map([MAX_GUIDE_BYTES as i64], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })?
        .collect::<Result<_, _>>()?;
    Ok(rows
        .into_iter()
        .filter(|(_, task, own)| *own || TaskId::parse(task).is_some())
        .map(|(organization, _, _)| organization)
        .collect())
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
        // PERF-035: the unchecked services, read without parsing, are the
        // ones read_found keeps.
        conn.execute(
            "INSERT INTO found_guide (organization, task, guide, run, found) VALUES
               ('bad.test', 'change-email', '{\"coverage\":', 1, '2026-11-13'),
               ('gone.test', 'own-1', '{\"coverage\":\"not-covered\"}', 1, '2026-11-13')",
            [],
        )
        .unwrap();
        assert_eq!(
            unchecked_organizations(&conn)
                .unwrap()
                .into_iter()
                .collect::<Vec<_>>(),
            ["northbank.test"]
        );
    }
}
