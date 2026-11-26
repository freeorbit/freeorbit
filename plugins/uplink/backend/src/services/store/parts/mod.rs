//! One row per organization under two endings (GM-43, D-GM-202): which
//! rows the scan saw are parts of one merged row, and a split that keeps
//! them apart. Both parts stay rows; the part that leads is the one the
//! others point at in `service.merged_into_id`, and the checklist shows them
//! as one merged row.

use std::collections::BTreeMap;

use freeorbit_plugin_api::rusqlite::{params, Connection, Result};

use crate::services::scan::Org;

/// One shown archive row a merge can take, as [`merge_parts`] reads it.
struct Candidate {
    id: i64,
    organization: String,
    name: String,
    count: i64,
    first_on: Option<String>,
    merged_into_id: Option<i64>,
}

/// What two parts of one merged row share: the name, blind to capitals as
/// adding a service by name is (D-GM-205), and the domain label before the
/// ending (D-GM-190).
fn merge_key(name: &str, organization: &str) -> (String, String) {
    let label = organization.split('.').next().unwrap_or(organization);
    (name.trim().to_lowercase(), label.to_owned())
}

/// Which part leads: a row our catalog knows, so a stranger's lookalike
/// never gives the merged row its key or its link (SEC-112); then more mail,
/// sent mail counted; then the one whose first mail came first (D-GM-206);
/// then the key, so the lead never flips between reads of one scan.
fn lead_order(row: &Candidate) -> (bool, std::cmp::Reverse<i64>, bool, &str, &str) {
    let known = crate::services::catalog::shipped()
        .first_domain(&row.organization)
        .is_some();
    (
        !known,
        std::cmp::Reverse(row.count),
        row.first_on.is_none(),
        row.first_on.as_deref().unwrap_or(""),
        row.organization.as_str(),
    )
}

/// Point each part at its merged row's lead, and clear a pointer the rule no
/// longer gives, after a finished scan (GM-43.1). One read, grouped here,
/// then a write only for each row whose pointer changes (PERF-084).
pub(crate) fn merge_parts(conn: &Connection) -> Result<()> {
    // FROM_ARCHIVE and VISIBLE are the store's constants (FREE-SQL).
    let rows: Vec<Candidate> = conn
        .prepare(&format!(
            "SELECT service.id, service.organization, service_scan.name,
                    service_scan.message_count, service_scan.first_on, service.merged_into_id
             FROM service JOIN service_scan ON service_scan.service_id = service.id
             WHERE {} AND {} AND service.is_kept_apart = 0",
            super::FROM_ARCHIVE,
            super::VISIBLE
        ))?
        .query_map([], |row| {
            Ok(Candidate {
                id: row.get(0)?,
                organization: row.get(1)?,
                name: row.get(2)?,
                count: row.get(3)?,
                first_on: row.get(4)?,
                merged_into_id: row.get(5)?,
            })
        })?
        .collect::<Result<_>>()?;
    let mut groups: BTreeMap<(String, String), Vec<&Candidate>> = BTreeMap::new();
    for row in &rows {
        groups
            .entry(merge_key(&row.name, &row.organization))
            .or_default()
            .push(row);
    }
    let mut want: BTreeMap<i64, Option<i64>> = BTreeMap::new();
    for parts in groups.values() {
        let lead = parts
            .iter()
            .min_by(|a, b| lead_order(a).cmp(&lead_order(b)))
            .map_or(0, |lead| lead.id);
        for part in parts {
            want.insert(part.id, (part.id != lead).then_some(lead));
        }
    }
    let mut set = conn.prepare_cached("UPDATE service SET merged_into_id = ?2 WHERE id = ?1")?;
    for row in &rows {
        let wanted = want.get(&row.id).copied().flatten();
        if row.merged_into_id != wanted {
            set.execute(params![row.id, wanted])?;
        }
    }
    // A pointer on a row the merge no longer takes, such as one now hidden.
    conn.prepare_cached(&format!(
        "UPDATE service SET merged_into_id = NULL
         WHERE merged_into_id IS NOT NULL AND id NOT IN (
             SELECT service.id FROM service
             JOIN service_scan ON service_scan.service_id = service.id
             WHERE {} AND {} AND service.is_kept_apart = 0)",
        super::FROM_ARCHIVE,
        super::VISIBLE
    ))?
    .execute([])?;
    Ok(())
}

/// Split the merged row this row leads or is a part of: every part gets its
/// pointer cleared and is kept apart, so no rescan or update merges it again
/// (GM-43.4). How many rows changed: none for a row of its own.
pub(crate) fn split(conn: &Connection, organization: &str) -> Result<usize> {
    conn.execute(
        "WITH one AS (
             SELECT coalesce(merged_into_id, id) AS lead FROM service WHERE organization = ?1
         )
         UPDATE service SET merged_into_id = NULL, is_kept_apart = 1
         WHERE (id = (SELECT lead FROM one) AND EXISTS
                   (SELECT 1 FROM service AS part WHERE part.merged_into_id = (SELECT lead FROM one)))
            OR merged_into_id = (SELECT lead FROM one)",
        [organization],
    )
}

/// The shown parts that point at another row, by the lead's organization.
fn parts_by_lead(conn: &Connection) -> Result<Vec<(String, String, Org)>> {
    let leads: BTreeMap<String, String> = conn
        .prepare_cached(
            "SELECT part.organization, lead.organization FROM service AS part
             JOIN service AS lead ON lead.id = part.merged_into_id",
        )?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<Result<_>>()?;
    if leads.is_empty() {
        return Ok(Vec::new());
    }
    // SCAN_SELECT, FROM_ARCHIVE, and VISIBLE are the store's constants (FREE-SQL).
    let parts = super::collect_orgs(
        conn,
        &format!(
            "{} WHERE {} AND {} AND service.merged_into_id IS NOT NULL",
            super::SCAN_SELECT,
            super::FROM_ARCHIVE,
            super::VISIBLE
        ),
        [],
    )?;
    Ok(parts
        .into_iter()
        .filter_map(|(organization, org)| {
            let lead = leads.get(&organization)?.clone();
            Some((lead, organization, org))
        })
        .collect())
}

/// Fold each part into its lead among `shown`, and say each merged row's
/// parts, lead first (GM-43.1). A part whose lead is not shown, such as
/// while a rescan runs, stays a row of its own.
pub(crate) fn fold_parts(
    conn: &Connection,
    shown: &mut BTreeMap<String, Org>,
) -> Result<BTreeMap<String, Vec<String>>> {
    let mut merged: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (lead, organization, org) in parts_by_lead(conn)? {
        match shown.get_mut(&lead) {
            Some(into) => {
                into.take_part(&lead, org);
                merged
                    .entry(lead.clone())
                    .or_insert_with(|| vec![lead])
                    .push(organization);
            }
            None => {
                shown.insert(organization, org);
            }
        }
    }
    Ok(merged)
}

/// Whether this row is a part of a shown row, so it is not on the checklist
/// by itself; as [`fold_parts`] reads it.
pub(crate) fn is_part(conn: &Connection, organization: &str) -> Result<bool> {
    // FROM_ARCHIVE and VISIBLE are the store's constants (FREE-SQL); here
    // `service` is the lead.
    conn.prepare_cached(&format!(
        "SELECT EXISTS (SELECT 1 FROM service AS part
             JOIN service ON service.id = part.merged_into_id
             JOIN service_scan ON service_scan.service_id = service.id
             WHERE part.organization = ?1 AND {} AND {})",
        super::FROM_ARCHIVE,
        super::VISIBLE
    ))?
    .query_row([organization], |row| row.get(0))
}

/// One shown row's facts with its parts folded in, or None for a part
/// (PERF-005: one merged row, not the whole checklist).
pub(crate) fn listed_one(conn: &Connection, organization: &str) -> Result<Option<Org>> {
    if is_part(conn, organization)? {
        return Ok(None);
    }
    let Some(mut org) = super::scanned_one(conn, organization)? else {
        return Ok(None);
    };
    // SCAN_SELECT, FROM_ARCHIVE, and VISIBLE are the store's constants (FREE-SQL).
    let parts = super::collect_orgs(
        conn,
        &format!(
            "{} WHERE {} AND {} AND service.merged_into_id =
                 (SELECT id FROM service WHERE organization = ?1)",
            super::SCAN_SELECT,
            super::FROM_ARCHIVE,
            super::VISIBLE
        ),
        [organization],
    )?;
    for (_, part) in parts {
        org.take_part(organization, part);
    }
    Ok(Some(org))
}

/// The rows a split keeps apart, by organization.
#[cfg(test)]
pub(crate) fn kept_apart(conn: &Connection) -> Result<Vec<String>> {
    conn.prepare("SELECT organization FROM service WHERE is_kept_apart = 1 ORDER BY organization")?
        .query_map([], |row| row.get(0))?
        .collect()
}

#[cfg(test)]
mod tests;
