use freeorbit_downlink as downlink;

use crate::downlink::shared::{day, request_of, DOWNLINK, TODAY};
use crate::scenarios::build;

fn view(name: &str, company: &str) -> downlink::RequestView {
    let (_dir, core) = build(name);
    let id = request_of(&core, company).unwrap();
    downlink::request(&core.context(DOWNLINK).unwrap(), id, day(TODAY)).unwrap()
}

#[test]
fn every_wait_state_opens_where_its_row_says() {
    // C-DR-185
    let larkspur = view("downlink-wait-larkspur-sent", "Larkspur Rail");
    assert_eq!(larkspur.sent_by, Some(downlink::SentBy::Form));
    assert!(larkspur.late_days.is_some());
    let asked = view("downlink-wait-proof-asked", "Bright Kettle");
    assert_eq!(asked.status, downlink::Status::WaitingOnId);
    assert_eq!(asked.deadline.unwrap().due, None, "paused");
    let pushback = view("downlink-wait-proof-pushback", "Bright Kettle");
    assert!(pushback.events[0].note.contains("DLCANARY-D27-1"));
    let wurm = view("downlink-wait-de-by-sent", "Bücherwurm");
    let fjord = view("downlink-wait-no-sent", "Fjordlys");
    assert_eq!(wurm.law.as_deref(), Some("GDPR"));
    assert_eq!(fjord.law.as_deref(), Some("GDPR"));
}

#[test]
fn the_edge_days_record_both_readings_and_the_shipped_pick() {
    // R-DR-47, R-DR-48
    let jan = super::readings("2026-01-31");
    assert_eq!(jan["calendar_month"], "2026-02-28");
    let holiday = super::readings("2026-04-25");
    assert_eq!(holiday["calendar_month"], "2026-05-25");
    assert_eq!(
        holiday["next_working_day"], "2026-05-26",
        "the late May bank holiday"
    );
    let saturday = super::readings("2026-04-30");
    assert_eq!(saturday["calendar_month"], "2026-05-30");
    assert_eq!(saturday["shipped"]["GB"], "2026-06-01");
    let leap = super::readings("2028-02-29");
    assert_eq!(leap["calendar_month"], "2028-03-29");
    assert_eq!(super::fixtures().len(), 6);
}

#[test]
fn the_form_acked_and_past_limit_states_hold_their_dates() {
    // R-DR-21
    let acked = view("downlink-wait-form-acked", "Larkspur Rail");
    assert_eq!(acked.sent_by, Some(downlink::SentBy::Form));
    assert_eq!(
        acked.rights,
        [downlink::RightId::Access, downlink::RightId::Erasure]
    );
    assert_eq!(
        acked.deadline.as_ref().unwrap().due,
        Some(day("2026-05-28"))
    );
    assert_eq!(acked.status, downlink::Status::Acknowledged);
    let ack = &acked.events[0];
    assert_eq!(ack.value.as_deref(), Some("TEST-REF-LR-01"));
    assert!(ack.note.contains("DLCANARY-D26-21"));
    let past = view("downlink-wait-past-limit", "Larkspur Rail");
    let deadline = past.deadline.unwrap();
    assert_eq!(deadline.due, Some(day("2026-07-28")), "the law's limit");
    assert_eq!(deadline.claimed, Some(day("2026-08-28")));
}
