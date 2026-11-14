use freeorbit_downlink as downlink;

use crate::downlink::shared::{day, DOWNLINK, TODAY};
use crate::scenarios::build;

fn rows(name: &str) -> Vec<downlink::RequestRow> {
    let (_dir, core) = build(name);
    downlink::requests(&core.context(DOWNLINK).unwrap(), day(TODAY)).unwrap()
}

fn status_of(rows: &[downlink::RequestRow], name: &str) -> downlink::RequestRow {
    rows.iter()
        .find(|row| row.company.name == name)
        .cloned()
        .unwrap_or_else(|| panic!("no {name}"))
}

#[test]
fn every_overview_state_opens() {
    for scenario in super::all() {
        assert!(!rows(scenario.name).is_empty(), "{}", scenario.name);
    }
}

#[test]
fn the_window_holds_w1_to_w9_with_their_due_dates() {
    // R-DR-21, R-DR-61, R-DR-72
    let all = rows("downlink-overview-window");
    assert_eq!(all.len(), 9);
    for (key, company, _, _, due) in super::WINDOW {
        let row = status_of(&all, company);
        let expected = (!due.is_empty()).then(|| day(due));
        if key != "W8" {
            assert_eq!(row.due, expected, "{key}");
        }
    }
    assert_eq!(status_of(&all, "Larkspur Rail").late_days, Some(1), "W1");
    assert_eq!(
        status_of(&all, "Quillon Bank").late_days,
        None,
        "W2 is due today"
    );
    assert_eq!(
        status_of(&all, "Ostrava Lamps").status,
        downlink::Status::WaitingOnId
    );
    assert_eq!(status_of(&all, "Netflix").status, downlink::Status::Closed);
    assert_eq!(
        status_of(&all, "Moss & Pike").status,
        downlink::Status::NotSent
    );
}

#[test]
fn the_ladder_and_ties_hold_their_candidates() {
    // R-DR-62
    let ladder = rows("downlink-overview-ladder");
    assert!(status_of(&ladder, "Larkspur Rail").late_days.is_some());
    assert_eq!(
        status_of(&ladder, "Quillon Bank").check_on,
        Some(day(TODAY))
    );
    assert_eq!(status_of(&ladder, "Hollin & Daughters").request, None);
    let ties = rows("downlink-overview-ties");
    assert_eq!(
        status_of(&ties, "Fjordlys").late_days,
        status_of(&ties, "Larkspur Rail").late_days
    );
    assert_eq!(
        status_of(&ties, "Quillon Bank").due,
        Some(day("2026-05-11"))
    );
}

#[test]
fn went_late_is_late_only_on_its_second_open() {
    // C-DR-109
    let (_dir, core) = build("downlink-overview-went-late");
    let ctx = core.context(DOWNLINK).unwrap();
    let first = &downlink::requests(&ctx, day(TODAY)).unwrap()[0];
    assert_eq!(first.late_days, None);
    let second = &downlink::requests(&ctx, day("2026-05-21")).unwrap()[0];
    assert_eq!(second.late_days, Some(1), "R-DR-37");
}
