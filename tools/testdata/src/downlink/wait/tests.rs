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
    // DR-11.1
    let larkspur = view("downlink-wait-larkspur-sent", "Larkspur Rail");
    assert_eq!(larkspur.sent_by, Some(downlink::SentBy::Form));
    assert!(larkspur.late_days.is_some());
    let asked = view("downlink-wait-proof-asked", "Bright Kettle");
    assert_eq!(asked.status, downlink::Status::WaitingOnId);
    assert_eq!(asked.deadline.unwrap().due, None, "paused");
    let pushback = view("downlink-wait-proof-pushback", "Bright Kettle");
    assert!(pushback.events[0].note.contains("DLCANARY-D25-201"));
    let wurm = view("downlink-wait-de-by-sent", "Bücherwurm");
    let fjord = view("downlink-wait-no-sent", "Fjordlys");
    assert_eq!(wurm.law.as_deref(), Some("GDPR"));
    assert_eq!(fjord.law.as_deref(), Some("GDPR"));
}
