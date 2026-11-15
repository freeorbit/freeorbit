//! Records' states of `records/states.md`, on today 2026-05-14.
//! `downlink-rec-long-letters` holds Bright Kettle's 20,000-character letter
//! and two reminders of 8,000 each, the second sent by hand: 36,000 in all.

use freeorbit_core::{Core, CoreError};
use freeorbit_downlink as downlink;

use downlink::{Details, EventKind, RightId, SentBy};

use crate::downlink::shared::companies::named;
use crate::downlink::shared::sizes::{build_profile, Profile};
use crate::downlink::shared::states::{in_flight_with, InFlight};
use crate::downlink::shared::{
    add, ask, at, long_text, on_requests, record, request_of, sent, P_UK,
};
use crate::scenarios::Scenario;

/// Downlink's records scenarios, each a state its test-data spec names.
pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "downlink-rec-long-letters",
            about: "From downlink-gb-in-flight: Bright Kettle's letter as sent is 20,000 characters, with two reminders of 8,000 each, 36,000 in all.",
            states: &["downlink-rec-long-letters"],
            build: long_letters,
        },
        Scenario {
            name: "downlink-rec-remove-canaries",
            about: "From downlink-medium-mix: Quillon Bank holds an access answered in part and an erasure sent, with DLCANARY-D30-101 to -112 in its details, reference, letters, and notes.",
            states: &["downlink-rec-remove-canaries"],
            build: remove_canaries,
        },
    ]
}

fn long_letters(core: &Core) -> Result<(), CoreError> {
    in_flight_with(
        core,
        InFlight {
            bright_letter: Some(long_text("Dear Bright Kettle team, DLCANARY-D30-1", 20_000)),
            ..InFlight::default()
        },
    )?;
    let id = request_of(core, "Bright Kettle")?;
    let reminder = long_text("SYNTHETIC reminder. DLCANARY-D30-2", 8000);
    record(
        core,
        id,
        at(EventKind::ReminderSent, "2026-04-20").letter(reminder),
    )?;
    // More reminders go by hand (DR-12).
    let second = long_text("SYNTHETIC reminder. DLCANARY-D30-3", 8000);
    record(
        core,
        id,
        at(EventKind::ReminderSent, "2026-04-27").letter(second),
    )?;
    on_requests(core)
}

/// Where each `DLCANARY-D30-` canary sits, by field (R-DR-35).
pub const REMOVE_CANARIES: [(&str, &str); 12] = [
    ("101", "my name for Quillon Bank"),
    ("102", "my account for Quillon Bank"),
    ("103", "Quillon Bank's reference"),
    ("104", "the access letter as sent"),
    ("105", "the access acknowledgement's note"),
    ("106", "the access extension's note"),
    ("107", "the access part answer's note"),
    ("108", "the access reminder as sent"),
    ("109", "the access reminder's note"),
    ("110", "the erasure letter as sent"),
    ("111", "the erasure acknowledgement's note"),
    ("112", "the erasure extension's note"),
];

fn canary(n: u32) -> String {
    format!("DLCANARY-D30-{}", 100 + n)
}

fn remove_canaries(core: &Core) -> Result<(), CoreError> {
    use EventKind::*;
    build_profile(core, Profile::Medium)?;
    let quillon = add(core, named("c-quillon"))?;
    let mut access = sent(&P_UK, "2026-03-30", SentBy::Email)
        .added(canary(4))
        .mark(at(Acknowledged, "2026-04-01").note(canary(5)))
        .mark(
            at(Extended, "2026-04-10")
                .value("2026-05-30")
                .note(canary(6)),
        )
        .mark(at(Answered, "2026-04-28").ticks(&[0, 1]).note(canary(7)))
        .mark(
            at(ReminderSent, "2026-05-04")
                .letter(format!("SYNTHETIC reminder. {}", canary(8)))
                .note(canary(9)),
        );
    access.details = Some(Details {
        name: format!("Rhea Marlow {}", canary(1)),
        account: format!("rhea.marlow+{}@example.com", canary(2)),
        reference: format!("TEST-REF-{}", canary(3)),
    });
    ask(core, quillon, access)?;
    let mut erasure = sent(&P_UK, "2026-04-20", SentBy::Email)
        .rights(&[RightId::Erasure])
        .added(canary(10))
        .mark(at(Acknowledged, "2026-04-21").note(canary(11)))
        .mark(
            at(Extended, "2026-04-25")
                .value("2026-06-30")
                .note(canary(12)),
        );
    erasure.details = None;
    ask(core, quillon, erasure)?;
    on_requests(core)
}
