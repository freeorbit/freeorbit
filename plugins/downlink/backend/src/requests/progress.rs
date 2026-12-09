//! What happened to a sent request, and the deadline that follows from it
//! (DR-09 to DR-11). Each thing the company did is an event with its date.
//! The status and the due date are worked out from the events every time,
//! so they never disagree with the history.

use serde::{Deserialize, Serialize};
use specta::Type;

use super::SentBy;
use crate::dates::{due_date, Date};
use crate::laws::{IdRule, Law};

/// Something the company did, or the user did in reply, after the letter went (DR-10, DR-11).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum EventKind {
    Acknowledged,
    IdAsked,
    ProofSent,
    IdReplySent,
    Extended,
    Answered,
    Refused,
    /// The user sent a reminder (DR-12). It does not move the due date.
    ReminderSent,
    /// The user sent a complaint to the regulator, with its reference (DR-13).
    ComplaintSent,
    /// The regulator answered the complaint (DR-13).
    RegulatorReplied,
    /// Closed as done or given up, the outcome in `value` (DR-14).
    Closed,
    /// Opened again; the request goes back to the status it had (DR-14).
    Reopened,
    /// The user took back the event whose id is in `value`; `letter` holds its
    /// kind, so the history can say what was undone (DR-10). The undone
    /// event is left out wherever events are read.
    Undone,
}

impl EventKind {
    pub(super) fn as_str(self) -> &'static str {
        match self {
            EventKind::Acknowledged => "acknowledged",
            EventKind::IdAsked => "id-asked",
            EventKind::ProofSent => "proof-sent",
            EventKind::IdReplySent => "id-reply-sent",
            EventKind::Extended => "extended",
            EventKind::Answered => "answered",
            EventKind::Refused => "refused",
            EventKind::ReminderSent => "reminder-sent",
            EventKind::ComplaintSent => "complaint-sent",
            EventKind::RegulatorReplied => "regulator-replied",
            EventKind::Closed => "closed",
            EventKind::Reopened => "reopened",
            EventKind::Undone => "undone",
        }
    }

    /// Every kind, the one list `parse` reads from (TEST-033).
    pub(super) const ALL: [EventKind; 13] = [
        EventKind::Acknowledged,
        EventKind::IdAsked,
        EventKind::ProofSent,
        EventKind::IdReplySent,
        EventKind::Extended,
        EventKind::Answered,
        EventKind::Refused,
        EventKind::ReminderSent,
        EventKind::ComplaintSent,
        EventKind::RegulatorReplied,
        EventKind::Closed,
        EventKind::Reopened,
        EventKind::Undone,
    ];

    pub(super) fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.as_str() == text)
    }
}

/// One event, as stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    pub id: u32,
    pub kind: EventKind,
    pub on: Date,
    pub note: String,
    /// The reference for Acknowledged or ComplaintSent, the company's date for
    /// Extended, the ticks for Answered (their numbers, comma-separated), the
    /// reason for Refused, or `done` or `given-up` for Closed.
    pub value: Option<String>,
    /// The letter as sent, for ReminderSent and ComplaintSent (DR-13 lists these copies).
    pub letter: Option<String>,
}

/// Where a request stands, worked out from its events (DR-10). Late is never stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum Status {
    NotSent,
    Sent,
    Acknowledged,
    WaitingOnId,
    Extended,
    AnsweredInFull,
    AnsweredInPart,
    Refused,
    /// Closed as done or given up (DR-14). It leaves the open counts and the late list.
    Closed,
}

/// When an answer is due, and whether the clock is running (DR-09, DR-11).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Deadline {
    /// The day the company got it: the user's date, or the rule's.
    pub received: Date,
    /// For post with no arrival day entered, the received day is a guess.
    pub received_is_guess: bool,
    /// The due date when the letter went, before anything the company did.
    pub first_due: Date,
    /// None while the clock is paused for proof of identity.
    pub due: Option<Date>,
    /// The latest due date the law allows from the current start.
    pub cap: Date,
    /// The date the company gave when it claimed more time, kept even past the cap.
    pub claimed: Option<Date>,
}

/// The day something sent on `sent` reaches the company: by post the law's
/// guess of `post_days` later, else the same day. The letter, the Wait step,
/// and proof of who I am all count from it (D-DR-074, D-DR-075).
pub(super) fn arrives(law: &Law, sent: Date, by: SentBy) -> Date {
    match by {
        SentBy::Post => sent.add_days(i64::from(law.rule.post_days)),
        SentBy::Email | SentBy::Form => sent,
    }
}

/// The day the company got a letter: the day the user gave, or the law's rule.
pub(super) fn received(law: &Law, sent: Date, by: SentBy, entered: Option<Date>) -> (Date, bool) {
    match entered {
        Some(day) => (day, false),
        None => (arrives(law, sent, by), by == SentBy::Post),
    }
}

/// The deadline after every event, in date order (DR-09 to DR-11).
pub(super) fn deadline(
    law: &Law,
    sent: Date,
    by: SentBy,
    entered: Option<Date>,
    events: &[Event],
) -> Deadline {
    let (received, guess) = received(law, sent, by, entered);
    let months = law.rule.months;
    let longest = months + law.rule.extension_months;
    let first_due = due_date(received, months);
    // The month's end and the law's limit before any weekend move: a pause
    // lengthens the period, and only its last day moves (D-DR-086).
    let mut end = received.add_months(months);
    let mut limit = received.add_months(longest);
    let mut claimed = None;
    // Days a pause has added since the company claimed more time, so the claim moves with them.
    let mut claim_shift = 0;
    let mut asked: Option<Date> = None;
    let mut due = Some(first_due);
    for event in ordered(events) {
        match event.kind {
            EventKind::IdAsked => {
                // A second ask while paused keeps the first ask's day.
                asked.get_or_insert(event.on);
                due = None;
            }
            EventKind::ProofSent => {
                // The proof counts from the day it reaches them: for post, the
                // law's guess, as for the letter (D-DR-074).
                let arrived = arrives(law, event.on, by);
                match law.rule.id_rule {
                    // A new period from its arrival, and a time claimed before it is dropped.
                    IdRule::Restart => {
                        end = arrived.add_months(months);
                        limit = arrived.add_months(longest);
                        claimed = None;
                        claim_shift = 0;
                    }
                    // The days from the ask to the arrival are added, and the days left resume.
                    IdRule::Pause => {
                        let paused = asked.map_or(0, |day| day.days_until(arrived).max(0));
                        end = end.add_days(paused);
                        limit = limit.add_days(paused);
                        claim_shift += paused;
                    }
                }
                asked = None;
                due = Some(running_due(end, limit, claimed, claim_shift));
            }
            EventKind::Extended => {
                let date = event
                    .value
                    .as_deref()
                    .and_then(|text| text.parse::<Date>().ok());
                claimed = date;
                claim_shift = 0;
                if date.is_some() {
                    due = Some(running_due(end, limit, claimed, claim_shift));
                }
            }
            _ => {}
        }
    }
    let cap = limit.off_weekend();
    Deadline {
        received,
        received_is_guess: guess && entered.is_none(),
        first_due,
        due,
        cap,
        claimed,
    }
}

/// The due date while the clock runs: the company's claimed date, moved on by
/// any pause since and held to the law's limit, or else the month's end, moved off a weekend.
fn running_due(end: Date, limit: Date, claimed: Option<Date>, claim_shift: i64) -> Date {
    match claimed {
        Some(date) => date.add_days(claim_shift).min(limit.off_weekend()),
        None => end.off_weekend(),
    }
}

/// Events sorted by date, keeping the order they were entered on one day.
pub(super) fn ordered(events: &[Event]) -> Vec<&Event> {
    let mut sorted: Vec<&Event> = events.iter().collect();
    sorted.sort_by_key(|event| (event.on, event.id));
    sorted
}

/// The ticks of an answer: which of the full answer's items came.
pub(super) fn ticks(value: Option<&str>) -> Vec<u32> {
    value
        .unwrap_or_default()
        .split(',')
        .filter_map(|tick| tick.trim().parse().ok())
        .collect()
}

/// The ticks of an answer that name one of the `items` things a full answer has.
pub(super) fn came(value: Option<&str>, items: usize) -> Vec<u32> {
    ticks(value)
        .into_iter()
        .filter(|tick| (*tick as usize) < items)
        .collect()
}

/// Whether an answer brought every one of the `items` things. With no list,
/// as for a request kept by hand, any answer is full (UI-009).
pub(super) fn answered_in_full(value: Option<&str>, items: usize) -> bool {
    came(value, items).len() >= items
}

/// Where the request stands after its events. `items` is how many things a full answer has.
pub(super) fn status(sent: bool, events: &[Event], items: usize) -> Status {
    if !sent {
        return Status::NotSent;
    }
    let mut status = Status::Sent;
    let mut before_id = Status::Sent;
    let mut before_close = Status::Sent;
    for event in ordered(events) {
        status = match event.kind {
            EventKind::Acknowledged => Status::Acknowledged,
            EventKind::IdAsked => {
                // A second ask while paused keeps the status from before the first (DS-DR-9 T16).
                if status != Status::WaitingOnId {
                    before_id = status;
                }
                Status::WaitingOnId
            }
            EventKind::ProofSent => before_id,
            EventKind::IdReplySent => status,
            EventKind::Extended => Status::Extended,
            EventKind::Answered => {
                if answered_in_full(event.value.as_deref(), items) {
                    Status::AnsweredInFull
                } else {
                    Status::AnsweredInPart
                }
            }
            EventKind::Refused => Status::Refused,
            EventKind::ReminderSent
            | EventKind::ComplaintSent
            | EventKind::RegulatorReplied
            | EventKind::Undone => status,
            EventKind::Closed => {
                before_close = status;
                Status::Closed
            }
            EventKind::Reopened => before_close,
        };
    }
    status
}

/// Whether the company has not answered at all yet. `days_late` also counts
/// an answer in part past its due date as late (DS-DR-12 O3, MOD-077).
pub(super) fn owes_answer(status: Status) -> bool {
    matches!(
        status,
        Status::Sent | Status::Acknowledged | Status::Extended
    )
}

/// Days late on `today`, or None when it is not late (DR-01, DR-09). An
/// answer in part still owes the rest, so it is late past the due date (DS-DR-12 O3).
pub(super) fn days_late(status: Status, deadline: Option<&Deadline>, today: Date) -> Option<i32> {
    let due = deadline?.due?;
    let late = i32::try_from(due.days_until(today)).unwrap_or(i32::MAX);
    let owes = owes_answer(status) || status == Status::AnsweredInPart;
    (owes && late > 0).then_some(late)
}

#[cfg(test)]
mod tests {
    // TEST-033: every kind is in ALL and reads back from its stored name. A new
    // kind fails to compile here until it has an index, and then fails the
    // length check until ALL holds it.
    #[test]
    fn every_event_kind_reads_back_from_its_stored_name() {
        fn index(kind: EventKind) -> usize {
            match kind {
                EventKind::Acknowledged => 0,
                EventKind::IdAsked => 1,
                EventKind::ProofSent => 2,
                EventKind::IdReplySent => 3,
                EventKind::Extended => 4,
                EventKind::Answered => 5,
                EventKind::Refused => 6,
                EventKind::ReminderSent => 7,
                EventKind::ComplaintSent => 8,
                EventKind::RegulatorReplied => 9,
                EventKind::Closed => 10,
                EventKind::Reopened => 11,
                EventKind::Undone => 12,
            }
        }
        assert_eq!(EventKind::ALL.len(), index(EventKind::Undone) + 1);
        for (at, kind) in EventKind::ALL.into_iter().enumerate() {
            assert_eq!(index(kind), at);
            assert_eq!(EventKind::parse(kind.as_str()), Some(kind));
        }
    }

    use super::*;
    use crate::laws::shipped;
    use crate::test_support::day;

    fn law() -> &'static Law {
        shipped().law("gdpr").unwrap()
    }

    fn event(id: u32, kind: EventKind, on: &str, value: Option<&str>) -> Event {
        Event {
            id,
            kind,
            on: day(on),
            note: String::new(),
            value: value.map(str::to_owned),
            letter: None,
        }
    }

    fn uk() -> &'static Law {
        shipped().law("uk-gdpr").unwrap()
    }

    #[test]
    fn a_request_for_proof_pauses_the_clock_and_proof_resumes_it() {
        // DR-11.1, DR-11.3, DR-11.8 (D-DR-074)
        // R2 and R3: sent 2 Mar, ID asked 9 Mar, proof sent 20 Mar.
        let asked = [event(1, EventKind::IdAsked, "2026-03-09", None)];
        let paused = deadline(law(), day("2026-03-02"), SentBy::Email, None, &asked);
        assert_eq!(paused.due, None);
        assert_eq!(status(true, &asked, 6), Status::WaitingOnId);
        assert_eq!(
            days_late(Status::WaitingOnId, Some(&paused), day("2026-05-14")),
            None
        );
        let proved = [
            asked[0].clone(),
            event(2, EventKind::ProofSent, "2026-03-20", None),
        ];
        // GDPR: due 2 Apr, plus the 11 days from the ask to the proof.
        let resumed = deadline(law(), day("2026-03-02"), SentBy::Email, None, &proved);
        assert_eq!(resumed.due, Some(day("2026-04-13")));
        // The limit, 2 Jun plus 11 days, is Saturday 13 Jun, moved to Monday.
        assert_eq!(resumed.cap, day("2026-06-15"));
        assert_eq!(status(true, &proved, 6), Status::Sent);
        assert_eq!(
            days_late(Status::Sent, Some(&resumed), day("2026-05-14")),
            Some(31)
        );
        // UK GDPR: a new month from the day the proof arrived.
        let restarted = deadline(uk(), day("2026-03-02"), SentBy::Email, None, &proved);
        assert_eq!(restarted.due, Some(day("2026-04-20")));
        assert_eq!(
            days_late(Status::Sent, Some(&restarted), day("2026-05-14")),
            Some(24)
        );
        // T16: a second ask while paused keeps it paused, counts from the first
        // ask, and proof goes back to Sent.
        let twice = [
            asked[0].clone(),
            event(2, EventKind::IdAsked, "2026-03-12", None),
            event(3, EventKind::ProofSent, "2026-03-20", None),
        ];
        assert_eq!(status(true, &twice[..2], 6), Status::WaitingOnId);
        assert_eq!(status(true, &twice, 6), Status::Sent);
        let twice_due = deadline(law(), day("2026-03-02"), SentBy::Email, None, &twice);
        assert_eq!(twice_due.due, Some(day("2026-04-13")));
    }

    #[test]
    fn proof_by_post_counts_from_its_guessed_arrival() {
        // DR-11.3: proof posted 20 Mar arrives 23 Mar by the law's three days.
        let proved = [
            event(1, EventKind::IdAsked, "2026-03-09", None),
            event(2, EventKind::ProofSent, "2026-03-20", None),
        ];
        // Sent 2 Mar by post, so got 5 Mar and due 7 Apr (a Sunday 5 Apr, moved).
        let gdpr = deadline(law(), day("2026-03-02"), SentBy::Post, None, &proved);
        // 5 Apr plus the 14 days from 9 Mar to 23 Mar is Sunday 19 Apr, moved to Monday.
        assert_eq!(gdpr.due, Some(day("2026-04-20")));
        let uk = deadline(uk(), day("2026-03-02"), SentBy::Post, None, &proved);
        // 23 Apr, a new month from 23 Mar.
        assert_eq!(uk.due, Some(day("2026-04-23")));
    }

    #[test]
    fn a_pause_adds_its_days_before_the_weekend_move_and_moves_a_claim() {
        // DR-11.8, D-DR-086, d25-proof-resume: sent 16 Apr, due Saturday 16 May,
        // shown Monday 18 May; more time claimed to Saturday 13 Jun; ID asked 27 Apr.
        let events = [
            event(1, EventKind::Extended, "2026-04-24", Some("2026-06-13")),
            event(2, EventKind::IdAsked, "2026-04-27", None),
            event(3, EventKind::ProofSent, "2026-05-03", None),
        ];
        let before = deadline(law(), day("2026-04-16"), SentBy::Email, None, &events[..1]);
        assert_eq!(before.first_due, day("2026-05-18"));
        assert_eq!(before.due, Some(day("2026-06-13")));
        let after = deadline(law(), day("2026-04-16"), SentBy::Email, None, &events);
        // The claim moves six days with the pause, to Friday 19 Jun, not 22 Jun.
        assert_eq!(after.due, Some(day("2026-06-19")));
        assert_eq!(after.claimed, Some(day("2026-06-13")));
        // The law's limit, 16 Jul, also moves six days, to 22 Jul.
        assert_eq!(after.cap, day("2026-07-22"));
        assert_eq!(status(true, &events, 6), Status::Extended);
        // Under the UK GDPR, proof drops the claim and starts a new month from 3 May.
        let uk = deadline(uk(), day("2026-04-16"), SentBy::Email, None, &events);
        assert_eq!(uk.due, Some(day("2026-06-03")));
        assert_eq!(uk.claimed, None);
    }

    #[test]
    fn an_extension_moves_the_due_date_only_as_far_as_the_law_allows() {
        // DR-09.4, DR-09.8
        // R4 and R5: sent 16 Mar, three months at most is 16 Jun.
        let within = [event(
            1,
            EventKind::Extended,
            "2026-04-01",
            Some("2026-06-12"),
        )];
        let at = deadline(law(), day("2026-03-16"), SentBy::Email, None, &within);
        assert_eq!(at.due, Some(day("2026-06-12")));
        let past = [event(
            1,
            EventKind::Extended,
            "2026-04-01",
            Some("2026-07-31"),
        )];
        let capped = deadline(law(), day("2026-03-16"), SentBy::Email, None, &past);
        assert_eq!(capped.due, Some(day("2026-06-16")));
        assert_eq!(capped.claimed, Some(day("2026-07-31")));
        assert_eq!(status(true, &past, 6), Status::Extended);
    }

    #[test]
    fn an_answer_with_every_tick_is_full_and_one_missing_is_in_part() {
        // DR-10.4, DR-10.10
        let full = [event(
            1,
            EventKind::Answered,
            "2026-05-02",
            Some("0,1,2,3,4,5"),
        )];
        assert_eq!(status(true, &full, 6), Status::AnsweredInFull);
        let part = [event(1, EventKind::Answered, "2026-04-30", Some("0,1"))];
        assert_eq!(status(true, &part, 6), Status::AnsweredInPart);
        assert_eq!(
            days_late(Status::AnsweredInPart, None, day("2026-05-14")),
            None
        );
        // E2E-004: an answer in part past the due date is late (DS-DR-12 O3).
        let line = deadline(law(), day("2026-04-01"), SentBy::Email, None, &part);
        assert_eq!(
            days_late(Status::AnsweredInPart, Some(&line), day("2026-05-14")),
            Some(13)
        );
        assert_eq!(
            days_late(Status::AnsweredInFull, Some(&line), day("2026-05-14")),
            None
        );
        // A tick past the list does not count towards a full answer.
        let stray = [event(1, EventKind::Answered, "2026-04-30", Some("0,1,9"))];
        assert_eq!(came(stray[0].value.as_deref(), 6), vec![0, 1]);
        assert_eq!(status(true, &stray, 6), Status::AnsweredInPart);
    }

    #[test]
    fn an_answer_to_a_request_kept_by_hand_is_full() {
        // UI-009: no law, so no list of things, and no ticks to give.
        let answered = [event(1, EventKind::Answered, "2026-04-30", Some(""))];
        assert_eq!(status(true, &answered, 0), Status::AnsweredInFull);
    }

    #[test]
    fn a_reply_that_proof_asks_too_much_leaves_the_clock_paused() {
        // DR-11.4
        // R9: the reply goes, and the request still waits on the user's ID.
        let events = [
            event(1, EventKind::IdAsked, "2026-03-09", None),
            event(2, EventKind::IdReplySent, "2026-03-12", None),
        ];
        assert_eq!(status(true, &events, 6), Status::WaitingOnId);
        assert_eq!(
            deadline(law(), day("2026-03-02"), SentBy::Email, None, &events).due,
            None
        );
    }

    #[test]
    fn a_closed_request_is_closed_and_reopening_restores_its_status() {
        // DR-12.3
        // K7: answered in part, closed, then reopened.
        let events = [
            event(1, EventKind::Answered, "2026-04-30", Some("0,1")),
            event(2, EventKind::Closed, "2026-05-01", Some("done")),
        ];
        assert_eq!(status(true, &events, 6), Status::Closed);
        assert!(!owes_answer(Status::Closed));
        let reopened = [
            events[0].clone(),
            events[1].clone(),
            event(3, EventKind::Reopened, "2026-05-02", None),
        ];
        assert_eq!(status(true, &reopened, 6), Status::AnsweredInPart);
        // A reminder keeps the status and does not move the due date (DR-12).
        let reminded = [event(1, EventKind::ReminderSent, "2026-04-27", None)];
        assert_eq!(status(true, &reminded, 6), Status::Sent);
        assert_eq!(
            deadline(law(), day("2026-03-30"), SentBy::Email, None, &reminded).due,
            Some(day("2026-04-30"))
        );
    }

    #[test]
    fn the_received_day_is_the_users_or_the_rules_and_events_go_in_date_order() {
        // DR-09.2
        let entered = deadline(
            law(),
            day("2026-06-01"),
            SentBy::Post,
            Some(day("2026-06-04")),
            &[],
        );
        assert!(!entered.received_is_guess);
        assert_eq!(
            entered.due,
            Some(day("2026-07-06")),
            "4 Jul 2026 is a Saturday"
        );
        let guessed = deadline(law(), day("2026-06-01"), SentBy::Post, None, &[]);
        assert!(guessed.received_is_guess);
        // Entered out of order, acknowledged after answered, still reads in date order.
        let events = [
            event(1, EventKind::Answered, "2026-05-02", Some("0,1,2,3,4,5")),
            event(2, EventKind::Acknowledged, "2026-04-09", None),
        ];
        assert_eq!(status(true, &events, 6), Status::AnsweredInFull);
        assert_eq!(status(false, &events, 6), Status::NotSent);
    }
}
