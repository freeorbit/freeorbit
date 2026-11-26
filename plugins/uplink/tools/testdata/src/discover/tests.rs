use std::collections::BTreeSet;

use freeorbit_uplink as uplink;

use super::mail::F12_FIRST_HOST as F12;
use super::states::{F1, F10, F12_EARLY, F12_EARLY_GUIDE, F12_EARLY_TASK, F7, F9, LUMEN};
use super::*;
use crate::testkit::build as build_state;
use crate::DEFAULT_SEED;

const UPLINK: &str = freeorbit_uplink::ID;

fn row<'a>(rows: &'a [Row], id: &str) -> &'a Row {
    rows.iter()
        .find(|r| r.id == id)
        .unwrap_or_else(|| panic!("{id}"))
}

fn hidden(core: &freeorbit_core::Core, step: &str) -> bool {
    core.hidden_help(UPLINK).unwrap().iter().any(|s| s == step)
}

#[test]
fn the_suggested_order_is_the_specs() {
    let rows = rows(Profile::Tiny, DEFAULT_SEED);
    let ids: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
    let at = |id: &str| ids.iter().position(|x| *x == id).unwrap();
    assert!(at("F1") < at("F9"), "F1 (9) comes before F9 (4)");
    let unsorted: Vec<&str> = ids
        .iter()
        .copied()
        .filter(|id| id.starts_with('F') && row(&rows, id).category == "unsorted")
        .collect();
    // GM-14.3: F5 and F11 now take the first kind that maps.
    assert_eq!(unsorted, ["F6", "F10", "F7", "F8"]);
    let groups: Vec<usize> = rows
        .iter()
        .map(|r| GROUPS.iter().position(|g| *g == r.category).unwrap())
        .collect();
    assert!(groups.windows(2).all(|w| w[0] <= w[1]));
}

#[test]
fn small_and_large_add_d23s_extras_and_the_big_organization() {
    let small = rows(Profile::Small, DEFAULT_SEED);
    assert_eq!(small.len(), 27 + 28);
    assert_eq!(big_org().len(), BIG_ORG_MESSAGES);
    let large = rows(Profile::Large, DEFAULT_SEED);
    assert_eq!(large.len(), 27 + 28 + 1);
    assert_eq!(row(&large, "B1").count, 20_000, "the big organization");
}

/// The bytes come from the seed alone, so no real archive, mailbox, or
/// person enters the generator (R-GM-20).
// R-GM-20
#[test]
fn the_same_seed_writes_the_same_bytes() {
    for profile in [Profile::Tiny, Profile::Small] {
        assert_eq!(mbox(profile, DEFAULT_SEED), mbox(profile, DEFAULT_SEED));
        assert_eq!(
            manifest_json(profile, DEFAULT_SEED),
            manifest_json(profile, DEFAULT_SEED)
        );
    }
    assert_ne!(mbox(Profile::Tiny, 1), mbox(Profile::Tiny, DEFAULT_SEED));
}

#[test]
fn markers_and_canaries_sit_only_where_allowed() {
    for mail in own_mail(Profile::Tiny) {
        let text = String::from_utf8_lossy(&mbox::render(std::slice::from_ref(&mail))).into_owned();
        let tag = &mail.tag;
        assert!(
            text.contains(&format!("DLPH-D29-CANARY-SUBJECT-{tag}")),
            "{tag}"
        );
        assert!(
            text.contains(&format!("DLPH-D29-CANARY-BODY-{tag}")),
            "{tag}"
        );
        if tag != "N-self-1" {
            // Mara's own address carries no canary, or it would not be hers.
            assert!(
                text.contains(&format!("DLPH-D29-CANARY-ADDRESS-{tag}")),
                "{tag}"
            );
        }
        // R-GM-241's name canaries are DS-GM-24's, planted on F6 and F10.
        assert!(
            !text
                .replace("DLPH-D29-", "")
                .replace("DLPH-D24-CANARY-NAME-", "")
                .contains("DLPH-"),
            "{tag}: R-GM-29"
        );
        // R-GM-103: a kind word in a body stands beside the body canary.
        for line in &mail.body {
            let line = String::from_utf8_lossy(line);
            if line.contains("invoice") {
                assert!(line.contains("DLPH-D29-CANARY-BODY-"), "{line}");
            }
        }
    }
    let d23 = d23::render(&d23_mail(Profile::Tiny, DEFAULT_SEED));
    assert!(!String::from_utf8_lossy(&d23).contains("DLPH-D29-"));
    for profile in [Profile::Tiny, Profile::Small] {
        let manifest = manifest_json(profile, DEFAULT_SEED);
        assert!(!manifest.contains('@') && !manifest.contains("CANARY"));
    }
}

/// The scanned state is DS-GM-29's manifest: no row for mail Mara sent
/// herself (GM-13.4), and years read in Sydney.
// GM-13.5
#[test]
fn the_scanned_state_matches_the_manifest() {
    let (_dir, core) = build_state("gmail-discover-scanned");
    let ctx = core.context(UPLINK).unwrap();
    let status = uplink::scan_status(&ctx, None).unwrap();
    let manifest = rows(Profile::Tiny, DEFAULT_SEED);
    for found in &status.services {
        let expected = manifest
            .iter()
            .find(|r| found.domains.iter().any(|d| r.domains.contains(d)))
            .unwrap_or_else(|| panic!("{} is in the manifest", found.organization));
        // F12 is one company under two endings: one row of both (GM-43).
        assert_eq!(found.count as usize, expected.count, "{}", expected.id);
        assert_eq!(found.category_id, expected.category, "{}", expected.id);
        let year = |day: &Option<String>| day.as_deref().and_then(|d| d[..4].parse::<i64>().ok());
        assert_eq!(
            year(&found.earliest),
            expected.first_year,
            "{}",
            expected.id
        );
        assert_eq!(year(&found.latest), expected.last_year, "{}", expected.id);
        assert_eq!(
            found.kinds.is_empty(),
            expected.kinds.is_empty(),
            "{}",
            expected.id
        );
    }
    for expected in &manifest {
        assert!(
            status
                .services
                .iter()
                .any(|s| s.domains.iter().any(|d| expected.domains.contains(d))),
            "{} has a row",
            expected.id
        );
    }
    let quietco = status
        .services
        .iter()
        .find(|s| s.organization == F7)
        .unwrap();
    assert!(
        !quietco.kinds.iter().any(|k| k.contains("invoice")),
        "R-GM-103"
    );
    assert!(!hidden(&core, "accounts.scan"));
    assert!(!hidden(&core, "accounts.checklist"));
}

#[test]
fn the_discover_states_hold_what_they_say() {
    let (_dir, core) = build_state("gmail-discover-ready");
    let ctx = core.context(UPLINK).unwrap();
    assert!(uplink::scan_status(&ctx, None).unwrap().services.is_empty());
    assert!(!hidden(&core, "accounts.scan"));
    let place = core.journey_place().unwrap().unwrap();
    assert_eq!(
        (place.part.as_str(), place.item.as_str()),
        ("accounts", "scan")
    );

    let (_dir, core) = build_state("gmail-discover-paused");
    let ctx = core.context(UPLINK).unwrap();
    let job = core
        .jobs()
        .unwrap()
        .into_iter()
        .find(|job| job.kind == uplink::SCAN_JOB_KIND)
        .unwrap();
    let status = uplink::scan_status(&ctx, Some(&job)).unwrap();
    // GM-13.6
    assert!(!status.services.is_empty(), "the rows so far");
    assert!(
        status.done > 0 && status.done < status.total,
        "{} of {}",
        status.done,
        status.total
    );

    let (_dir, core) = build_state("gmail-discover-arranged");
    let ctx = core.context(UPLINK).unwrap();
    let status = uplink::scan_status(&ctx, None).unwrap();
    let find = |key: &str| {
        status
            .services
            .iter()
            .find(|s| s.organization == key)
            .unwrap()
    };
    assert_eq!(find(F10).category_id, "social");
    assert_eq!(find(F7).category_id, "work");
    assert_eq!(find(F9).group_position, find(F1).group_position);
    assert_eq!(find(F9).position + 1, find(F1).position);
    assert!(hidden(&core, "accounts.scan"));
    assert!(hidden(&core, "accounts.checklist"));

    let (_dir, core) = build_state("gmail-discover-added");
    let ctx = core.context(UPLINK).unwrap();
    let status = uplink::scan_status(&ctx, None).unwrap();
    let added: BTreeSet<&str> = status
        .services
        .iter()
        .filter(|s| s.added)
        .map(|s| s.name.as_str())
        .collect();
    assert!(added.contains(LUMEN), "{added:?}");
    assert_eq!(added.len(), 2, "{added:?}");
    let lumen = status.services.iter().find(|s| s.name == LUMEN).unwrap();
    assert_eq!(lumen.category_id, "unsorted");
    let unsorted_last = status
        .services
        .iter()
        .filter(|s| s.category_id == "unsorted")
        .max_by_key(|s| s.position)
        .unwrap();
    assert_eq!(unsorted_last.name, LUMEN, "added last, by the order added");
}

/// R-GM-94 for the one way in Discover adds: a scan stopped part way. A whole
/// read and scan are the Assess states' test.
#[test]
fn a_stopped_scan_leaves_its_archive_as_written() {
    // GM-13.7
    let (dir, _core) = build_state("gmail-discover-paused");
    let bytes = std::fs::read(dir.path().join(states::file_name(Profile::Large))).unwrap();
    let fresh =
        crate::takeout::zip_bytes(&files(Profile::Large, DEFAULT_SEED), DEFAULT_SEED).unwrap();
    assert!(bytes == fresh, "R-GM-94: gmail-discover-paused");
}

/// One part of F12 as the checklist and its guide show it: status, category,
/// own guide texts, and added task names.
fn part(
    core: &freeorbit_core::Core,
    organization: &str,
) -> (String, String, Vec<String>, Vec<String>) {
    let ctx = core.context(UPLINK).unwrap();
    let shown = uplink::scan_status(&ctx, None).unwrap();
    let row = shown
        .services
        .iter()
        .find(|row| row.organization == organization)
        .unwrap_or_else(|| panic!("{organization} is a row"));
    let guide = uplink::service_guide(&ctx, organization).unwrap();
    let own = guide
        .tabs
        .iter()
        .filter_map(|tab| tab.own.as_ref())
        .map(|own| format!("{own:?}"))
        .collect();
    let added = guide
        .tabs
        .iter()
        .filter(|tab| tab.added)
        .map(|tab| tab.label.clone())
        .collect();
    (
        row.status.id().to_owned(),
        row.category_id.clone(),
        own,
        added,
    )
}

fn f12_rows(core: &freeorbit_core::Core) -> Vec<uplink::FoundService> {
    let ctx = core.context(UPLINK).unwrap();
    uplink::scan_status(&ctx, None)
        .unwrap()
        .services
        .into_iter()
        .filter(|row| row.name == "Orbitfare")
        .collect()
}

// GM-43.1, GM-43.3: gmail-discover-merged shows F12 as one row with the
// orbitfare.test part's marks; the recorded part's are kept, not shown.
#[test]
fn the_merged_state_shows_one_row_of_the_larger_part() {
    let (_dir, core) = build_state("gmail-discover-merged");
    let rows = f12_rows(&core);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].organization, F12);
    assert_eq!(rows[0].parts, [F12, F12_EARLY]);
    assert_eq!(rows[0].count, 14);
    assert_eq!(
        part(&core, F12),
        ("todo".into(), "shopping".into(), vec![], vec![])
    );
}

// gmail-discover-merge-keeps (R-GM-240): Split gives each part exactly what
// it had, matched by marker, and it stays split after a restart. The store's
// tests hold the rescan and what I set on the merged row (GM-43.4, GM-43.6).
#[test]
fn a_split_gives_each_part_back_its_records() {
    let (dir, core) = build_state("gmail-discover-merged");
    uplink::split_service(&core.context(UPLINK).unwrap(), F12).unwrap();
    let check = |core: &freeorbit_core::Core| {
        assert_eq!(f12_rows(core).len(), 2);
        let (status, category, own, added) = part(core, F12_EARLY);
        assert_eq!((status.as_str(), category.as_str()), ("done", "finance"));
        assert_eq!(own.len(), 1);
        assert!(own[0].contains(F12_EARLY_GUIDE));
        assert_eq!(added, [F12_EARLY_TASK]);
        assert_eq!(
            part(core, F12),
            ("todo".into(), "shopping".into(), vec![], vec![])
        );
    };
    check(&core);
    drop(core);
    let core = crate::testkit::open(dir.path()).unwrap();
    check(&core);
}
