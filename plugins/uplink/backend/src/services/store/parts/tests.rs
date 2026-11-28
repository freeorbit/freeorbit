//! GM-43: one organization's rows as one merged row, and a split that keeps
//! what was set.

use freeorbit_plugin_api::rusqlite::Connection;

use super::super::{
    add_task, kept_apart, merge_parts, own_guides, own_tasks, save_own_guide, save_scan,
    scanned_visible, seed_scanned, set_category, set_status, statuses, test_org,
};
use crate::services::scan::Org;

fn org(name: &str, count: u64, kinds: &str, first: &str, last: &str) -> Org {
    Org {
        earliest: Some(first.to_owned()),
        latest: Some(last.to_owned()),
        ..test_org(name, count, kinds, "", "")
    }
}

fn store() -> (tempfile::TempDir, freeorbit_core::Core) {
    crate::installed()
}

fn with<T>(core: &freeorbit_core::Core, f: impl FnOnce(&Connection) -> T) -> T {
    let ctx = core.context(crate::ID).unwrap();
    let mut out = None;
    ctx.with_tx(|conn| {
        out = Some(f(conn));
        Ok(())
    })
    .unwrap();
    out.unwrap()
}

/// Orbitfare under two endings, as DS-GM-29's F12, plus two near misses.
fn seed_f12(conn: &Connection) {
    seed_scanned(
        conn,
        "orbitfare.test",
        &org(
            "Orbitfare",
            10,
            "order,shipping",
            "2018-04-05",
            "2026-10-05",
        ),
    )
    .unwrap();
    seed_scanned(
        conn,
        "orbitfare.invalid",
        &org("Orbitfare", 4, "receipt", "2024-02-05", "2025-03-05"),
    )
    .unwrap();
    // Only the name matches, or only the label.
    seed_scanned(
        conn,
        "faretrail.test",
        &org("Orbitfare", 3, "receipt", "2024-01-01", "2024-06-01"),
    )
    .unwrap();
    seed_scanned(
        conn,
        "orbitfare.example",
        &org("Orbitfare Travel", 3, "receipt", "2024-01-01", "2024-06-01"),
    )
    .unwrap();
    merge_parts(conn).unwrap();
}

// GM-43.1, GM-43.2: one row of both parts, its facts merged; near misses stay apart.
#[test]
fn two_endings_of_one_name_are_one_row_and_near_misses_are_not() {
    let (_dir, core) = store();
    let (shown, merged) = with(&core, |conn| {
        seed_f12(conn);
        scanned_visible(conn).unwrap()
    });
    let mut keys: Vec<&str> = shown.keys().map(String::as_str).collect();
    keys.sort();
    assert_eq!(
        keys,
        ["faretrail.test", "orbitfare.example", "orbitfare.test"]
    );
    let f12 = &shown["orbitfare.test"];
    assert_eq!(f12.count, 14);
    assert_eq!(f12.earliest.as_deref(), Some("2018-04-05"));
    assert_eq!(f12.latest.as_deref(), Some("2026-10-05"));
    assert_eq!(
        f12.kinds.iter().map(String::as_str).collect::<Vec<_>>(),
        ["order", "receipt", "shipping"]
    );
    assert_eq!(
        merged["orbitfare.test"],
        ["orbitfare.test", "orbitfare.invalid"]
    );
    assert_eq!(merged.len(), 1);
}

// Which part leads a merged row, each row (case, a, b, the lead's key, its
// parts in order) with what it shows (TEST-069):
// - D-GM-205, D-GM-206: capitals do not matter; on equal mail the part
//   whose first mail came first leads.
// - SEC-112: a stranger's lookalike with more mail never leads a row our
//   catalog knows, so it gives the merged row neither its key nor its link.
// - MOD-336, D-GM-205: capitals of any script match, as adding by name does.
#[test]
fn the_right_part_leads_a_merged_row() {
    type Part<'a> = (&'a str, Org);
    let rows: [(&str, Part, Part, &str, [&str; 2]); 3] = [
        (
            "equal mail, the part seen first leads",
            (
                "northbank.test",
                org("Northbank", 5, "statement", "2016-01-01", "2026-01-01"),
            ),
            (
                "northbank.co.test",
                org("NORTHBANK", 5, "security", "2014-01-01", "2020-01-01"),
            ),
            "northbank.co.test",
            ["northbank.co.test", "northbank.test"],
        ),
        (
            "a known row leads a lookalike with more mail",
            (
                "github.com",
                org("Github", 3, "security", "2020-01-01", "2026-01-01"),
            ),
            (
                "github.example",
                org("Github", 40, "", "2025-01-01", "2026-10-01"),
            ),
            "github.com",
            ["github.com", "github.example"],
        ),
        (
            "capitals of any script match",
            (
                "arzte.test",
                org("Ärzte", 5, "invoice", "2020-01-01", "2026-01-01"),
            ),
            (
                "arzte.example",
                org("ÄRZTE ", 2, "invoice", "2021-01-01", "2025-01-01"),
            ),
            "arzte.test",
            ["arzte.test", "arzte.example"],
        ),
    ];
    for (case, (a_key, a), (b_key, b), lead, parts) in rows {
        let (_dir, core) = store();
        let merged = with(&core, |conn| {
            seed_scanned(conn, a_key, &a).unwrap();
            seed_scanned(conn, b_key, &b).unwrap();
            merge_parts(conn).unwrap();
            scanned_visible(conn).unwrap().1
        });
        assert_eq!(
            merged.get(lead).cloned().unwrap_or_default(),
            parts,
            "{case}"
        );
    }
}

// GM-43.3, GM-43.4: the merged row shows the lead's marks; a split gives each
// part back its own, and they stay apart across a rescan.
#[test]
fn a_split_gives_each_part_its_own_and_sticks() {
    let (_dir, core) = store();
    with(&core, |conn| {
        seed_scanned(
            conn,
            "orbitfare.invalid",
            &org("Orbitfare", 4, "receipt", "2024-02-05", "2025-03-05"),
        )
        .unwrap();
        set_status(conn, "orbitfare.invalid", "done").unwrap();
        set_category(conn, "orbitfare.invalid", "finance").unwrap();
        add_task(conn, "orbitfare.invalid", "Loyalty points").unwrap();
        save_own_guide(
            conn,
            "orbitfare.invalid",
            "change-email",
            "{\"mine\":1}",
            "",
            false,
        )
        .unwrap();
        seed_scanned(
            conn,
            "orbitfare.test",
            &org("Orbitfare", 10, "order", "2018-04-05", "2026-10-05"),
        )
        .unwrap();
        merge_parts(conn).unwrap();
    });
    let ctx = core.context(crate::ID).unwrap();
    let shown = crate::scan_status(&ctx, None).unwrap();
    let f12: Vec<_> = shown
        .services
        .iter()
        .filter(|row| row.name == "Orbitfare")
        .collect();
    assert_eq!(f12.len(), 1);
    assert_eq!(f12[0].organization, "orbitfare.test");
    assert_eq!(f12[0].status, crate::ServiceStatus::Todo);
    // A part is not on the checklist by itself.
    assert!(crate::set_status(&ctx, "orbitfare.invalid", "skipped").is_err());

    crate::split_service(&ctx, "orbitfare.test").unwrap();
    let after = |core: &freeorbit_core::Core| {
        with(core, |conn| {
            (
                statuses(conn).unwrap(),
                own_tasks(conn, None).unwrap(),
                own_guides(conn).unwrap(),
                kept_apart(conn).unwrap(),
            )
        })
    };
    let check = |core: &freeorbit_core::Core| {
        let (marked, tasks, guides, apart) = after(core);
        assert_eq!(
            marked.get("orbitfare.invalid").map(String::as_str),
            Some("done")
        );
        assert!(!marked.contains_key("orbitfare.test"));
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].0, "orbitfare.invalid");
        assert_eq!(guides.len(), 1);
        assert_eq!(guides[0].0, "orbitfare.invalid");
        assert_eq!(apart, ["orbitfare.invalid", "orbitfare.test"]);
        let shown = crate::scan_status(&core.context(crate::ID).unwrap(), None).unwrap();
        assert_eq!(
            shown
                .services
                .iter()
                .filter(|row| row.name == "Orbitfare")
                .count(),
            2
        );
    };
    check(&core);
    // A finished rescan, then a scan cleared and run again, keep the split.
    with(&core, |conn| {
        let orgs = super::super::scanned(conn).unwrap();
        save_scan(conn, 14, true, &orgs, &orgs.keys().cloned().collect()).unwrap();
    });
    check(&core);
    let orgs = with(&core, |conn| super::super::scanned(conn).unwrap());
    crate::clear_scan(&ctx).unwrap();
    with(&core, |conn| {
        save_scan(conn, 14, true, &orgs, &orgs.keys().cloned().collect()).unwrap()
    });
    check(&core);
    // A row of its own has nothing to split.
    assert!(crate::split_service(&ctx, "orbitfare.test").is_err());
}

// GM-43.6, D-GM-194, D-GM-204: what I set on the merged row is each part's
// after a split; what I did not set stays each part's own, and a task I
// added on the merged row stays the lead's, not doubled.
#[test]
fn what_i_set_on_the_merged_row_goes_to_both_parts() {
    let (_dir, core) = store();
    with(&core, |conn| {
        seed_scanned(
            conn,
            "orbitfare.invalid",
            &org("Orbitfare", 4, "receipt", "2024-02-05", "2025-03-05"),
        )
        .unwrap();
        set_category(conn, "orbitfare.invalid", "travel").unwrap();
        add_task(conn, "orbitfare.invalid", "Loyalty points").unwrap();
        seed_scanned(
            conn,
            "orbitfare.test",
            &org("Orbitfare", 10, "order", "2018-04-05", "2026-10-05"),
        )
        .unwrap();
        merge_parts(conn).unwrap();
    });
    let ctx = core.context(crate::ID).unwrap();
    crate::set_status(&ctx, "orbitfare.test", "skipped").unwrap();
    with(&core, |conn| {
        save_own_guide(
            conn,
            "orbitfare.test",
            "change-email",
            "{\"mine\":2}",
            "",
            false,
        )
        .unwrap();
        add_task(conn, "orbitfare.test", "Trip credits").unwrap();
    });
    crate::split_service(&ctx, "orbitfare.test").unwrap();
    let (marked, tasks, guides) = with(&core, |conn| {
        (
            statuses(conn).unwrap(),
            own_tasks(conn, None).unwrap(),
            own_guides(conn).unwrap(),
        )
    });
    assert_eq!(marked["orbitfare.test"], "skipped");
    assert_eq!(marked["orbitfare.invalid"], "skipped");
    let categories = with(&core, |conn| super::super::categories(conn).unwrap());
    assert_eq!(
        categories.get("orbitfare.invalid").map(String::as_str),
        Some("travel")
    );
    assert!(!categories.contains_key("orbitfare.test"));
    let mut guided: Vec<&str> = guides.iter().map(|(o, _, _)| o.as_str()).collect();
    guided.sort();
    assert_eq!(guided, ["orbitfare.invalid", "orbitfare.test"]);
    let mut task_rows: Vec<(&str, &str)> = tasks
        .iter()
        .map(|(o, _, n)| (o.as_str(), n.as_str()))
        .collect();
    task_rows.sort();
    assert_eq!(
        task_rows,
        [
            ("orbitfare.invalid", "Loyalty points"),
            ("orbitfare.test", "Trip credits")
        ]
    );
}

// GM-43.1 (unit, gmail-discover-merge-keeps): a store scanned before
// migration 0005 is merged when opened by this version.
#[test]
fn an_older_store_is_merged_when_it_is_opened() {
    let conn = Connection::open_in_memory().unwrap();
    conn.pragma_update(None, "foreign_keys", "ON").unwrap();
    let migrations = crate::migrations::MIGRATIONS;
    for sql in &migrations[..4] {
        conn.execute_batch(sql).unwrap();
    }
    seed_scanned(
        &conn,
        "orbitfare.test",
        &org("Orbitfare", 10, "order", "2018-04-05", "2026-10-05"),
    )
    .unwrap();
    seed_scanned(
        &conn,
        "orbitfare.invalid",
        &org("Orbitfare", 4, "receipt", "2024-02-05", "2025-03-05"),
    )
    .unwrap();
    seed_scanned(
        &conn,
        "faretrail.test",
        &org("Orbitfare", 3, "receipt", "2024-01-01", "2024-06-01"),
    )
    .unwrap();
    for sql in &migrations[4..6] {
        conn.execute_batch(sql).unwrap();
    }
    let merged = scanned_visible(&conn).unwrap().1;
    assert_eq!(merged.len(), 1);
    assert_eq!(
        merged["orbitfare.test"],
        ["orbitfare.test", "orbitfare.invalid"]
    );
}

// TEST-064, SEC-112: the merged row keeps the newer unsubscribe link, a link
// with no instant losing; a part's link off the lead's site is marked.
#[test]
fn the_merged_row_keeps_the_newer_link_and_marks_a_parts() {
    use crate::services::scan::Unsubscribe;
    let link = |url: &str, day: &str, at: Option<i64>| Unsubscribe {
        link: url.to_owned(),
        date: day.to_owned(),
        at,
        off_site: false,
    };
    let with_link = |unsubscribe: Option<Unsubscribe>| Org {
        unsubscribe,
        ..org("Orbitfare", 3, "receipt", "2024-01-01", "2025-01-01")
    };
    // The part's link is newer: kept, and marked, since it is off the lead's site.
    let mut lead = with_link(Some(link(
        "https://orbitfare.test/u",
        "2025-01-01",
        Some(100),
    )));
    lead.take_part(
        "orbitfare.test",
        with_link(Some(link(
            "https://orbitfare.invalid/u",
            "2025-02-01",
            Some(200),
        ))),
    );
    let kept = lead.unsubscribe.unwrap();
    assert_eq!(kept.link, "https://orbitfare.invalid/u");
    assert!(kept.off_site);
    // The lead's link is newer: it stays, unmarked.
    let mut lead = with_link(Some(link(
        "https://orbitfare.test/u",
        "2025-03-01",
        Some(300),
    )));
    lead.take_part(
        "orbitfare.test",
        with_link(Some(link(
            "https://orbitfare.invalid/u",
            "2025-02-01",
            Some(200),
        ))),
    );
    let kept = lead.unsubscribe.unwrap();
    assert_eq!(kept.link, "https://orbitfare.test/u");
    assert!(!kept.off_site);
    // A link with no instant loses to one with an instant.
    let mut lead = with_link(Some(link(
        "mailto:leave@orbitfare.test",
        "2025-01-01",
        Some(1),
    )));
    lead.take_part(
        "orbitfare.test",
        with_link(Some(link(
            "https://orbitfare.invalid/u",
            "2026-01-01",
            None,
        ))),
    );
    assert_eq!(
        lead.unsubscribe.unwrap().link,
        "mailto:leave@orbitfare.test"
    );
}
