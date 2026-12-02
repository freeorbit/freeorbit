//! The Guides part's SQL for found guides, flags, and checked guides (GM-38,
//! GM-39), split from `store.rs` (MOD-399); `store` re-exports it, so callers
//! name it as before.

use freeorbit_plugin_api::{rusqlite, PluginError};
use rusqlite::{params, Connection, OptionalExtension};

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
