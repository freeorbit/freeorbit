use std::collections::BTreeSet;

use freeorbit_uplink as gmail;

use super::states::{F1, F10, F7, F9, LUMEN};
use super::*;
use crate::scenarios::build as build_state;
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

fn kinds(row: &Row) -> Vec<&str> {
    row.kinds.keys().copied().collect()
}

#[test]
fn the_manifest_has_the_specs_rows() {
    let rows = rows(Profile::Tiny, DEFAULT_SEED);
    assert_eq!(rows.len(), 22, "S1 to S11 and F1 to F11");
    for (id, count, category, kind_list) in [
        ("F1", 9, "finance", vec!["statement"]),
        ("F2", 7, "shopping", vec!["order", "shipping"]),
        ("F3", 12, "subscriptions", vec!["subscription"]),
        ("F4", 20, "newsletters", vec!["list headers"]),
        ("F5", 4, "unsorted", vec!["invoice", "order"]),
        (
            "F6",
            6,
            "unsorted",
            vec!["password", "sign-up", "verify", "welcome"],
        ),
        ("F7", 3, "unsorted", vec![]),
        ("F8", 1, "unsorted", vec!["you wrote"]),
        ("F9", 6, "finance", vec!["password", "statement", "welcome"]),
        ("F10", 5, "unsorted", vec![]),
        ("F11", 2, "unsorted", vec!["list headers", "receipt"]),
    ] {
        let got = row(&rows, id);
        assert_eq!(
            (got.count, got.category, kinds(got)),
            (count, category, kind_list),
            "{id}"
        );
    }
    for (id, category) in [
        ("S1", "subscriptions"),
        ("S5", "shopping"),
        ("S9", "social"),
        ("S10", "work"),
    ] {
        assert_eq!(row(&rows, id).category, category, "{id}");
    }
    assert_eq!(row(&rows, "S2").category_v1, Some("finance"));
    assert_eq!(row(&rows, "S3").category_v1, Some("government"));
    assert_eq!(row(&rows, "S4").category_v1, Some("health"));
    assert_eq!(
        row(&rows, "F3").domains.len(),
        3,
        "F3's domains are one row"
    );
    assert_eq!(row(&rows, "S1").domains.len(), 2, "S1's two are one row");
    assert_eq!(
        row(&rows, "F1").first_year,
        Some(2010),
        "R-67: 2010 in Sydney"
    );
    let d23_s5 = crate::uplink::checklist_mailbox::messages(
        crate::uplink::checklist_mailbox::Profile::Tiny,
        DEFAULT_SEED,
    )
    .iter()
    .filter(|m| m.service == 5)
    .count();
    let etsy = row(&rows, "S5");
    assert_eq!(etsy.count, d23_s5 + 1);
    assert_eq!(etsy.kinds["subscription"], ["DLPH-D29-S5-1"]);
    for r in &rows {
        assert!(!r
            .domains
            .iter()
            .any(|d| d == "sendgrid.net" || d == "blastmail.test"));
        assert!(r.category != "social" || !r.domains.iter().any(|d| d.ends_with(".test")));
    }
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
    assert_eq!(unsorted, ["F6", "F10", "F5", "F7", "F11", "F8"]);
    let groups: Vec<usize> = rows
        .iter()
        .map(|r| GROUPS.iter().position(|g| *g == r.category).unwrap())
        .collect();
    assert!(groups.windows(2).all(|w| w[0] <= w[1]));
}

#[test]
fn small_and_large_add_d23s_extras_and_the_big_organization() {
    let small = rows(Profile::Small, DEFAULT_SEED);
    assert_eq!(small.len(), 22 + 28);
    assert_eq!(big_org().len(), BIG_ORG_MESSAGES);
    let large = rows(Profile::Large, DEFAULT_SEED);
    assert_eq!(large.len(), 22 + 28 + 1);
    assert_eq!(
        row(&large, "B1").count,
        20_000,
        "sweep-kill-resume's big organization"
    );
}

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
        let text = String::from_utf8_lossy(&mail::render(std::slice::from_ref(&mail))).into_owned();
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
        assert!(
            !text.replace("DLPH-D29-", "").contains("DLPH-"),
            "{tag}: R-29"
        );
        // R-103: a kind word in a body stands beside the body canary.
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

#[test]
fn bulk_mail_names_the_organization_and_the_platform_elsewhere() {
    let all = own_mail(Profile::Tiny);
    for (row_id, host, platform) in [
        ("F2", "parcelpost.test", "sendgrid.net"),
        ("F4", "riverside-gazette.test", "blastmail.test"),
    ] {
        for mail in all.iter().filter(|m| m.row.as_deref() == Some(row_id)) {
            let text =
                String::from_utf8_lossy(&mail::render(std::slice::from_ref(mail))).into_owned();
            let from = text.lines().find(|l| l.starts_with("From: ")).unwrap();
            assert!(from.contains(host) && !from.contains(platform), "{from}");
            for header in ["Return-Path:", "DKIM-Signature:", "Received:"] {
                let line = text.lines().find(|l| l.starts_with(header)).unwrap();
                assert!(line.contains(platform), "R-104: {line}");
            }
        }
    }
}

/// Where the app today differs from D29's manifest, for the app's own chunk.
/// The test fails when one is fixed, so the list only shrinks.
const APP_GAPS: &[&str] = &[
    "a row for gmail.test, mail Mara sent herself",
    "ledgerline.test starts in 2009: years are not read in Sydney (R-67)",
];

/// Where `gmail-discover-added` differs from `discover/groups.md` today.
const ADDED_GAPS: &[&str] =
    &["spotify, not Lumen Credit Union, is last in Unsorted: added rows sort by name"];

#[test]
fn the_scanned_state_matches_the_manifest_but_for_known_app_gaps() {
    let (dir, core) = build_state("gmail-discover-scanned");
    let ctx = core.context(UPLINK).unwrap();
    let status = gmail::scan_status(&ctx, None).unwrap();
    let manifest = rows(Profile::Tiny, DEFAULT_SEED);
    let mut gaps = Vec::new();
    for found in &status.services {
        let Some(expected) = manifest
            .iter()
            .find(|r| r.domains.contains(&found.organization))
        else {
            gaps.push(format!(
                "a row for {}, mail Mara sent herself",
                found.organization
            ));
            continue;
        };
        assert_eq!(found.count as usize, expected.count, "{}", expected.id);
        assert_eq!(found.category_id, expected.category, "{}", expected.id);
        let year = |day: &Option<String>| day.as_deref().and_then(|d| d[..4].parse::<i64>().ok());
        if year(&found.earliest) != expected.first_year {
            gaps.push(format!(
                "{} starts in {}: years are not read in Sydney (R-67)",
                found.organization,
                year(&found.earliest).unwrap_or_default()
            ));
        }
        assert_eq!(year(&found.latest), expected.last_year, "{}", expected.id);
        assert_eq!(
            found.kinds.is_empty(),
            expected.kinds.is_empty(),
            "{}",
            expected.id
        );
    }
    gaps.sort();
    assert_eq!(gaps, APP_GAPS);
    for expected in &manifest {
        assert!(
            status
                .services
                .iter()
                .any(|s| expected.domains.contains(&s.organization)),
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
        "R-103"
    );
    assert!(!hidden(&core, "accounts.scan"));
    assert!(!hidden(&core, "accounts.checklist"));
    let archive = dir.path().join(states::file_name(Profile::Tiny));
    let bytes = std::fs::read(archive).unwrap();
    let fresh =
        crate::uplink::takeout::zip_bytes(&files(Profile::Tiny, DEFAULT_SEED), DEFAULT_SEED)
            .unwrap();
    assert_eq!(bytes, fresh, "R-94: the archive is unchanged");
}

#[test]
fn the_discover_states_hold_what_they_say() {
    let (_dir, core) = build_state("gmail-discover-ready");
    let ctx = core.context(UPLINK).unwrap();
    assert!(gmail::scan_status(&ctx, None).unwrap().services.is_empty());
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
        .find(|job| job.kind == gmail::SCAN_JOB_KIND)
        .unwrap();
    let status = gmail::scan_status(&ctx, Some(&job)).unwrap();
    assert!(!status.services.is_empty(), "the rows so far");
    assert!(
        status.done > 0 && status.done < status.total,
        "{} of {}",
        status.done,
        status.total
    );

    let (_dir, core) = build_state("gmail-discover-arranged");
    let ctx = core.context(UPLINK).unwrap();
    let status = gmail::scan_status(&ctx, None).unwrap();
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
    let status = gmail::scan_status(&ctx, None).unwrap();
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
    let mut gaps = Vec::new();
    if unsorted_last.name != LUMEN {
        gaps.push(format!(
            "{}, not Lumen Credit Union, is last in Unsorted: added rows sort by name",
            unsorted_last.name
        ));
    }
    assert_eq!(gaps, ADDED_GAPS);
}

/// R-94 for each state: the archive in the app home is the generator's.
#[test]
fn every_state_leaves_its_archive_as_written() {
    for (state, profile) in [
        ("gmail-discover-ready", Profile::Tiny),
        ("gmail-discover-paused", Profile::Large),
        ("gmail-discover-arranged", Profile::Tiny),
        ("gmail-discover-added", Profile::Tiny),
    ] {
        let (dir, _core) = build_state(state);
        let bytes = std::fs::read(dir.path().join(states::file_name(profile))).unwrap();
        let fresh =
            crate::uplink::takeout::zip_bytes(&files(profile, DEFAULT_SEED), DEFAULT_SEED).unwrap();
        assert!(bytes == fresh, "R-94: {state}");
    }
}
