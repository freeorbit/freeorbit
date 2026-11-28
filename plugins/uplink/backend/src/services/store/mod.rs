//! The Checklist part's SQL (FREE-STORE, D-APP-087): `service`, its scan
//! facts and their domains, addresses, and kinds, the user's order, and own
//! tasks and guides, as docs/plugins/uplink/data-model/checklist.md says. The
//! page names a service by its organization; `service.id` stays in here.
//! This file holds the scan facts and the watch's proposals, which share
//! SCAN_SELECT; `order` and `own` hold the rest (MOD-273).

use std::collections::{BTreeMap, BTreeSet};

use freeorbit_plugin_api::rusqlite::{params, Connection, OptionalExtension, Result, Row};

use crate::services::scan::{Org, Unsubscribe};

mod order;
mod own;
mod parts;
mod suggestion;

pub(crate) use order::{
    add_service, added, added_order, categories, category_ranks, positions, remove_added,
    reset_order, set_category, set_category_ranks, set_positions, set_status, statuses,
};
pub(crate) use own::{
    add_task, clear_own_guide, own_guides, own_guides_of, own_tasks, remove_task, rename_task,
    save_own_guide, task_of, with_own_guide,
};
#[cfg(feature = "dev-catalog")]
pub(crate) use own::{panel_guides, PanelGuide};
#[cfg(test)]
pub(crate) use parts::kept_apart;
pub(crate) use parts::{fold_parts, listed_one, merge_parts, split};
pub(crate) use suggestion::{
    clear_run_services, confirm, keep_run_services, run_services, save_suggestions, suggestions,
    Shown,
};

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

/// The organizations the archive's scan shows (PERF-005), the parts of
/// one merged row folded into its lead, with each merged row's parts (GM-43).
pub(crate) fn scanned_visible(conn: &Connection) -> Result<(BTreeMap<String, Org>, Merged)> {
    // SCAN_SELECT, FROM_ARCHIVE, and VISIBLE are constants above (FREE-SQL).
    let mut shown = collect_orgs(
        conn,
        &format!(
            "{SCAN_SELECT} WHERE {FROM_ARCHIVE} AND {VISIBLE} AND service.merged_into_id IS NULL"
        ),
        [],
    )?;
    let merged = fold_parts(conn, &mut shown)?;
    Ok((shown, merged))
}

/// Each merged row's parts, lead first, by the lead's organization (GM-43).
pub(crate) type Merged = BTreeMap<String, Vec<String>>;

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
    Ok(listed_one(conn, organization)?.and_then(|org| org.unsubscribe))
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

/// The service's id, making its row when it has none. One lookup by the
/// unique organization, so a save reads no other service (PERF-086).
fn service_id(conn: &Connection, organization: &str) -> Result<i64> {
    conn.prepare_cached(
        "INSERT INTO service (organization) VALUES (?1) ON CONFLICT (organization) DO NOTHING",
    )?
    .execute([organization])?;
    conn.prepare_cached("SELECT id FROM service WHERE organization = ?1")?
        .query_row([organization], |row| row.get(0))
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

/// Save the scan so far: the archive's facts for each organization in
/// `changed`, each replaced whole, and its progress. The rest are as the
/// last save left them, since a scan's map only grows from what is stored
/// (PERF-086). A finished scan prunes the services left with nothing.
pub(crate) fn save_scan(
    conn: &Connection,
    messages: u64,
    finished: bool,
    orgs: &BTreeMap<String, Org>,
    changed: &BTreeSet<String>,
) -> Result<()> {
    conn.execute(
        "INSERT INTO scan_progress (id, message_count, is_finished) VALUES (1, ?1, ?2)
         ON CONFLICT (id) DO UPDATE SET
            message_count = excluded.message_count, is_finished = excluded.is_finished",
        params![messages as i64, finished],
    )?;
    for organization in changed {
        let Some(org) = orgs.get(organization) else {
            continue;
        };
        let id = service_id(conn, organization)?;
        write_scan(conn, id, ARCHIVE, org)?;
    }
    if finished {
        prune(conn)?;
        merge_parts(conn)?;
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
/// proposed, to do, no category or place, not split (GM-43.4), and no row of any table that
/// cascades from it (D-GM-172).
fn prune(conn: &Connection) -> Result<()> {
    conn.execute(
        "DELETE FROM service
         WHERE added_name IS NULL AND proposal_state IS NULL AND status = 'todo'
           AND category IS NULL AND position IS NULL AND is_kept_apart = 0
           AND NOT EXISTS (SELECT 1 FROM service_scan WHERE service_id = service.id)
           AND NOT EXISTS (SELECT 1 FROM own_task WHERE service_id = service.id)
           AND NOT EXISTS (SELECT 1 FROM own_guide WHERE service_id = service.id)
           AND NOT EXISTS (SELECT 1 FROM guide_run_service WHERE service_id = service.id)
           AND NOT EXISTS (SELECT 1 FROM found_guide WHERE service_id = service.id)
           AND NOT EXISTS (SELECT 1 FROM checked_guide WHERE service_id = service.id)
           AND NOT EXISTS (SELECT 1 FROM guide_flag WHERE service_id = service.id)
           AND NOT EXISTS (SELECT 1 FROM guide_tick WHERE service_id = service.id)
           AND NOT EXISTS (SELECT 1 FROM guide_check_tick WHERE service_id = service.id)
           AND NOT EXISTS (SELECT 1 FROM guide_delete_ask WHERE service_id = service.id)
           AND NOT EXISTS (SELECT 1 FROM category_suggestion WHERE service_id = service.id)",
        [],
    )?;
    Ok(())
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

/// Test seeding: a scanned organization's row and facts, as a scan saves them.
#[cfg(test)]
pub(crate) fn seed_scanned(conn: &Connection, organization: &str, org: &Org) -> Result<()> {
    let id = service_id(conn, organization)?;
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
    use std::collections::{BTreeMap, BTreeSet};

    fn every(orgs: &BTreeMap<String, super::Org>) -> BTreeSet<String> {
        orgs.keys().cloned().collect()
    }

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
            ctx.with_tx(|conn| Ok(super::save_scan(conn, 1, false, &orgs, &every(&orgs))?))
                .unwrap();
        }
        println!(
            "scan save, 5,000 organizations: {:?} each",
            start.elapsed() / 3
        );
    }

    /// CH-41: a finished save, which also prunes and merges one organization's
    /// parts (GM-43), at 100,000 stored organizations (`MAX_DISTINCT`), every
    /// tenth sharing a name and label with the one before. Run by hand:
    /// `cargo test -p freeorbit-uplink time_a_finished_scan_save -- --ignored --nocapture`.
    #[test]
    #[ignore = "timing"]
    fn time_a_finished_scan_save() {
        let (_dir, core) = crate::installed();
        let ctx = core.context(crate::ID).unwrap();
        let orgs: std::collections::BTreeMap<String, super::Org> = (0
            ..crate::mail::limits::MAX_DISTINCT)
            .map(|n| {
                let label = format!("org{:06}", n - n % 10 * usize::from(n % 10 == 1));
                let key = format!("{label}.{}", if n % 10 == 1 { "invalid" } else { "test" });
                let name = label.clone();
                (key.clone(), super::test_org(&name, 3, "invoice", &key, ""))
            })
            .collect();
        let start = std::time::Instant::now();
        ctx.with_tx(|conn| Ok(super::save_scan(conn, 1, false, &orgs, &every(&orgs))?))
            .unwrap();
        let save = start.elapsed();
        let start = std::time::Instant::now();
        ctx.with_tx(|conn| Ok(super::prune(conn)?)).unwrap();
        let prune = start.elapsed();
        let start = std::time::Instant::now();
        ctx.with_tx(|conn| Ok(super::merge_parts(conn)?)).unwrap();
        let first = start.elapsed();
        let start = std::time::Instant::now();
        ctx.with_tx(|conn| Ok(super::merge_parts(conn)?)).unwrap();
        let join = start.elapsed();
        println!("save {save:?}; prune {prune:?}");
        let start = std::time::Instant::now();
        let shown = crate::scan_status(&ctx, None).unwrap();
        println!(
            "{} organizations: the first join {first:?}; a join with nothing to change {join:?}; the checklist read, {} rows: {:?}",
            orgs.len(),
            shown.services.len(),
            start.elapsed()
        );
    }

    /// PERF-086: a scan save at 100,000 stored organizations (`MAX_DISTINCT`)
    /// writes only those changed since the last save, so its time follows
    /// the mail read in 5 s, not the map. A pause makes one such save. 13 ms
    /// for 1,000 changed, 133 ms for 10,000, and 1.4 s for all 100,000, on
    /// 2026-11-28 (hot-paths.md). Run with release optimizations; this
    /// crate's tests turn on dev-catalog, which a release build refuses
    /// without debug assertions:
    /// `CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo test -p freeorbit-uplink --release --lib time_a_save_at_the_cap -- --ignored --nocapture`.
    #[test]
    #[ignore = "timing"]
    fn time_a_save_at_the_cap() {
        let (_dir, core) = crate::installed();
        let ctx = core.context(crate::ID).unwrap();
        let mut orgs: BTreeMap<String, super::Org> = (0..crate::mail::limits::MAX_DISTINCT)
            .map(|n| {
                let key = format!("org{n:06}.test");
                let org = super::test_org(&key, 3, "invoice", &key, &format!("a@{key}"));
                (key, org)
            })
            .collect();
        let start = std::time::Instant::now();
        ctx.with_tx(|conn| Ok(super::save_scan(conn, 1, false, &orgs, &every(&orgs))?))
            .unwrap();
        println!(
            "the first save, all {} new: {:?}",
            orgs.len(),
            start.elapsed()
        );
        for changed in [1_000, 10_000, crate::mail::limits::MAX_DISTINCT] {
            let keys: BTreeSet<String> = orgs.keys().take(changed).cloned().collect();
            for key in &keys {
                if let Some(org) = orgs.get_mut(key) {
                    org.count += 1;
                }
            }
            let start = std::time::Instant::now();
            ctx.with_tx(|conn| Ok(super::save_scan(conn, 2, false, &orgs, &keys)?))
                .unwrap();
            println!(
                "a save with {changed} of {} changed: {:?}",
                orgs.len(),
                start.elapsed()
            );
        }
        let stored = ctx.with_db(|conn| Ok(super::scanned(conn)?)).unwrap();
        let counts = |map: &BTreeMap<String, super::Org>| -> Vec<(String, u64)> {
            map.iter()
                .map(|(key, org)| (key.clone(), org.count))
                .collect()
        };
        assert_eq!(counts(&stored), counts(&orgs));
    }
}
