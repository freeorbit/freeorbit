//! The journey states of `shared/states.md`, each for `p-uk` on today
//! 2026-05-14 unless its row says otherwise. `downlink-fresh` is in
//! `scenarios.rs`, as it was before 38f. Moss & Pike's part answer in
//! `downlink-gb-in-flight` is recorded on 2 May, then undone (DR-10).

use freeorbit_core::{Core, CoreError};
use freeorbit_downlink as downlink;

use downlink::{CloseOutcome, Details, EventKind, RightId, SentBy};

use super::companies::{named, MOSS};
use super::sizes::{build_profile, Profile};
use super::{
    add, ask, at, details, drafted, live_as, on_requests, sent, Ask, Persona, P_EEA, P_EU, P_OUT,
    P_UK,
};
use crate::testkit::Scenario;

/// Downlink's shared scenarios, each a state its test-data spec names.
pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "downlink-lives-gb",
            about: "Rhea Marlow (p-uk) lives in the United Kingdom, under UK GDPR and the ICO. No companies yet.",
            states: &["downlink-lives-gb"],
            build: lives_gb,
        },
        Scenario {
            name: "downlink-lives-de-by",
            about: "Małgorzata Kühn-Wiśniewska (p-eu) lives in Germany, Bavaria, under GDPR. No companies yet.",
            states: &["downlink-lives-de-by"],
            build: lives_de_by,
        },
        Scenario {
            name: "downlink-lives-no",
            about: "Ingrid Ødegård (p-eea) lives in Norway, under GDPR as an EEA country. No companies yet.",
            states: &["downlink-lives-no"],
            build: lives_no,
        },
        Scenario {
            name: "downlink-lives-ch",
            about: "Lukas Brändli (p-out) lives in Switzerland, which this version does not cover. No companies yet.",
            states: &["downlink-lives-ch"],
            build: lives_ch,
        },
        Scenario {
            name: "downlink-ch-hand-kept",
            about: "From downlink-lives-ch: Moss & Pike typed by hand, with one access request kept by hand and sent 20 Apr 2026, with no due date.",
            states: &["downlink-ch-hand-kept"],
            build: ch_hand_kept,
        },
        Scenario {
            name: "downlink-four-not-sent",
            about: "From downlink-lives-gb: Bright Kettle, Larkspur Rail, and Hollin & Daughters with the test list's contacts, and Moss & Pike typed by hand, each Not sent.",
            states: &["downlink-four-not-sent"],
            build: four_not_sent,
        },
        Scenario {
            name: "downlink-one-sent-gb",
            about: "From downlink-four-not-sent: an access request to Bright Kettle sent by email on 20 Apr 2026, due 20 May 2026, its letter as sent carrying DLCANARY-SH-1.",
            states: &["downlink-one-sent-gb"],
            build: one_sent_gb,
        },
        Scenario {
            name: "downlink-small-mix",
            about: "The small profile for p-uk from seed 4417: 12 companies, 16 requests, about 60 events, spread by status, late, kind, and channel.",
            states: &["downlink-small-mix"],
            build: |core| build_profile(core, Profile::Small),
        },
        Scenario {
            name: "downlink-medium-mix",
            about: "The medium profile for p-uk from seed 4417: 60 companies, a quarter from Uplink, 90 requests, about 450 events.",
            states: &["downlink-medium-mix"],
            build: |core| build_profile(core, Profile::Medium),
        },
        Scenario {
            name: "downlink-large-mix",
            about: "The large profile for p-uk from seed 4417: 500 companies, 1,200 requests, about 10,000 events, letters up to 20,000 characters.",
            states: &["downlink-large-mix"],
            build: |core| build_profile(core, Profile::Large),
        },
        Scenario {
            name: "downlink-gb-in-flight",
            about: "From downlink-four-not-sent with Quillon Bank: Bright Kettle late, Larkspur Rail extended to 2 Jun, Hollin & Daughters refused, Quillon Bank answered in part and late, Moss & Pike's objection acknowledged.",
            states: &["downlink-gb-in-flight"],
            build: gb_in_flight,
        },
        Scenario {
            name: "downlink-gb-closed-set",
            about: "From downlink-gb-in-flight: Netflix's erasure closed done with its check due today, Tamarind Outfitters closed done with a check on 3 Aug, and Ostrava Lamps given up while sent.",
            states: &["downlink-gb-closed-set"],
            build: gb_closed_set,
        },
        Scenario {
            name: "downlink-ch-hand-kept-empty",
            about: "From downlink-lives-ch: Moss & Pike typed by hand, with one access request kept by hand, not sent, no due date, and Lukas's details blank. Its letter is empty until 38h builds the plain letter.",
            states: &["downlink-ch-hand-kept-empty"],
            build: ch_hand_kept_empty,
        },
    ]
}

pub(crate) fn lives_gb(core: &Core) -> Result<(), CoreError> {
    live_as(core, &P_UK)
}

pub(crate) fn lives_de_by(core: &Core) -> Result<(), CoreError> {
    live_as(core, &P_EU)
}

pub(crate) fn lives_no(core: &Core) -> Result<(), CoreError> {
    live_as(core, &P_EEA)
}

fn lives_ch(core: &Core) -> Result<(), CoreError> {
    live_as(core, &P_OUT)
}

/// A request kept by hand needs words of my own, as it has no template.
pub(crate) fn ch_hand_kept(core: &Core) -> Result<(), CoreError> {
    lives_ch(core)?;
    let moss = add(core, &MOSS)?;
    let mut request = sent(&P_OUT, "2026-04-20", SentBy::Email);
    request.letter = Some(
        "Dear Moss & Pike,\n\nPlease send me a copy of the personal data you hold about me.\n\nLukas Brändli\nlukas.braendli@example.com".into(),
    );
    ask(core, moss, request)?;
    on_requests(core)
}

/// The plain letter (DR-07) comes in 38h; until then the letter is empty.
fn ch_hand_kept_empty(core: &Core) -> Result<(), CoreError> {
    lives_ch(core)?;
    let moss = add(core, &MOSS)?;
    let request = Ask {
        details: None,
        ..drafted(&P_OUT)
    };
    ask(core, moss, request)?;
    on_requests(core)
}

pub(crate) fn four_not_sent(core: &Core) -> Result<(), CoreError> {
    four_not_sent_as(core, &P_UK)
}

/// `downlink-four-not-sent` for a persona living where they do.
pub(crate) fn four_not_sent_as(core: &Core, persona: &Persona) -> Result<(), CoreError> {
    live_as(core, persona)?;
    for key in ["c-bright", "c-larkspur", "c-hollin"] {
        add(core, named(key))?;
    }
    add(core, &MOSS)?;
    Ok(())
}

/// Rhea's details as she keeps them for Bright Kettle (DS-DR-23).
pub(crate) fn bright_details() -> Details {
    Details {
        name: P_UK.name.into(),
        account: P_UK.shop_email.unwrap_or_default().into(),
        reference: P_UK.reference.into(),
    }
}

pub(crate) fn one_sent_gb(core: &Core) -> Result<(), CoreError> {
    four_not_sent(core)?;
    let bright = super::company_id(core, "Bright Kettle")?;
    let mut request = sent(&P_UK, "2026-04-20", SentBy::Email).added("DLCANARY-SH-1");
    request.details = Some(bright_details());
    ask(core, bright, request)?;
    on_requests(core)
}

/// What a state built on `downlink-gb-in-flight` changes in it.
#[derive(Default)]
pub(crate) struct InFlight {
    /// Bright Kettle's letter as sent in place of the template and its canary.
    pub bright_letter: Option<String>,
    /// Quillon Bank's details in place of Rhea's.
    pub quillon_details: Option<Details>,
    /// Who lives where and sends every request, in place of Rhea in the UK.
    pub persona: Option<&'static Persona>,
}

pub(crate) fn gb_in_flight(core: &Core) -> Result<(), CoreError> {
    in_flight_with(core, InFlight::default())
}

/// `downlink-gb-in-flight`, with one note canary per request, SH-11 to SH-15.
pub(crate) fn in_flight_with(core: &Core, change: InFlight) -> Result<(), CoreError> {
    use EventKind::*;
    let persona = change.persona.unwrap_or(&P_UK);
    four_not_sent_as(core, persona)?;
    let id = |name: &str| super::company_id(core, name);
    let quillon = add(core, named("c-quillon"))?;
    let mut bright = sent(persona, "2026-03-10", SentBy::Email);
    match change.bright_letter {
        Some(letter) => bright.letter = Some(letter),
        None => bright = bright.added("DLCANARY-SH-11"),
    }
    ask(core, id("Bright Kettle")?, bright)?;
    let larkspur = sent(persona, "2026-03-02", SentBy::Form).mark(
        at(Extended, "2026-03-20")
            .value("2026-06-02")
            .note("They need more time. DLCANARY-SH-12"),
    );
    ask(core, id("Larkspur Rail")?, larkspur)?;
    let mut hollin = sent(persona, "2026-04-01", SentBy::Post)
        .rights(&[RightId::Erasure])
        .mark(
            at(Refused, "2026-04-30")
                .value("SYNTHETIC: they say they must keep everything")
                .note("DLCANARY-SH-13"),
        );
    hollin.received = Some("2026-04-06");
    ask(core, id("Hollin & Daughters")?, hollin)?;
    let mut quillon_ask = sent(persona, "2026-03-30", SentBy::Email).mark(
        at(Answered, "2026-04-28")
            .ticks(&[0, 1])
            .note("A copy and the purposes came. DLCANARY-SH-14"),
    );
    quillon_ask.details = Some(change.quillon_details.unwrap_or_else(|| Details {
        reference: "TEST-REF-QB-01".into(),
        ..details(persona)
    }));
    ask(core, quillon, quillon_ask)?;
    let moss = sent(persona, "2026-04-20", SentBy::Email)
        .rights(&[RightId::Objection])
        .mark(at(Acknowledged, "2026-04-22").note("DLCANARY-SH-15"))
        .mark(at(Answered, "2026-05-02").ticks(&[0]));
    ask(core, id(MOSS.name)?, moss)?;
    // The part answer is taken back, so it reads acknowledged, and the
    // history shows the undo (DR-10, DR-10.9).
    let ctx = core.context(downlink::ID)?;
    let moss_id = super::request_of(core, MOSS.name)?;
    downlink::undo(&ctx, moss_id, "2026-05-02".parse().expect("a day"))?;
    on_requests(core)
}

pub(crate) fn gb_closed_set(core: &Core) -> Result<(), CoreError> {
    closed_set_with(core, "")
}

/// `downlink-gb-closed-set`, with a note on Tamarind Outfitters' full answer.
pub(crate) fn closed_set_with(core: &Core, tamarind_note: &str) -> Result<(), CoreError> {
    use EventKind::*;
    gb_in_flight(core)?;
    let netflix = add(core, named("c-netflix"))?;
    let erasure = sent(&P_UK, "2025-10-01", SentBy::Email)
        .rights(&[RightId::Erasure])
        .mark(at(Answered, "2025-10-20"))
        .close(
            CloseOutcome::Done,
            "2025-11-14",
            "DLCANARY-SH-16",
            Some("2026-05-14"),
        );
    ask(core, netflix, erasure)?;
    let tamarind = add(core, named("c-tamarind"))?;
    let both = sent(&P_UK, "2026-01-05", SentBy::Email)
        .rights(&[RightId::Access, RightId::Erasure])
        .mark(at(Answered, "2026-02-01").note(tamarind_note))
        .close(
            CloseOutcome::Done,
            "2026-02-03",
            "DLCANARY-SH-17",
            Some("2026-08-03"),
        );
    ask(core, tamarind, both)?;
    let ostrava = add(core, named("c-ostrava"))?;
    let objection = sent(&P_UK, "2026-01-12", SentBy::Email)
        .rights(&[RightId::Objection])
        .close(CloseOutcome::GivenUp, "2026-03-01", "DLCANARY-SH-18", None);
    ask(core, ostrava, objection)?;
    on_requests(core)
}
