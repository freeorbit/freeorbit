//! The Checklist store's own tasks and guides: the tabs the user added to a
//! service, and the guides they wrote on any tab (GM-31).

use std::collections::BTreeSet;

use freeorbit_plugin_api::rusqlite::{params, Connection, Result};

/// A tab's task: a built-in task's id, or the id of a task the user added,
/// from its tab id `own-<id>`.
pub(crate) fn task_of(tab: &str) -> (Option<&str>, Option<i64>) {
    match tab.strip_prefix("own-").and_then(|n| n.parse().ok()) {
        Some(id) => (None, Some(id)),
        None => (Some(tab), None),
    }
}

/// Own tasks as (organization, tab id, name), each service's in the order
/// added: every service's, or one's (MOD-209).
pub(crate) fn own_tasks(
    conn: &Connection,
    only: Option<&str>,
) -> Result<Vec<(String, String, String)>> {
    conn.prepare_cached(
        "SELECT service.organization, 'own-' || own_task.id, own_task.name
         FROM own_task JOIN service ON service.id = own_task.service_id
         WHERE ?1 IS NULL OR service.organization = ?1
         ORDER BY service.organization, own_task.id",
    )?
    .query_map([only], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
    .collect()
}

/// Add a task to a service (GM-31).
pub(crate) fn add_task(conn: &Connection, organization: &str, name: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO own_task (service_id, name)
         SELECT id, ?2 FROM service WHERE organization = ?1",
        params![organization, name],
    )?;
    Ok(())
}

/// Rename a task the user added.
pub(crate) fn rename_task(
    conn: &Connection,
    organization: &str,
    tab: &str,
    name: &str,
) -> Result<()> {
    conn.execute(
        "UPDATE own_task SET name = ?3
         WHERE id = ?2 AND service_id = (SELECT id FROM service WHERE organization = ?1)",
        params![organization, task_of(tab).1, name],
    )?;
    Ok(())
}

/// Remove a task the user added; its own guide, found guide, and flag go by
/// cascade, so a task added later never inherits them (ERR-071).
pub(crate) fn remove_task(conn: &Connection, organization: &str, tab: &str) -> Result<()> {
    conn.execute(
        "DELETE FROM own_task
         WHERE id = ?2 AND service_id = (SELECT id FROM service WHERE organization = ?1)",
        params![organization, task_of(tab).1],
    )?;
    Ok(())
}

/// Every own guide as (organization, tab id, guide JSON).
pub(crate) fn own_guides(conn: &Connection) -> Result<Vec<(String, String, String)>> {
    conn.prepare(
        "SELECT service.organization, coalesce(own_guide.task, 'own-' || own_guide.own_task_id),
                own_guide.guide
         FROM own_guide JOIN service ON service.id = own_guide.service_id",
    )?
    .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
    .collect()
}

/// One service's own guides as (tab id, guide JSON, our sections' fingerprint).
pub(crate) fn own_guides_of(
    conn: &Connection,
    organization: &str,
) -> Result<Vec<(String, String, String)>> {
    conn.prepare_cached(
        "SELECT coalesce(own_guide.task, 'own-' || own_guide.own_task_id), own_guide.guide,
                own_guide.ours_fingerprint
         FROM own_guide JOIN service ON service.id = own_guide.service_id
         WHERE service.organization = ?1",
    )?
    .query_map([organization], |row| {
        Ok((row.get(0)?, row.get(1)?, row.get(2)?))
    })?
    .collect()
}

/// The organizations with an own guide on any tab.
pub(crate) fn with_own_guide(conn: &Connection) -> Result<BTreeSet<String>> {
    conn.prepare(
        "SELECT DISTINCT service.organization
         FROM own_guide JOIN service ON service.id = own_guide.service_id",
    )?
    .query_map([], |row| row.get(0))?
    .collect()
}

/// Save the user's guide on one tab, on a merged row's parts too when the
/// tab is a built-in task (GM-43.6); a task the user added is the lead's
/// alone, so its guide is not doubled. A guide saved from a side-panel
/// proposal stamps `proposal_saved_at`; an edit keeps the stamp it had, so a
/// later `updated_at` says it was edited since (D-GM-178).
pub(crate) fn save_own_guide(
    conn: &Connection,
    organization: &str,
    tab: &str,
    guide: &str,
    ours_fingerprint: &str,
    from_proposal: bool,
) -> Result<()> {
    let (task, own_task_id) = task_of(tab);
    // AND_ITS_PARTS is a constant (FREE-SQL).
    conn.execute(
        &format!(
            "INSERT INTO own_guide (service_id, task, own_task_id, guide, ours_fingerprint, proposal_saved_at)
         SELECT id, ?2, ?3, ?4, ?5,
                CASE WHEN ?6 THEN strftime('%Y-%m-%dT%H:%M:%SZ', 'now') END
         FROM service WHERE organization = ?1 OR (?3 IS NULL AND {})
         ON CONFLICT (service_id, task) DO UPDATE SET
            guide = excluded.guide, ours_fingerprint = excluded.ours_fingerprint,
            proposal_saved_at = coalesce(excluded.proposal_saved_at, own_guide.proposal_saved_at)
         ON CONFLICT (own_task_id) DO UPDATE SET
            guide = excluded.guide, ours_fingerprint = excluded.ours_fingerprint,
            proposal_saved_at = coalesce(excluded.proposal_saved_at, own_guide.proposal_saved_at)",
            super::order::AND_ITS_PARTS
        ),
        params![organization, task, own_task_id, guide, ours_fingerprint, from_proposal],
    )?;
    Ok(())
}

/// An own guide on a built-in task that was saved from a side-panel
/// proposal (GM-41, D-GM-162). Read only by a developer build.
#[cfg(feature = "dev-catalog")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PanelGuide {
    pub organization: String,
    pub task: String,
    pub guide: String,
    /// When the proposal was saved, an instant.
    pub saved_at: String,
    /// Changed after that Save (D-GM-163).
    pub is_edited: bool,
}

/// Every own guide on a built-in task saved from a side-panel proposal.
#[cfg(feature = "dev-catalog")]
pub(crate) fn panel_guides(conn: &Connection) -> Result<Vec<PanelGuide>> {
    conn.prepare(
        "SELECT service.organization, own_guide.task, own_guide.guide,
                own_guide.proposal_saved_at, own_guide.updated_at > own_guide.proposal_saved_at
         FROM own_guide JOIN service ON service.id = own_guide.service_id
         WHERE own_guide.task IS NOT NULL AND own_guide.proposal_saved_at IS NOT NULL
         ORDER BY service.organization, own_guide.task",
    )?
    .query_map([], |row| {
        Ok(PanelGuide {
            organization: row.get(0)?,
            task: row.get(1)?,
            guide: row.get(2)?,
            saved_at: row.get(3)?,
            is_edited: row.get(4)?,
        })
    })?
    .collect()
}

/// Remove the user's guide on one tab: Clear, or "Use our guide", on a
/// merged row's parts too, as saving one is.
pub(crate) fn clear_own_guide(conn: &Connection, organization: &str, tab: &str) -> Result<()> {
    let (task, own_task_id) = task_of(tab);
    // AND_ITS_PARTS is a constant (FREE-SQL).
    conn.execute(
        &format!(
            "DELETE FROM own_guide
             WHERE service_id IN (SELECT id FROM service WHERE {})
               AND (task = ?2 OR own_task_id = ?3)",
            super::order::AND_ITS_PARTS
        ),
        params![organization, task, own_task_id],
    )?;
    Ok(())
}
