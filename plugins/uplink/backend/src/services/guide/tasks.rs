//! Tasks the user adds to a service, after ours (GM-31).

use freeorbit_plugin_api::rusqlite::params;
use freeorbit_plugin_api::{PluginContext, PluginError};

use super::*;

/// Add a task of the user's own after ours (GM-31). A blank name, or one a tab
/// of this service already has, ignoring case, adds nothing.
pub fn add_task(
    ctx: &PluginContext,
    organization: &str,
    name: &str,
) -> Result<ServiceGuide, PluginError> {
    add_task_with(ctx, organization, name, crate::services::catalog::shipped())
}

/// `add_task` with the catalog passed in.
pub fn add_task_with(
    ctx: &PluginContext,
    organization: &str,
    name: &str,
    catalog: &Catalog,
) -> Result<ServiceGuide, PluginError> {
    shipped_service(ctx, organization, catalog)?;
    if let Some(name) = free_name(ctx, organization, name, None)? {
        ctx.with_db(|conn| {
            let next: i64 = conn.query_row(
                "SELECT COALESCE(MAX(position), 0) + 1 FROM own_task WHERE organization = ?1",
                [organization],
                |row| row.get(0),
            )?;
            conn.execute(
                "INSERT INTO own_task (organization, id, name, position) VALUES (?1, ?2, ?3, ?4)",
                params![organization, format!("{OWN_TASK}{next}"), name, next],
            )?;
            Ok(())
        })?;
    }
    service_guide_with(ctx, organization, catalog)
}

/// Rename a task the user added. Ours cannot be renamed.
pub fn rename_task(
    ctx: &PluginContext,
    organization: &str,
    tab: &str,
    name: &str,
) -> Result<ServiceGuide, PluginError> {
    rename_task_with(
        ctx,
        organization,
        tab,
        name,
        crate::services::catalog::shipped(),
    )
}

/// `rename_task` with the catalog passed in.
pub fn rename_task_with(
    ctx: &PluginContext,
    organization: &str,
    tab: &str,
    name: &str,
    catalog: &Catalog,
) -> Result<ServiceGuide, PluginError> {
    shipped_service(ctx, organization, catalog)?;
    require_own_task(ctx, organization, tab)?;
    // A rename follows the add rules, and says so when it is refused (ERR-019).
    let name = free_name(ctx, organization, name, Some(tab))?.ok_or_else(|| {
        PluginError::Other("Give the task a name, one no other tab of this service has.".into())
    })?;
    ctx.with_db(|conn| {
        conn.execute(
            "UPDATE own_task SET name = ?3 WHERE organization = ?1 AND id = ?2",
            params![organization, tab, name],
        )?;
        Ok(())
    })?;
    service_guide_with(ctx, organization, catalog)
}

/// Remove a task the user added, and its guide. Ours cannot be removed.
pub fn remove_task(
    ctx: &PluginContext,
    organization: &str,
    tab: &str,
) -> Result<ServiceGuide, PluginError> {
    remove_task_with(ctx, organization, tab, crate::services::catalog::shipped())
}

/// `remove_task` with the catalog passed in.
pub fn remove_task_with(
    ctx: &PluginContext,
    organization: &str,
    tab: &str,
    catalog: &Catalog,
) -> Result<ServiceGuide, PluginError> {
    shipped_service(ctx, organization, catalog)?;
    require_own_task(ctx, organization, tab)?;
    ctx.with_db(|conn| {
        conn.execute(
            "DELETE FROM own_task WHERE organization = ?1 AND id = ?2",
            params![organization, tab],
        )?;
        conn.execute(
            "DELETE FROM own_guide WHERE organization = ?1 AND task = ?2",
            params![organization, tab],
        )?;
        // Its found guide goes too, so a task added later never inherits it (ERR-071).
        conn.execute(
            "DELETE FROM found_guide WHERE organization = ?1 AND task = ?2",
            params![organization, tab],
        )?;
        Ok(())
    })?;
    service_guide_with(ctx, organization, catalog)
}

/// A trimmed name no tab of the service has, ignoring case. None when it is
/// blank or taken. `renaming` is the tab whose own name does not count.
pub(super) fn free_name(
    ctx: &PluginContext,
    organization: &str,
    name: &str,
    renaming: Option<&str>,
) -> Result<Option<String>, PluginError> {
    let name: String = name.trim().chars().take(MAX_TASK_NAME).collect();
    if name.is_empty() {
        return Ok(None);
    }
    let lower = name.to_lowercase();
    let taken = TaskId::ALL
        .iter()
        .map(|task| task.label().to_lowercase())
        .chain(TaskId::ALL.iter().map(|task| task.id().to_owned()))
        .chain(
            own_tasks(ctx, organization)?
                .into_iter()
                .filter(|(id, _)| Some(id.as_str()) != renaming)
                .map(|(_, name)| name.to_lowercase()),
        )
        .any(|taken| taken == lower);
    Ok((!taken).then_some(name))
}

/// The user's own tasks for a service, in the order they added them.
pub(super) fn own_tasks(
    ctx: &PluginContext,
    organization: &str,
) -> Result<Vec<(String, String)>, PluginError> {
    let rows = ctx.with_db(|conn| read_own_tasks(conn, Some(organization)))?;
    Ok(rows.into_iter().map(|(_, id, name)| (id, name)).collect())
}

/// Every service's own tasks, as (tab id, name), in the order they were added.
pub(crate) fn all_own_tasks(
    ctx: &PluginContext,
) -> Result<std::collections::BTreeMap<String, Vec<(String, String)>>, PluginError> {
    let mut map = std::collections::BTreeMap::<String, Vec<(String, String)>>::new();
    for (organization, id, name) in ctx.with_db(|conn| read_own_tasks(conn, None))? {
        map.entry(organization).or_default().push((id, name));
    }
    Ok(map)
}

/// Own tasks as (service, tab id, name), each service's in the order they
/// were added: every service's, or one's (MOD-209).
pub(super) fn read_own_tasks(
    conn: &freeorbit_plugin_api::rusqlite::Connection,
    only: Option<&str>,
) -> Result<Vec<(String, String, String)>, PluginError> {
    let mut stmt = conn.prepare(
        "SELECT organization, id, name FROM own_task
         WHERE ?1 IS NULL OR organization = ?1 ORDER BY organization, position",
    )?;
    let rows = stmt.query_map([only], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Refuse a tab the service does not have.
pub(super) fn require_tab(
    ctx: &PluginContext,
    organization: &str,
    tab: &str,
) -> Result<(), PluginError> {
    if TaskId::parse(tab).is_some() {
        return Ok(());
    }
    require_own_task(ctx, organization, tab)
}

/// Refuse anything but a task the user added to this service.
pub(super) fn require_own_task(
    ctx: &PluginContext,
    organization: &str,
    tab: &str,
) -> Result<(), PluginError> {
    if own_tasks(ctx, organization)?
        .iter()
        .any(|(id, _)| id == tab)
    {
        return Ok(());
    }
    Err(PluginError::Other(
        "That task is not on this service any more.".into(),
    ))
}
