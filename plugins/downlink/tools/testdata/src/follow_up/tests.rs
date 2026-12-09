use freeorbit_downlink as downlink;

use crate::shared::{day, request_of, DOWNLINK, TODAY};
use crate::testkit::build;

fn view(core: &freeorbit_core::Core, company: &str) -> downlink::RequestView {
    let id = request_of(core, company).unwrap();
    downlink::request(&core.context(DOWNLINK).unwrap(), id, day(TODAY)).unwrap()
}

#[test]
fn every_follow_up_state_opens_with_its_letters() {
    // DR-12.4
    let (_dir, core) = build("downlink-fu-reminded-day14");
    let bright = view(&core, "Bright Kettle").follow;
    assert_eq!(bright.reminded_on, Some(day("2026-04-30")));
    // The UK waits 30 days after a reminder, so today is day 14 of 30 (D-DR-079).
    assert_eq!(
        bright.complain_from,
        Some(day("2026-05-30")),
        "day 14 of 30"
    );
    let quillon = view(&core, "Quillon Bank").follow;
    assert!(quillon.complain_from.unwrap() > day(TODAY), "day 13");
    // Under the GDPR the wait is 14 days, so today is the day (DR-12.4).
    let (_dir, core) = build("downlink-fu-de-by-part-reminded");
    let wurm = view(&core, "Bücherwurm");
    assert_eq!(wurm.status, downlink::Status::AnsweredInPart);
    assert_eq!(wurm.follow.complain_from, Some(day(TODAY)), "day 14 of 14");
    // A regulator that takes complaints in Polish only says so (DR-13.12).
    let (_dir, core) = build("downlink-fu-pl-late");
    let bright = view(&core, "Bright Kettle");
    assert_eq!(bright.law.as_deref(), Some("GDPR"));
    let regulator = bright.follow.regulator.expect("UODO");
    assert_eq!(regulator.complaint_language.as_deref(), Some("Polish"));
    assert!(bright.follow.complaint.contains("UODO"));
    let (_dir, core) = build("downlink-fu-complaint-sent");
    let hollin = view(&core, "Hollin & Daughters").follow;
    assert_eq!(hollin.complaint_reference.as_deref(), Some("TEST-REG-0001"));
    let (_dir, core) = build("downlink-fu-erasure-answered");
    let fjord = view(&core, "Fjordlys");
    assert_eq!(fjord.status, downlink::Status::AnsweredInFull);
    assert_eq!(downlink::default_check(day(TODAY)), day("2026-11-14"),);
}

#[test]
fn the_closed_full_note_state_quotes_tamarinds_answer() {
    let (_dir, core) = build("downlink-fu-closed-full-note");
    let tamarind = view(&core, "Tamarind Outfitters");
    assert_eq!(tamarind.status, downlink::Status::Closed);
    let answer = tamarind
        .events
        .iter()
        .find(|e| e.kind == downlink::EventKind::Answered)
        .unwrap();
    assert!(answer.note.contains("DLCANARY-D28-121"));
    let last = tamarind.last_answer.unwrap();
    assert_eq!(last.missing, 0, "every item ticked");
    let rows = downlink::requests(&core.context(DOWNLINK).unwrap(), day(TODAY)).unwrap();
    let check = |name: &str| {
        rows.iter()
            .find(|r| r.company.name == name)
            .unwrap()
            .check_on
    };
    assert_eq!(check("Tamarind Outfitters"), Some(day("2026-08-03")));
    assert_eq!(check("Netflix"), Some(day(TODAY)));
}
