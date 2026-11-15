use freeorbit_downlink as downlink;

use crate::downlink::shared::{day, DOWNLINK, TODAY};
use crate::scenarios::build;

fn rows(name: &str) -> Vec<downlink::RequestRow> {
    let (_dir, core) = build(name);
    downlink::requests(&core.context(DOWNLINK).unwrap(), day(TODAY)).unwrap()
}

#[test]
fn every_overview_state_opens() {
    for scenario in super::all() {
        assert!(!rows(scenario.name).is_empty(), "{}", scenario.name);
    }
}

#[test]
fn went_late_is_late_only_on_its_second_open() {
    // DR-01.6
    let (_dir, core) = build("downlink-overview-went-late");
    let ctx = core.context(DOWNLINK).unwrap();
    let first = &downlink::requests(&ctx, day(TODAY)).unwrap()[0];
    assert_eq!(first.late_days, None);
    let second = &downlink::requests(&ctx, day("2026-05-21")).unwrap()[0];
    assert_eq!(second.late_days, Some(1));
}
