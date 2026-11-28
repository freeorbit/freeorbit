//! The Checklist store's order and marks: each service's status, the
//! services added by name, each one's category and place, and the
//! categories' order (GM-14, GM-15, GM-17, GM-32).

use std::collections::BTreeMap;

use freeorbit_plugin_api::rusqlite::{params, Connection, Result};

/// Each status the user set, by organization. A service with none is to do.
pub(crate) fn statuses(conn: &Connection) -> Result<BTreeMap<String, String>> {
    conn.prepare("SELECT organization, status FROM service WHERE status <> 'todo'")?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect()
}

/// The rows a mark on this row reaches: the row, and when it leads a
/// merged row, its parts, so what the user sets on a merged row is each
/// part's once they split it (GM-43.6, D-GM-194). `?1` is the organization.
pub(super) const AND_ITS_PARTS: &str = "(organization = ?1 OR merged_into_id = \
     (SELECT id FROM service WHERE organization = ?1 AND merged_into_id IS NULL))";

/// Record a status (GM-17), on a merged row's parts too. How many rows changed.
pub(crate) fn set_status(conn: &Connection, organization: &str, status: &str) -> Result<usize> {
    // AND_ITS_PARTS is a constant above (FREE-SQL).
    conn.execute(
        &format!("UPDATE service SET status = ?2 WHERE {AND_ITS_PARTS}"),
        params![organization, status],
    )
}

/// Added services by organization, with the name as typed (GM-32).
pub(crate) fn added(conn: &Connection) -> Result<BTreeMap<String, String>> {
    conn.prepare("SELECT organization, added_name FROM service WHERE added_name IS NOT NULL")?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect()
}

/// Each added service's place in the order added, first lowest (GM-15).
pub(crate) fn added_order(conn: &Connection) -> Result<BTreeMap<String, i64>> {
    conn.prepare("SELECT organization, id FROM service WHERE added_name IS NOT NULL")?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect()
}

/// Add a service by name, keyed `added:` and the name in lower case.
pub(crate) fn add_service(conn: &Connection, organization: &str, name: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO service (organization, added_name) VALUES (?1, ?2)",
        params![organization, name],
    )?;
    Ok(())
}

/// Remove an added service, and by cascade every row of it (GM-32, SEC-100).
/// How many were removed: none for a service the user did not add.
pub(crate) fn remove_added(conn: &Connection, organization: &str) -> Result<usize> {
    conn.execute(
        "DELETE FROM service WHERE organization = ?1 AND added_name IS NOT NULL",
        [organization],
    )
}

/// The categories the user moved services to, by organization (GM-14).
pub(crate) fn categories(conn: &Connection) -> Result<BTreeMap<String, String>> {
    conn.prepare("SELECT organization, category FROM service WHERE category IS NOT NULL")?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect()
}

/// Move a service to a category, at the suggested place in it (GM-14), a
/// merged row's parts too.
pub(crate) fn set_category(conn: &Connection, organization: &str, category: &str) -> Result<()> {
    // AND_ITS_PARTS is a constant above (FREE-SQL). Cached, since Confirm all
    // runs it for each service (PERF-088).
    conn.prepare_cached(&format!(
        "UPDATE service SET category = ?2, position = NULL WHERE {AND_ITS_PARTS}"
    ))?
    .execute(params![organization, category])?;
    Ok(())
}

/// Each service's place in its category, once the user reordered (GM-15).
pub(crate) fn positions(conn: &Connection) -> Result<BTreeMap<String, i64>> {
    conn.prepare("SELECT organization, position FROM service WHERE position IS NOT NULL")?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect()
}

/// Give each service in a group its place, in the group's order.
pub(crate) fn set_positions(conn: &Connection, group: &[String]) -> Result<()> {
    let mut update =
        conn.prepare_cached("UPDATE service SET position = ?2 WHERE organization = ?1")?;
    for (position, organization) in group.iter().enumerate() {
        update.execute(params![organization, position as i64])?;
    }
    Ok(())
}

/// The user's order of the categories (GM-15).
pub(crate) fn category_ranks(conn: &Connection) -> Result<BTreeMap<String, i64>> {
    conn.prepare("SELECT category, position FROM category_rank")?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect()
}

/// Replace the category order.
pub(crate) fn set_category_ranks(conn: &Connection, order: &[&str]) -> Result<()> {
    conn.execute("DELETE FROM category_rank", [])?;
    let mut insert =
        conn.prepare_cached("INSERT INTO category_rank (category, position) VALUES (?1, ?2)")?;
    for (position, category) in order.iter().enumerate() {
        insert.execute(params![category, position as i64])?;
    }
    Ok(())
}

/// Back to the suggested order (GM-15).
pub(crate) fn reset_order(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "DELETE FROM category_rank;
         UPDATE service SET position = NULL WHERE position IS NOT NULL;",
    )
}
