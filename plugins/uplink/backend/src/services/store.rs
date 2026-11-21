//! The Checklist part's SQL (FREE-STORE, D-APP-087): `service`, its scan
//! facts and their domains, addresses, and kinds, the user's order, and own
//! tasks and guides, as docs/plugins/uplink/data-model/checklist.md says. The
//! page names a service by its organization; `service.id` stays in here.

use std::collections::{BTreeMap, BTreeSet};

use freeorbit_plugin_api::rusqlite::{params, Connection, OptionalExtension, Result, Row};

use crate::services::scan::{Org, Unsubscribe};

/// Where the archive's scan facts come from, beside the watch's.
const ARCHIVE: &str = "archive";
const WATCH: &str = "watch";

/// One service's scan facts, its lists one a line, read by [`read_org`].
const SCAN_SELECT: &str =
    "SELECT service.organization, service_scan.name, service_scan.name_rank, \
     service_scan.message_count, service_scan.first_on, service_scan.last_on, \
     (SELECT group_concat(kind, char(10)) FROM service_kind \
      WHERE service_kind.service_id = service.id), \
     (SELECT group_concat(domain, char(10)) FROM service_domain \
      WHERE service_domain.service_id = service.id), \
     (SELECT group_concat(address, char(10)) FROM service_address \
      WHERE service_address.service_id = service.id), \
     service_scan.unsubscribe_url, service_scan.unsubscribe_on, service_scan.unsubscribe_at, \
     service_scan.is_unsubscribe_off_site \
     FROM service JOIN service_scan ON service_scan.service_id = service.id";

/// The archive's scan facts only.
const FROM_ARCHIVE: &str = "service_scan.source = 'archive'";

/// A row the scan shows: two messages or more, or a kind of mail (GM-13).
/// `scan::is_visible` is the same rule; a test holds the two together.
const VISIBLE: &str = "(service_scan.message_count >= 2 OR EXISTS \
     (SELECT 1 FROM service_kind WHERE service_kind.service_id = service.id))";

fn lines(text: Option<String>) -> BTreeSet<String> {
    text.map(|text| text.lines().map(str::to_owned).collect())
        .unwrap_or_default()
}

/// One row of [`SCAN_SELECT`].
fn read_org(row: &Row<'_>) -> Result<(String, Org)> {
    let link: Option<String> = row.get(9)?;
    let date: Option<String> = row.get(10)?;
    let at: Option<String> = row.get(11)?;
    let unsubscribe = match (link, date) {
        (Some(link), Some(date)) => Some(Unsubscribe {
            link,
            date,
            at: at.as_deref().and_then(crate::mail::day::instant_second),
            off_site: row.get(12)?,
        }),
        _ => None,
    };
    Ok((
        row.get(0)?,
        Org {
            name: row.get(1)?,
            name_rank: row.get(2)?,
            count: row.get::<_, i64>(3)? as u64,
            earliest: row.get(4)?,
            latest: row.get(5)?,
            kinds: lines(row.get(6)?),
            domains: lines(row.get(7)?),
            addresses: lines(row.get(8)?),
            unsubscribe,
        },
    ))
}

fn collect_orgs(
    conn: &Connection,
    sql: &str,
    params: impl freeorbit_plugin_api::rusqlite::Params,
) -> Result<BTreeMap<String, Org>> {
    conn.prepare_cached(sql)?
        .query_map(params, read_org)?
        .collect()
}

/// Every organization the archive's scan found, shown or not.
pub(crate) fn scanned(conn: &Connection) -> Result<BTreeMap<String, Org>> {
    // SCAN_SELECT and FROM_ARCHIVE are constants above (FREE-SQL).
    collect_orgs(conn, &format!("{SCAN_SELECT} WHERE {FROM_ARCHIVE}"), [])
}

/// The organizations the archive's scan shows (PERF-005).
pub(crate) fn scanned_visible(conn: &Connection) -> Result<BTreeMap<String, Org>> {
    // SCAN_SELECT, FROM_ARCHIVE, and VISIBLE are constants above (FREE-SQL).
    collect_orgs(
        conn,
        &format!("{SCAN_SELECT} WHERE {FROM_ARCHIVE} AND {VISIBLE}"),
        [],
    )
}

/// One organization the archive's scan found, by its key (PERF-005).
pub(crate) fn scanned_one(conn: &Connection, organization: &str) -> Result<Option<Org>> {
    // SCAN_SELECT and FROM_ARCHIVE are constants above (FREE-SQL).
    Ok(collect_orgs(
        conn,
        &format!("{SCAN_SELECT} WHERE {FROM_ARCHIVE} AND service.organization = ?1"),
        [organization],
    )?
    .remove(organization))
}

/// The organizations the archive's scan found, shown or not.
pub(crate) fn scanned_keys(conn: &Connection) -> Result<BTreeSet<String>> {
    conn.prepare(
        "SELECT service.organization FROM service
         JOIN service_scan ON service_scan.service_id = service.id
         WHERE service_scan.source = 'archive'",
    )?
    .query_map([], |row| row.get(0))?
    .collect()
}

/// The newest day in the archive's scan, `YYYY-MM-DD`.
pub(crate) fn newest_scanned(conn: &Connection) -> Result<Option<String>> {
    conn.query_row(
        "SELECT max(last_on) FROM service_scan WHERE source = 'archive'",
        [],
        |row| row.get(0),
    )
}

/// The unsubscribe link the scan kept for one organization (GM-16).
pub(crate) fn unsubscribe_for(
    conn: &Connection,
    organization: &str,
) -> Result<Option<Unsubscribe>> {
    Ok(scanned_one(conn, organization)?.and_then(|org| org.unsubscribe))
}

/// How far the scan got: messages scanned, and whether it reached the end.
pub(crate) fn scan_progress(conn: &Connection) -> Result<Option<(u64, bool)>> {
    conn.query_row(
        "SELECT message_count, is_finished FROM scan_progress WHERE id = 1",
        [],
        |row| Ok((row.get::<_, i64>(0)? as u64, row.get(1)?)),
    )
    .optional()
}

/// Accounts' scan has started on the mail (D-GM-165).
pub(crate) fn scan_started(conn: &Connection) -> Result<bool> {
    conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM scan_progress)
             OR EXISTS (SELECT 1 FROM service_scan WHERE source = 'archive')",
        [],
        |row| row.get(0),
    )
}

/// Each service's id, by organization, to write scan facts against.
fn service_ids(conn: &Connection) -> Result<BTreeMap<String, i64>> {
    conn.prepare("SELECT organization, id FROM service")?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect()
}

/// The service's id, making its row when it has none.
fn ensure_service(
    conn: &Connection,
    ids: &mut BTreeMap<String, i64>,
    organization: &str,
) -> Result<i64> {
    if let Some(id) = ids.get(organization) {
        return Ok(*id);
    }
    conn.prepare_cached("INSERT INTO service (organization) VALUES (?1)")?
        .execute([organization])?;
    let id = conn.last_insert_rowid();
    ids.insert(organization.to_owned(), id);
    Ok(id)
}

/// Write one service's scan facts and lists, from `source`, replacing any
/// it had. Each statement is cached: a save writes every organization (PERF-031).
fn write_scan(conn: &Connection, service_id: i64, source: &str, org: &Org) -> Result<()> {
    conn.prepare_cached("DELETE FROM service_scan WHERE service_id = ?1")?
        .execute([service_id])?;
    let unsubscribe = org.unsubscribe.as_ref();
    conn.prepare_cached(
        "INSERT INTO service_scan
            (service_id, source, name, name_rank, message_count, first_on, last_on,
             unsubscribe_url, unsubscribe_on, unsubscribe_at, is_unsubscribe_off_site)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
    )?
    .execute(params![
        service_id,
        source,
        org.name,
        org.name_rank,
        org.count as i64,
        org.earliest,
        org.latest,
        unsubscribe.map(|u| u.link.as_str()),
        unsubscribe.map(|u| u.date.as_str()),
        unsubscribe
            .and_then(|u| u.at)
            .and_then(crate::mail::day::instant_text),
        unsubscribe.is_some_and(|u| u.off_site),
    ])?;
    let mut kind =
        conn.prepare_cached("INSERT INTO service_kind (service_id, kind) VALUES (?1, ?2)")?;
    for each in &org.kinds {
        kind.execute(params![service_id, each])?;
    }
    let mut domain =
        conn.prepare_cached("INSERT INTO service_domain (service_id, domain) VALUES (?1, ?2)")?;
    for each in &org.domains {
        domain.execute(params![service_id, each])?;
    }
    let mut address =
        conn.prepare_cached("INSERT INTO service_address (service_id, address) VALUES (?1, ?2)")?;
    for each in &org.addresses {
        address.execute(params![service_id, each])?;
    }
    Ok(())
}

/// Save the scan so far: the archive's facts replaced whole, and its
/// progress. A finished scan prunes the services left with nothing.
pub(crate) fn save_scan(
    conn: &Connection,
    messages: u64,
    finished: bool,
    orgs: &BTreeMap<String, Org>,
) -> Result<()> {
    conn.execute("DELETE FROM service_scan WHERE source = 'archive'", [])?;
    conn.execute(
        "INSERT INTO scan_progress (id, message_count, is_finished) VALUES (1, ?1, ?2)
         ON CONFLICT (id) DO UPDATE SET
            message_count = excluded.message_count, is_finished = excluded.is_finished",
        params![messages as i64, finished],
    )?;
    let mut ids = service_ids(conn)?;
    for (organization, org) in orgs {
        let id = ensure_service(conn, &mut ids, organization)?;
        write_scan(conn, id, ARCHIVE, org)?;
    }
    if finished {
        prune(conn)?;
    }
    Ok(())
}

/// Drop the archive's scan and its progress, then the services left with
/// nothing (D-GM-172).
pub(crate) fn clear_archive_scan(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "DELETE FROM service_scan WHERE source = 'archive';
         DELETE FROM scan_progress;",
    )?;
    prune(conn)
}

/// Delete each service with nothing left on it: no scan facts, not added or
/// proposed, to do, no category or place, and no row of any table that
/// cascades from it (D-GM-172).
fn prune(conn: &Connection) -> Result<()> {
    conn.execute(
        "DELETE FROM service
         WHERE added_name IS NULL AND proposal_state IS NULL AND status = 'todo'
           AND category IS NULL AND position IS NULL
           AND NOT EXISTS (SELECT 1 FROM service_scan WHERE service_id = service.id)
           AND NOT EXISTS (SELECT 1 FROM own_task WHERE service_id = service.id)
           AND NOT EXISTS (SELECT 1 FROM own_guide WHERE service_id = service.id)
           AND NOT EXISTS (SELECT 1 FROM guide_run_service WHERE service_id = service.id)
           AND NOT EXISTS (SELECT 1 FROM found_guide WHERE service_id = service.id)
           AND NOT EXISTS (SELECT 1 FROM checked_guide WHERE service_id = service.id)
           AND NOT EXISTS (SELECT 1 FROM guide_flag WHERE service_id = service.id)
           AND NOT EXISTS (SELECT 1 FROM guide_tick WHERE service_id = service.id)
           AND NOT EXISTS (SELECT 1 FROM guide_check_tick WHERE service_id = service.id)
           AND NOT EXISTS (SELECT 1 FROM guide_delete_ask WHERE service_id = service.id)",
        [],
    )?;
    Ok(())
}

/// Each status the user set, by organization. A service with none is to do.
pub(crate) fn statuses(conn: &Connection) -> Result<BTreeMap<String, String>> {
    conn.prepare("SELECT organization, status FROM service WHERE status <> 'todo'")?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect()
}

/// Record a status (GM-17). How many rows changed.
pub(crate) fn set_status(conn: &Connection, organization: &str, status: &str) -> Result<usize> {
    conn.execute(
        "UPDATE service SET status = ?2 WHERE organization = ?1",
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

/// Move a service to a category, at the suggested place in it (GM-14).
pub(crate) fn set_category(conn: &Connection, organization: &str, category: &str) -> Result<()> {
    conn.execute(
        "UPDATE service SET category = ?2, position = NULL WHERE organization = ?1",
        params![organization, category],
    )?;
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

/// The watch's facts for each proposal among these organizations, in any state.
pub(crate) fn proposals_found<'a>(
    conn: &Connection,
    organizations: impl Iterator<Item = &'a String>,
) -> Result<BTreeMap<String, Org>> {
    // SCAN_SELECT is a constant above (FREE-SQL).
    let mut stmt = conn.prepare_cached(&format!(
        "{SCAN_SELECT} WHERE service.organization = ?1
         AND service.proposal_state IS NOT NULL AND service_scan.source = 'watch'"
    ))?;
    let mut found = BTreeMap::new();
    for organization in organizations {
        let row = stmt.query_row([organization], read_org).optional()?;
        if let Some((key, org)) = row {
            found.insert(key, org);
        }
    }
    Ok(found)
}

/// Save one proposal's facts from the watch. A new one is pending; a known
/// one keeps its state and the name it was first seen by (GM-21).
pub(crate) fn save_proposal(conn: &Connection, organization: &str, org: &Org) -> Result<()> {
    conn.prepare_cached(
        "INSERT INTO service (organization, proposal_state) VALUES (?1, 'pending')
         ON CONFLICT (organization) DO UPDATE SET proposal_state = 'pending'
         WHERE proposal_state IS NULL",
    )?
    .execute([organization])?;
    let id: i64 = conn
        .prepare_cached("SELECT id FROM service WHERE organization = ?1")?
        .query_row([organization], |row| row.get(0))?;
    let named: Option<String> = conn
        .prepare_cached("SELECT name FROM service_scan WHERE service_id = ?1 AND source = 'watch'")?
        .query_row([id], |row| row.get(0))
        .optional()?;
    match named {
        Some(name) => write_scan(
            conn,
            id,
            WATCH,
            &Org {
                name,
                ..org.clone()
            },
        ),
        None => write_scan(conn, id, WATCH, org),
    }
}

/// The accepted proposals, by organization, with their facts (GM-21).
pub(crate) fn accepted_proposals(conn: &Connection) -> Result<BTreeMap<String, Org>> {
    // SCAN_SELECT is a constant above (FREE-SQL).
    collect_orgs(
        conn,
        &format!("{SCAN_SELECT} WHERE service.proposal_state = 'accepted'"),
        [],
    )
}

/// The proposals in one state, by first day then name.
pub(crate) fn proposals_in(conn: &Connection, state: &str) -> Result<Vec<(String, Org)>> {
    // SCAN_SELECT is a constant above (FREE-SQL).
    conn.prepare(&format!(
        "{SCAN_SELECT} WHERE service.proposal_state = ?1
         ORDER BY service_scan.first_on, service_scan.name"
    ))?
    .query_map([state], read_org)?
    .collect()
}

/// Accept or dismiss one proposal not accepted yet. How many changed.
pub(crate) fn decide_proposal(
    conn: &Connection,
    organization: &str,
    accept: bool,
) -> Result<usize> {
    conn.execute(
        "UPDATE service SET proposal_state = ?2
         WHERE organization = ?1 AND proposal_state IN ('pending', 'dismissed')",
        params![organization, if accept { "accepted" } else { "dismissed" }],
    )
}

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

/// Save the user's guide on one tab.
pub(crate) fn save_own_guide(
    conn: &Connection,
    organization: &str,
    tab: &str,
    guide: &str,
    ours_fingerprint: &str,
) -> Result<()> {
    let (task, own_task_id) = task_of(tab);
    conn.execute(
        "INSERT INTO own_guide (service_id, task, own_task_id, guide, ours_fingerprint)
         SELECT id, ?2, ?3, ?4, ?5 FROM service WHERE organization = ?1
         ON CONFLICT (service_id, task) DO UPDATE SET
            guide = excluded.guide, ours_fingerprint = excluded.ours_fingerprint
         ON CONFLICT (own_task_id) DO UPDATE SET
            guide = excluded.guide, ours_fingerprint = excluded.ours_fingerprint",
        params![organization, task, own_task_id, guide, ours_fingerprint],
    )?;
    Ok(())
}

/// Remove the user's guide on one tab: Clear, or "Use our guide".
pub(crate) fn clear_own_guide(conn: &Connection, organization: &str, tab: &str) -> Result<()> {
    let (task, own_task_id) = task_of(tab);
    conn.execute(
        "DELETE FROM own_guide
         WHERE service_id = (SELECT id FROM service WHERE organization = ?1)
           AND (task = ?2 OR own_task_id = ?3)",
        params![organization, task, own_task_id],
    )?;
    Ok(())
}

/// Test seeding: a scanned organization's row and facts, as a scan saves them.
#[cfg(test)]
pub(crate) fn seed_scanned(conn: &Connection, organization: &str, org: &Org) -> Result<()> {
    let mut ids = service_ids(conn)?;
    let id = ensure_service(conn, &mut ids, organization)?;
    write_scan(conn, id, ARCHIVE, org)
}

/// Test seeding: a scanned organization with this many messages, these
/// kinds, and its own domain, named as its key.
#[cfg(test)]
pub(crate) fn seed_found(
    conn: &Connection,
    organization: &str,
    count: u64,
    kinds: &[&str],
) -> Result<()> {
    let org = Org {
        count,
        kinds: kinds.iter().map(|kind| (*kind).to_owned()).collect(),
        ..Org::named(organization.to_owned())
    };
    seed_scanned(conn, organization, &org)
}

/// Test seeding: an organization's facts from comma lists, as the old
/// `found_service` rows held them.
#[cfg(test)]
pub(crate) fn test_org(name: &str, count: u64, kinds: &str, domains: &str, addresses: &str) -> Org {
    let list = |text: &str| -> BTreeSet<String> {
        text.split(',')
            .filter(|item| !item.is_empty())
            .map(str::to_owned)
            .collect()
    };
    Org {
        count,
        kinds: list(kinds),
        domains: list(domains),
        addresses: list(addresses),
        ..Org::named(name.to_owned())
    }
}

#[cfg(test)]
mod timing {
    /// PERF-031 after D-GM-171: how long one scan save takes at 5,000
    /// organizations, each with two domains, two addresses, and a kind, now
    /// that a save writes child rows. The scan saves every 5 seconds: 192 ms
    /// a save in a debug build, with SQLite unoptimized, on 2026-11-21, so
    /// progress still shows every second (hot-paths.md). Run by hand:
    /// `cargo test -p freeorbit-uplink time_a_scan_save -- --ignored --nocapture`.
    #[test]
    #[ignore = "timing"]
    fn time_a_scan_save() {
        let (_dir, core) = crate::installed();
        let ctx = core.context(crate::ID).unwrap();
        let orgs: std::collections::BTreeMap<String, super::Org> = (0..5_000)
            .map(|n| {
                let key = format!("org{n:04}.test");
                let org = super::test_org(
                    &key,
                    3,
                    "invoice",
                    &format!("{key},mail.{key}"),
                    &format!("a@{key},b@{key}"),
                );
                (key, org)
            })
            .collect();
        let start = std::time::Instant::now();
        for _ in 0..3 {
            ctx.with_tx(|conn| Ok(super::save_scan(conn, 1, false, &orgs)?))
                .unwrap();
        }
        println!(
            "scan save, 5,000 organizations: {:?} each",
            start.elapsed() / 3
        );
    }
}
