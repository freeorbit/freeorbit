use std::collections::BTreeMap;

use freeorbit_core::Core;
use freeorbit_uplink::{self as gmail, ServiceStatus};

use super::*;
use crate::uplink::checklist_mailbox::Profile;
use crate::uplink::local;

/// The Facebook row: its catalog domains are one row, keyed by the first (D-GM-105).
const FACEBOOK: &str = "facebook.com";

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
    // GM-16.4, GM-16.15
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
    assert_eq!(
        opens(GITHUB, &v1),
        ce(),
        "Delete account falls back to Work"
    );
    assert_eq!(opens(ETSY, &v1), ce(), "the guide beats Shopping");
    assert_eq!(opens(ODD, &v1), ("change-email".to_owned(), vec![]));
    assert_eq!(opens(CORNER, &v1).1, ["unsubscribe"]);
    assert_eq!(opens(FACEBOOK, &v1).1, ["change-email"]);
    assert_eq!(opens(FACEBOOK, &v2).1, ["unsubscribe"]);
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
fn every_service_has_four_tabs_and_each_covered_tab_its_sources_and_date() {
    // GM-16.4, GM-16.11
    // GM-16, ported from DS-GM-20: four tabs, and no shipped tab without a source.
    let (_dir, core) = built("gmail-updates-fresh");
    let ctx = core.context(UPLINK).unwrap();
    let v1 = local::d23_catalog(Profile::Tiny);
    for row in rows(&core) {
        let guide = gmail::service_guide_with(&ctx, &row.organization, &v1).unwrap();
        let ours: Vec<&str> = guide
            .tabs
            .iter()
            .filter(|tab| !tab.added)
            .map(|tab| tab.id.as_str())
            .collect();
        assert_eq!(
            ours,
            [CE, "other-emails", "unsubscribe", "delete-account"],
            "{}",
            row.name
        );
        for tab in guide
            .tabs
            .iter()
            .filter(|tab| tab.ours == gmail::OurTask::Covered)
        {
            assert!(!tab.shipped_sources.is_empty(), "{} {}", row.name, tab.id);
            assert!(tab.checked.is_some(), "{} {}", row.name, tab.id);
        }
    }
    let digest = gmail::service_guide_with(&ctx, DIGEST, &v1).unwrap();
    assert_eq!(
        digest.tab("other-emails").unwrap().ours,
        gmail::OurTask::NotCovered
    );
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
    // R-GM-23, GM-16.9: the unsubscribe link is never in an export.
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

/// `export-text` Huge, any script (GM-27, R-GM-71): a 5 MB note in every persona script.
fn huge_note() -> String {
    let scripts = "Mara Lindqvist, Ольга, 李雷, ليلى, Ngozi\u{a0}Okafor\u{3000}";
    let mut note = String::from("DLPH-D23-NOTE-HUGE-START ");
    let mut n = 0u32;
    while note.len() < 5 * 1024 * 1024 {
        n += 1;
        note.push_str(&format!("Line {n}: {scripts}\n"));
    }
    note.push_str("DLPH-D23-NOTE-HUGE-END");
    note
}

#[test]
fn a_huge_note_is_whole_in_both_exports() {
    let (_dir, core) = built("gmail-updates-own-guides");
    let ctx = core.context(UPLINK).unwrap();
    let note = huge_note();
    gmail::save_guide(&ctx, CLINIC, CE, OwnGuide::Note { note: note.clone() }).unwrap();
    let saved = gmail::service_guide(&ctx, CLINIC).unwrap();
    assert_eq!(
        saved.tab(CE).unwrap().own,
        Some(OwnGuide::Note { note: note.clone() })
    );
    let last_line = note.lines().rev().nth(1).unwrap();
    for format in ["markdown", "csv"] {
        let text = gmail::export_checklist(&ctx, format).unwrap();
        for part in [
            "DLPH-D23-NOTE-HUGE-START",
            "DLPH-D23-NOTE-HUGE-END",
            last_line,
        ] {
            assert!(text.contains(part), "{format}: {part}");
        }
        assert!(text.len() > note.len(), "{format}");
    }
}

#[test]
fn downlink_gets_names_and_domains_once_and_only_new_ones_after() {
    // GM-33.2, GM-33.3, GM-33.4, R-GM-24, R-GM-73, GM-16.9
    let (_dir, core) = built("gmail-updates-downlink-on");
    assert_eq!(core.handover_targets(UPLINK).unwrap().len(), 1);
    let offer = core
        .handover_offer(UPLINK, freeorbit_downlink::ID, "services")
        .unwrap();
    let offered = format!("{offer:?}").to_uppercase();
    assert!(
        !offered.contains("CANARY-UNSUBSCRIBE"),
        "no unsubscribe link in a hand-over"
    );
    assert!(
        !offered.contains("/UNSUB"),
        "no unsubscribe link in a hand-over"
    );
    assert_eq!(offer.items.len(), 12);
    let skipped = offer.items.iter().find(|item| item.key == CORNER).unwrap();
    assert!(!skipped.ticked);
    let ticked = offer.items.iter().filter(|item| item.ticked).count();
    assert_eq!(
        ticked, 11,
        "app-handover-sent's Reach clicks Send 11 services"
    );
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

#[test]
fn catalog_v2_shows_our_netflix_guide_was_updated_in_the_app() {
    // R-GM-89, R-GM-90: the app reads the shipped catalog.
    let (_dir, core) = built("gmail-updates-catalog-v2");
    let ctx = core.context(UPLINK).unwrap();
    let netflix = gmail::service_guide(&ctx, NETFLIX).unwrap();
    let tab = netflix.tab(CE).unwrap();
    assert_eq!(tab.own, Some(netflix_own()));
    assert!(tab.ours_updated, "Our guide was updated");
    assert!(!tab.shipped.is_empty(), "View shows the shipped guide");
    let older = older_netflix().unwrap();
    let older = older.get("netflix").unwrap();
    assert_eq!(older.checked.as_deref(), Some(OLDER_CHECKED));
    let shipped = gmail::shipped_catalog().get("netflix").unwrap();
    assert_eq!(older.sections.len(), shipped.sections.len());
    let differing = older
        .sections
        .iter()
        .zip(&shipped.sections)
        .filter(|(a, b)| a != b)
        .count();
    assert_eq!(differing, 1, "one part unlike the shipped guide");
    // Saved over our guide as it still is, a guide shows no note (GM-39).
    let (_dir, core) = built("gmail-updates-own-guides");
    let ctx = core.context(UPLINK).unwrap();
    gmail::save_guide(&ctx, NETFLIX, CE, netflix_own()).unwrap();
    let tab = gmail::service_guide(&ctx, NETFLIX).unwrap();
    assert!(!tab.tab(CE).unwrap().ours_updated);
}

#[test]
fn facebook_and_github_show_their_shipped_other_emails_in_the_app() {
    let (_dir, core) = built("gmail-updates-midway");
    let ctx = core.context(UPLINK).unwrap();
    let names: Vec<(String, String)> = rows(&core)
        .into_iter()
        .map(|row| (row.organization, row.name))
        .collect();
    assert!(
        names.contains(&(FACEBOOK.to_owned(), "Facebook".to_owned())),
        "{names:?}"
    );
    assert!(
        names.contains(&(GITHUB.to_owned(), "GitHub".to_owned())),
        "{names:?}"
    );
    for row in [FACEBOOK, GITHUB] {
        let guide = gmail::service_guide(&ctx, row).unwrap();
        assert_eq!(
            guide.tab("other-emails").unwrap().ours,
            gmail::OurTask::Covered,
            "{row}"
        );
        assert_eq!(
            guide.tab("delete-account").unwrap().ours,
            gmail::OurTask::NotCovered,
            "{row}"
        );
    }
}

/// One RFC 4180 record per row: quoted fields may hold commas, quotes as
/// `""`, and line breaks. None for a field that does not parse.
fn csv_records(text: &str) -> Option<Vec<Vec<String>>> {
    let mut records = Vec::new();
    let mut record = Vec::new();
    let mut field = String::new();
    let mut chars = text.chars().peekable();
    let mut quoted = false;
    while let Some(c) = chars.next() {
        match (quoted, c) {
            (true, '"') if chars.peek() == Some(&'"') => {
                chars.next();
                field.push('"');
            }
            (true, '"') => quoted = false,
            (true, c) => field.push(c),
            (false, '"') if field.is_empty() => quoted = true,
            (false, '"') => return None,
            (false, ',') => record.push(std::mem::take(&mut field)),
            (false, '\r') if chars.peek() == Some(&'\n') => {}
            (false, '\n') => {
                record.push(std::mem::take(&mut field));
                records.push(std::mem::take(&mut record));
            }
            (false, c) => field.push(c),
        }
    }
    if quoted {
        return None;
    }
    if !field.is_empty() || !record.is_empty() {
        record.push(field);
        records.push(record);
    }
    Some(records)
}

/// The cells of a Markdown table row, by its unescaped pipes.
fn markdown_cells(line: &str) -> usize {
    let mut cells = 0;
    let mut escaped = false;
    for c in line.chars() {
        match c {
            '\\' if !escaped => escaped = true,
            '|' if !escaped => cells += 1,
            _ => escaped = false,
        }
    }
    cells
}

#[test]
fn each_export_reads_back_in_its_own_shape() {
    // R-GM-54: CSV per RFC 4180 and Markdown tables with even rows, both UTF-8.
    let (_dir, core) = built("gmail-updates-own-guides");
    let ctx = core.context(UPLINK).unwrap();

    let csv = gmail::export_checklist(&ctx, "csv").unwrap();
    let records = csv_records(&csv).expect("the CSV parses");
    let width = records[0].len();
    assert!(width > 1);
    assert!(records.len() > 10, "a row per service");
    for record in &records {
        assert_eq!(record.len(), width, "{record:?}");
    }
    assert!(records.iter().flatten().any(|cell| cell == "Netflix"));

    let markdown = gmail::export_checklist(&ctx, "markdown").unwrap();
    let mut header: Option<usize> = None;
    for line in markdown.lines() {
        if line.starts_with('|') {
            let cells = markdown_cells(line);
            let width = *header.get_or_insert(cells);
            assert_eq!(cells, width, "{line}");
        } else {
            header = None;
        }
    }
    assert!(markdown.contains("Netflix"));
}
