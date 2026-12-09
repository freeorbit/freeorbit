//! Follow up's states of `follow-up/states.md`, from `downlink-gb-in-flight`
//! on today 2026-05-14. Each reminder and complaint is kept as the plugin
//! drafts it from the history, with a `DLCANARY-D28-` edit.

use freeorbit_core::{Core, CoreError};
use freeorbit_downlink as downlink;

use downlink::{EventKind, RightId, SentBy};

use crate::shared::companies::named;
use crate::shared::states::{closed_set_with, gb_in_flight, in_flight_with, InFlight};
use crate::shared::{
    add, ask, at, day, on_requests, record, request_of, sent, Persona, DOWNLINK, P_EU, P_UK, TODAY,
};
use crate::testkit::Scenario;

/// Downlink's follow up scenarios, each a state its test-data spec names.
pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "downlink-fu-reminded-day14",
            about: "From downlink-gb-in-flight: a reminder to Bright Kettle sent 30 Apr 2026, so today is day 14, and one to Quillon Bank naming its four missing items, sent 1 May, day 13.",
            states: &["downlink-fu-reminded-day14"],
            build: reminded_day14,
        },
        Scenario {
            name: "downlink-fu-complaint-sent",
            about: "From downlink-gb-in-flight: a complaint about Hollin & Daughters' refusal sent to the ICO on 6 May 2026, reference TEST-REG-0001.",
            states: &["downlink-fu-complaint-sent"],
            build: complaint_sent,
        },
        Scenario {
            name: "downlink-fu-erasure-answered",
            about: "From downlink-gb-in-flight: Fjordlys picked, an erasure sent by email on 1 Apr 2026 and answered in full on 12 May, not closed.",
            states: &["downlink-fu-erasure-answered"],
            build: erasure_answered,
        },
        Scenario {
            name: "downlink-fu-closed-full-note",
            about: "From downlink-gb-closed-set: Tamarind Outfitters answered in full on 1 Feb 2026, every item ticked, with a note carrying DLCANARY-D28-121; closed done 3 Feb, check 3 Aug, 81 days ahead.",
            states: &["downlink-fu-closed-full-note"],
            build: closed_full_note,
        },
        Scenario {
            name: "downlink-fu-de-by-part-reminded",
            about: "From downlink-wait-de-by-sent: Bücherwurm answered in part on 28 Apr 2026, three of six access items ticked; a reminder naming the three missing items and the due date, 20 May, sent on 30 Apr with an edit carrying DLCANARY-D28-122. Today is the 14th day after it, under the GDPR's 14.",
            states: &["downlink-fu-de-by-part-reminded"],
            build: de_by_part_reminded,
        },
        Scenario {
            name: "downlink-fu-pl-late",
            about: "As downlink-gb-in-flight, for the EU persona living in Poland under the GDPR: Bright Kettle late 34 days, its complaint to UODO, which takes complaints in Polish only (D-DR-080).",
            states: &["downlink-fu-pl-late"],
            build: pl_late,
        },
    ]
}

/// The EU persona, living in Poland, whose regulator takes complaints in Polish only (D-DR-080).
const P_PL: Persona = Persona {
    country: "PL",
    state: None,
    ..P_EU
};

/// The reminder or complaint the plugin drafts for a request, with an edit.
fn drafted_letter(core: &Core, id: u32, complaint: bool, edit: &str) -> Result<String, CoreError> {
    let follow = downlink::request(&core.context(DOWNLINK)?, id, day(TODAY))?.follow;
    let text = if complaint {
        follow.complaint
    } else {
        follow.reminder
    };
    Ok(format!("{text}\n{edit}"))
}

fn remind(core: &Core, name: &str, on: &'static str, edit: &str) -> Result<(), CoreError> {
    let id = request_of(core, name)?;
    let letter = drafted_letter(core, id, false, edit)?;
    record(core, id, at(EventKind::ReminderSent, on).letter(letter))
}

fn de_by_part_reminded(core: &Core) -> Result<(), CoreError> {
    crate::prepare::states::wurm_sent(core)?;
    let id = request_of(core, "Bücherwurm")?;
    record(
        core,
        id,
        at(EventKind::Answered, "2026-04-28").ticks(&[0, 1, 2]),
    )?;
    remind(core, "Bücherwurm", "2026-04-30", "DLCANARY-D28-122")?;
    on_requests(core)
}

fn pl_late(core: &Core) -> Result<(), CoreError> {
    in_flight_with(
        core,
        InFlight {
            persona: Some(&P_PL),
            ..InFlight::default()
        },
    )
}

fn reminded_day14(core: &Core) -> Result<(), CoreError> {
    gb_in_flight(core)?;
    remind(core, "Bright Kettle", "2026-04-30", "DLCANARY-D28-1")?;
    remind(core, "Quillon Bank", "2026-05-01", "DLCANARY-D28-2")?;
    on_requests(core)
}

pub(crate) fn complaint_sent(core: &Core) -> Result<(), CoreError> {
    gb_in_flight(core)?;
    let id = request_of(core, "Hollin & Daughters")?;
    let letter = drafted_letter(core, id, true, "DLCANARY-D28-3")?;
    let complaint = at(EventKind::ComplaintSent, "2026-05-06")
        .value("TEST-REG-0001")
        .letter(letter);
    record(core, id, complaint)?;
    on_requests(core)
}

fn erasure_answered(core: &Core) -> Result<(), CoreError> {
    gb_in_flight(core)?;
    let fjord = add(core, named("c-fjord"))?;
    let erasure = sent(&P_UK, "2026-04-01", SentBy::Email)
        .rights(&[RightId::Erasure])
        .mark(at(EventKind::Answered, "2026-05-12"));
    ask(core, fjord, erasure)?;
    on_requests(core)
}

fn closed_full_note(core: &Core) -> Result<(), CoreError> {
    closed_set_with(
        core,
        "SYNTHETIC: copy, purposes, and deletion confirmed DLCANARY-D28-121",
    )
}
