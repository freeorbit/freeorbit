use std::collections::BTreeMap;

use freeorbit_core::Core;
use freeorbit_uplink::{self as gmail, ServiceStatus};

use super::*;
use crate::uplink::checklist_mailbox::Profile;
use crate::uplink::local;

fn built(name: &str) -> (tempfile::TempDir, Core) {
    let scenario = all().into_iter().find(|s| s.name == name).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    (scenario.build)(&core).unwrap_or_else(|err| panic!("{name}: {err}"));
    (dir, core)
}

fn rows(core: &Core) -> Vec<gmail::FoundService> {
    gmail::scan_status(&core.context(UPLINK).unwrap(), None)
        .unwrap()
        .services
}

fn counts(core: &Core) -> BTreeMap<&'static str, usize> {
    let mut out = BTreeMap::new();
    for row in rows(core) {
        *out.entry(row.status.id()).or_default() += 1;
    }
    out
}

fn downlink_names(core: &Core) -> Vec<String> {
    let ctx = core.context(freeorbit_downlink::ID).unwrap();
    freeorbit_downlink::my_companies(&ctx)
        .unwrap()
        .into_iter()
        .map(|company| company.name)
        .collect()
}

#[test]
fn every_updates_state_builds_with_ai_off() {
    for scenario in all() {
        let (_dir, core) = built(scenario.name);
        assert!(!core.app_state().unwrap().assistant_on, "{}", scenario.name);
        let place = core.journey_place().unwrap().unwrap();
        assert_eq!(
            (place.part.as_str(), place.item.as_str()),
            ("accounts", "checklist")
        );
    }
}

#[test]
fn fresh_lists_twelve_services_to_do_with_spotify_added() {
    let (_dir, core) = built("gmail-updates-fresh");
    let all = rows(&core);
    assert_eq!(all.len(), 12);
    assert!(all.iter().all(|row| row.status == ServiceStatus::Todo));
    let spotify = all.iter().find(|row| row.added).unwrap();
    assert_eq!(
        (spotify.organization.as_str(), spotify.name.as_str()),
        (SPOTIFY_ROW, "Spotify")
    );
    assert!(spotify.domains.is_empty());
    for row in &all {
        assert!(!row.name.contains("DLPH") && !row.category.contains("DLPH"));
    }
}

#[test]
fn midway_counts_seven_to_do_and_one_or_two_of_the_rest() {
    let (_dir, core) = built("gmail-updates-midway");
    let counts = counts(&core);
    assert_eq!(counts["todo"], 7);
    assert_eq!(counts["done"], 2);
    assert_eq!(counts["skipped"], 1);
    assert_eq!(counts["delete-account"], 1);
    assert_eq!(counts["unsubscribe"], 1);
}

#[test]
fn the_fixture_catalog_suggests_the_tasks_the_list_checks_name() {
    let (_dir, core) = built("gmail-updates-fresh");
    let ctx = core.context(UPLINK).unwrap();
    let v1 = local::d23_catalog(Profile::Tiny);
    let v2 = local::d23_catalog_v2(Profile::Tiny);
    let opens = |row: &str, catalog: &gmail::Catalog| {
        let guide = gmail::service_guide_with(&ctx, row, catalog).unwrap();
        let suggested: Vec<_> = guide
            .tabs
            .iter()
            .filter(|t| t.suggested)
            .map(|t| t.id.clone())
            .collect();
        (guide.opens, suggested)
    };
    let ce = || ("change-email".to_owned(), vec!["change-email".to_owned()]);
    assert_eq!(opens(REVENUE, &v1), ce());
    assert_eq!(opens(SLACK, &v1), ce(), "Delete account falls back to Work");
    assert_eq!(opens(ETSY, &v1), ce(), "the guide beats Shopping");
    assert_eq!(opens(ODD, &v1), ("change-email".to_owned(), vec![]));
    assert_eq!(opens(CORNER, &v1).1, ["unsubscribe"]);
    assert_eq!(opens("linkedin.com", &v1).1, ["change-email"]);
    assert_eq!(opens("linkedin.com", &v2).1, ["unsubscribe"]);
    let clinic = gmail::service_guide_with(&ctx, CLINIC, &v1).unwrap();
    assert!(clinic
        .tabs
        .iter()
        .all(|tab| tab.ours == gmail::OurTask::None));
    let clinic = gmail::service_guide_with(&ctx, CLINIC, &v2).unwrap();
    assert_eq!(clinic.tab(CE).unwrap().ours, gmail::OurTask::Covered);
    let spotify = gmail::service_guide_with(&ctx, SPOTIFY_ROW, &v1).unwrap();
    assert_eq!(
        spotify.tab(CE).unwrap().ours,
        gmail::OurTask::Covered,
        "matched by name"
    );
    let netflix = gmail::service_guide_with(&ctx, NETFLIX, &v1).unwrap();
    assert_eq!(
        netflix.tab("delete-account").unwrap().ours,
        gmail::OurTask::NotCovered
    );
    assert!(netflix.help.is_some());
}

#[test]
fn own_guides_sit_on_their_tabs_and_v2_marks_northbank_updated() {
    let (_dir, core) = built("gmail-updates-own-guides");
    let ctx = core.context(UPLINK).unwrap();
    let v1 = local::d23_catalog(Profile::Tiny);
    let v2 = local::d23_catalog_v2(Profile::Tiny);
    let own = |row: &str, tab: &str, catalog: &gmail::Catalog| {
        gmail::service_guide_with(&ctx, row, catalog)
            .unwrap()
            .tab(tab)
            .and_then(|tab| tab.own.clone())
    };
    match own(NORTHBANK, CE, &v1).unwrap() {
        gmail::OwnGuide::Sections { sections, sources } => {
            assert_eq!(sources.len(), 2);
            assert_eq!(sections.iter().map(|s| s.links.len()).sum::<usize>(), 2);
        }
        other => panic!("{other:?}"),
    }
    assert!(matches!(
        own(CLINIC, "unsubscribe", &v1),
        Some(gmail::OwnGuide::Note { .. })
    ));
    assert!(matches!(
        own(ODD, CE, &v1),
        Some(gmail::OwnGuide::Note { .. })
    ));
    let etsy = gmail::service_guide_with(&ctx, ETSY, &v1).unwrap();
    let task = etsy.tabs.iter().find(|tab| tab.added).unwrap();
    assert_eq!(task.label, LOYALTY_TASK);
    assert!(task.own.is_some() && !task.suggested);
    let before = gmail::service_guide_with(&ctx, NORTHBANK, &v1).unwrap();
    assert!(!before.tab(CE).unwrap().ours_updated);
    let after = gmail::service_guide_with(&ctx, NORTHBANK, &v2).unwrap();
    assert!(after.tab(CE).unwrap().ours_updated);
    let etsy_after = gmail::service_guide_with(&ctx, ETSY, &v2).unwrap();
    assert_eq!(
        etsy_after.tabs.iter().find(|t| t.added).unwrap().own,
        task.own
    );
    assert_eq!(counts(&core)["todo"], 7, "own guides set no status");
}

#[test]
fn the_export_holds_every_service_and_no_mail_canary() {
    let (_dir, core) = built("gmail-updates-own-guides");
    let ctx = core.context(UPLINK).unwrap();
    for format in ["markdown", "csv"] {
        let text = gmail::export_checklist(&ctx, format).unwrap();
        let upper = text.to_uppercase();
        for kind in ["BODY", "SUBJECT", "ADDRESS", "UNSUBSCRIBE"] {
            assert!(
                !upper.contains(&format!("DLPH-D23-CANARY-{kind}")),
                "{format} {kind}"
            );
        }
        assert!(!text.contains("dlph-d23-unused"), "{format}");
        for name in ["Netflix", "Odd Sender", "Spotify", LOYALTY_TASK] {
            assert!(text.contains(name), "{format} {name}");
        }
    }
}

#[test]
fn downlink_gets_names_and_domains_once_and_only_new_ones_after() {
    let (_dir, core) = built("gmail-updates-downlink-on");
    assert_eq!(core.handover_targets(UPLINK).unwrap().len(), 1);
    let offer = core
        .handover_offer(UPLINK, freeorbit_downlink::ID, "services")
        .unwrap();
    assert_eq!(offer.items.len(), 12);
    let skipped = offer.items.iter().find(|item| item.key == CORNER).unwrap();
    assert!(!skipped.ticked);
    assert!(downlink_names(&core).is_empty());

    let (_dir, core) = built("gmail-updates-downlink-sent");
    let mut names = downlink_names(&core);
    names.sort();
    assert_eq!(names, ["Netflix", "Northbank", "Revenue Office"]);
    let again = approve_only(&core, &[NETFLIX, CLINIC]).unwrap();
    let sent = core
        .handover_send(
            UPLINK,
            freeorbit_downlink::ID,
            "services",
            &again,
            d23::TODAY,
        )
        .unwrap();
    assert_eq!(sent.receipt.added, 1);
    assert_eq!(counts(&core)["todo"], 7, "sending changes no status");
}

#[test]
fn typical_has_180_services_and_60_handled_in_every_status() {
    let (_dir, core) = built("gmail-updates-typical");
    assert_eq!(rows(&core).len(), 180);
    let counts = counts(&core);
    assert_eq!(counts["todo"], 120);
    for status in ["done", "skipped", "delete-account", "unsubscribe"] {
        assert_eq!(counts[status], 15, "{status}");
    }
}
