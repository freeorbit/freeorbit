use freeorbit_downlink as downlink;

use crate::shared::{day, request_of, DOWNLINK, TODAY};
use crate::testkit::build;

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

#[test]
fn proof_resumes_or_restarts_by_the_law_and_undo_brings_the_pause_back() {
    // DR-11.3, DR-11.8, DR-11.10: d25-proof-resume and d25-proof-undo.
    use crate::shared::{at, record};
    use downlink::{EventKind, Status};
    for (state, company, proof, due, claimed) in [
        // GDPR: the claim, Saturday 13 Jun, moves six days to 19 Jun.
        (
            "downlink-wait-de-by-weekend-asked",
            "Bücherwurm",
            "2026-05-03",
            "2026-06-19",
            Some("2026-06-13"),
        ),
        // UK GDPR: a new month from 14 May, Sunday 14 Jun, moved to Monday; the claim is dropped.
        (
            "downlink-wait-uk-extended-asked",
            "Larkspur Rail",
            "2026-05-14",
            "2026-06-15",
            None,
        ),
    ] {
        let (_dir, core) = build(state);
        let ctx = core.context(DOWNLINK).unwrap();
        let id = request_of(&core, company).unwrap();
        assert_eq!(
            downlink::proof_preview(&ctx, id, day(proof)).unwrap(),
            Some(day(due)),
            "{state}"
        );
        record(&core, id, at(EventKind::ProofSent, proof)).unwrap();
        let view = downlink::request(&ctx, id, day(TODAY)).unwrap();
        assert_eq!(view.status, Status::Extended, "{state}");
        let line = view.deadline.unwrap();
        assert_eq!(line.due, Some(day(due)), "{state}");
        assert_eq!(line.claimed, claimed.map(day), "{state}");
        let undone = downlink::undo(&ctx, id, day(TODAY)).unwrap();
        assert_eq!(undone.status, Status::WaitingOnId, "{state}");
        let line = undone.deadline.unwrap();
        assert_eq!(line.due, None, "{state} paused again");
        assert!(line.claimed.is_some(), "{state} keeps the company's claim");
    }
}

#[test]
fn a_letter_sent_by_post_has_a_guessed_arrival() {
    // DR-09.2: sent 20 Apr by post, so it should have arrived 23 Apr.
    let hollin = view("downlink-wait-post-sent", "Hollin & Daughters");
    let line = hollin.deadline.unwrap();
    assert!(line.received_is_guess);
    assert_eq!(line.received, day("2026-04-23"));
}
