use freeorbit_core::Core;
use freeorbit_uplink as gmail;

use super::states::{self, nofilters_listed};
use super::*;
use crate::scenarios::build;
use crate::DEFAULT_SEED;

const UPLINK: &str = freeorbit_uplink::ID;

fn review(core: &Core) -> gmail::Review {
    gmail::move_state(&core.context(UPLINK).unwrap(), &[])
        .unwrap()
        .review
}

fn row<'a>(rows: &'a [gmail::ReviewRow], text: &str) -> &'a gmail::ReviewRow {
    rows.iter()
        .find(|r| r.title.contains(text) || r.detail.contains(text))
        .unwrap_or_else(|| panic!("no row for {text} in {rows:?}"))
}

#[test]
fn the_archive_holds_l1_to_l8_and_four_labels_with_markers_where_allowed() {
    let tiny = files(Profile::Tiny, DEFAULT_SEED);
    let xml =
        String::from_utf8_lossy(&tiny.iter().find(|(n, _)| n == FILTERS).unwrap().1).into_owned();
    assert_eq!(xml.matches("<entry>").count(), 8);
    assert_eq!(
        xml.matches(FILTER_CANARY).count(),
        1,
        "R-GM-135: L2's criterion"
    );
    let labels: Vec<String> = label_counts(Profile::Tiny, DEFAULT_SEED)
        .into_iter()
        .map(|(l, _)| l)
        .collect();
    let mut want: Vec<String> = LABELS.iter().map(|l| (*l).to_owned()).collect();
    want.sort();
    assert_eq!(labels, want);
    for (name, bytes) in &tiny {
        let text = String::from_utf8_lossy(bytes);
        if name == assess::MBOX {
            for line in text.lines().filter(|l| l.contains("DLPH-D35-")) {
                assert!(line.starts_with("X-Gmail-Labels:"), "R-GM-131: {line}");
            }
        }
    }
    assert!(!files(Profile::NoFilters, DEFAULT_SEED)
        .iter()
        .any(|(n, _)| n == FILTERS));
    assert_eq!(filters_xml(5).matches("<entry>").count(), 13, "small");
    assert_eq!(filters_xml(15).matches("<entry>").count(), 23, "typical");
    assert_eq!(
        files(Profile::Small, DEFAULT_SEED),
        files(Profile::Small, DEFAULT_SEED),
        "R-GM-38"
    );
    let confirm =
        String::from_utf8_lossy(&confirmation(crate::uplink::new_provider::MARA)).into_owned();
    assert!(
        confirm.contains("forwarding-noreply@google.com")
            && confirm.contains(CODE)
            && confirm.contains(".invalid/"),
        "R-GM-137"
    );
}

/// Where the app today differs from `forwarding/filters.md`. The test fails
/// when one is fixed, so the list only shrinks.
const FILTER_GAPS: &[&str] = &["L7's size criterion is not shown"];

#[test]
fn filters_listed_shows_each_filter_and_label_whole() {
    // GM-12.1, R-GM-47
    let (_dir, core) = build("gmail-filters-listed");
    let review = review(&core);
    assert!(review.filter_file);
    assert_eq!(review.filters.len(), 8, "R-GM-134");
    assert!(
        row(&review.filters, "weekly-digest.test")
            .detail
            .contains("Delete")
            || row(&review.filters, "weekly-digest.test")
                .title
                .contains("Delete"),
        "L3's delete"
    );
    assert!(
        row(&review.filters, "club-news.test").forwards,
        "L6 forwards, said in its row"
    );
    assert!(
        row(&review.filters, "Ada Brennan")
            .detail
            .contains("important")
            || row(&review.filters, "Ada Brennan")
                .title
                .contains("important")
    );
    let labels: Vec<&str> = review.labels.iter().map(|r| r.title.as_str()).collect();
    for label in LABELS {
        assert!(
            labels.contains(&label),
            "R-GM-47: {label} whole in {labels:?}"
        );
    }
    assert!(
        !labels.contains(&"Big"),
        "a label only a filter names is no row"
    );
    assert!(review
        .filters
        .iter()
        .chain(&review.labels)
        .all(|r| r.mark.is_none()));
    let mut gaps = Vec::new();
    let l7 = row(&review.filters, "Has an attachment");
    if !format!("{} {}", l7.title, l7.detail).contains("10") {
        gaps.push("L7's size criterion is not shown");
    }
    assert_eq!(gaps, FILTER_GAPS);
    assert!(!core.app_state().unwrap().assistant_on, "R-GM-27");
}

#[test]
fn filters_marked_keeps_its_marks_after_a_restart() {
    // GM-12.2
    let (dir, core) = build("gmail-filters-marked");
    drop(core);
    let core = crate::open(dir.path()).unwrap();
    let review = review(&core);
    let mark = |rows: &[gmail::ReviewRow], text: &str| row(rows, text).mark;
    assert_eq!(
        mark(&review.filters, "alerts@northbank.test"),
        Some(gmail::Mark::Recreate)
    );
    assert_eq!(
        mark(&review.filters, "Rechnung"),
        Some(gmail::Mark::Recreate)
    );
    assert_eq!(
        mark(&review.filters, "weekly-digest.test"),
        Some(gmail::Mark::Ignore)
    );
    assert_eq!(
        mark(&review.filters, "club-news.test"),
        Some(gmail::Mark::Ignore)
    );
    assert_eq!(
        review
            .labels
            .iter()
            .find(|r| r.title == "Money/Bank")
            .unwrap()
            .mark,
        Some(gmail::Mark::Recreate)
    );
    let marked = review
        .filters
        .iter()
        .chain(&review.labels)
        .filter(|r| r.mark.is_some())
        .count();
    assert_eq!(marked, 5, "R-GM-136: the rest unmarked");
    let forward = gmail::move_state(&core.context(UPLINK).unwrap(), &[])
        .unwrap()
        .forward;
    assert!(
        forward.added && forward.confirmed && forward.turned_on && forward.keep_copy,
        "built from gmail-forward-on, a copy kept"
    );
}

#[test]
fn nofilters_lists_the_labels_and_says_no_export_was_found() {
    // R-GM-63
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    nofilters_listed(&core).unwrap();
    let review = review(&core);
    assert!(!review.filter_file && review.filters.is_empty(), "R-GM-63");
    assert_eq!(review.labels.len(), LABELS.len());
}

#[test]
fn the_forward_states_hold_the_users_marks_and_send_or_read_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    let d39 = states::pending(&core).unwrap().unwrap();
    assert_eq!(
        d39.folder("INBOX").len(),
        1,
        "R-GM-137: the confirmation waits in DS-GM-39's INBOX"
    );
    let forward = gmail::move_state(&core.context(UPLINK).unwrap(), &[])
        .unwrap()
        .forward;
    assert!(forward.added && !forward.confirmed && !forward.turned_on);
    let log = d39.log();
    assert!(
        !log.iter()
            .any(|l| l.command.contains("FETCH") || l.protocol == "SMTP"),
        "R-GM-32: nothing read or sent: {log:?}"
    );
    assert!(
        log.iter()
            .all(|l| !l.refused && !l.detail.contains(FILTER_CANARY)),
        "R-GM-133, R-GM-135"
    );

    for (state, on, keep) in [
        ("gmail-forward-ready", false, true),
        ("gmail-forward-on", true, true),
        ("gmail-forward-on-nocopy", true, false),
        ("gmail-forward-off", false, true),
        ("gmail-forward-proton", false, true),
    ] {
        let (dir, core) = build(state);
        drop(core);
        let core = crate::open(dir.path()).unwrap();
        let state_now = gmail::move_state(&core.context(UPLINK).unwrap(), &[]).unwrap();
        assert_eq!(state_now.forward.turned_on, on, "R-GM-136: {state}");
        if on {
            assert_eq!(state_now.forward.keep_copy, keep, "{state}");
        }
        assert!(
            state_now.check_done,
            "R-GM-132: Move held as done in {state}"
        );
        assert_eq!(
            state_now.address.as_deref(),
            Some(crate::uplink::new_provider::MARA)
        );
    }
    let (_dir, core) = build("gmail-forward-proton");
    let setup = gmail::setup(&core.context(UPLINK).unwrap())
        .unwrap()
        .unwrap();
    assert_eq!(
        setup.provider_id, "proton",
        "R-GM-130: no port at the provider"
    );
}

#[test]
fn small_lists_each_filter_and_label_in_the_manifest_once() {
    // GM-12.1
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    crate::uplink::prepared::read_zip(
        &core,
        "Takeout-d35-small.zip",
        &files(Profile::Small, DEFAULT_SEED),
    )
    .unwrap();
    crate::uplink::prepared::set_up(&core, "fastmail", crate::uplink::new_provider::MARA).unwrap();
    let review = review(&core);
    assert_eq!(review.filters.len(), 13, "L1 to L8 and 5 more");
    let mut shown: Vec<String> = review.labels.iter().map(|r| r.title.clone()).collect();
    shown.sort();
    let manifest: Vec<String> = label_counts(Profile::Small, DEFAULT_SEED)
        .into_iter()
        .map(|(l, _)| l)
        .collect();
    assert_eq!(shown, manifest, "R-GM-38");
}
