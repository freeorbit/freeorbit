//! Wait's states of `wait.md`, on today 2026-05-14. In
//! `downlink-wait-proof-pushback` the ask is recorded with its note; the
//! reply that it goes too far is drafted on screen and not kept, as the
//! plugin keeps a reply only once it is marked sent.

use freeorbit_core::{Core, CoreError};

use freeorbit_downlink::{Details, EventKind, RightId, SentBy};

use crate::ask::states::four_drafted_with;
use crate::shared::companies::named;
use crate::shared::states::{lives_de_by, lives_no, one_sent_gb};
use crate::shared::{
    add, ask, at, details, on_requests, record, request_of, sent, P_EEA, P_EU, P_UK,
};
use crate::testkit::Scenario;

/// Downlink's wait scenarios, each a state its test-data spec names.
pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "downlink-wait-larkspur-sent",
            about: "From downlink-ask-four-drafted: Larkspur Rail's access sent by form on 2 Mar 2026, due 2 Apr, nothing since, so late.",
            states: &["downlink-wait-larkspur-sent"],
            build: larkspur_sent,
        },
        Scenario {
            name: "downlink-wait-proof-asked",
            about: "From downlink-one-sent-gb: Bright Kettle asked for ID on 27 Apr 2026, recorded that day. The deadline is paused.",
            states: &["downlink-wait-proof-asked"],
            build: proof_asked,
        },
        Scenario {
            name: "downlink-wait-proof-pushback",
            about: "As downlink-wait-proof-asked, the ask noted as SYNTHETIC: asked for a passport scan DLCANARY-D25-201, so the reply that it goes too far is offered.",
            states: &["downlink-wait-proof-pushback"],
            build: proof_pushback,
        },
        Scenario {
            name: "downlink-wait-de-by-sent",
            about: "From downlink-lives-de-by: Bücherwurm picked, an access request sent by email on 20 Apr 2026 under GDPR.",
            states: &["downlink-wait-de-by-sent"],
            build: crate::prepare::states::wurm_sent,
        },
        Scenario {
            name: "downlink-wait-no-sent",
            about: "From downlink-lives-no: Fjordlys picked, an access request sent by email on 20 Apr 2026 under GDPR as an EEA country.",
            states: &["downlink-wait-no-sent"],
            build: no_sent,
        },
        Scenario {
            name: "downlink-wait-form-acked",
            about: "From downlink-ask-four-drafted: Larkspur Rail's access and erasure letter sent by form on 28 Apr 2026, due 28 May, acknowledged 30 Apr with TEST-REF-LR-01. The start for recording extended and correcting dates.",
            states: &["downlink-wait-form-acked"],
            build: form_acked,
        },
        Scenario {
            name: "downlink-wait-past-limit",
            about: "From downlink-wait-form-acked: on 12 May 2026 Larkspur Rail claimed more time, to 28 Aug. The due date is the law's limit, 28 Jul, and the company's date shows as a note.",
            states: &["downlink-wait-past-limit"],
            build: past_limit,
        },
        Scenario {
            name: "downlink-wait-post-sent",
            about: "From downlink-ask-four-drafted: Hollin & Daughters' access letter sent by post on 20 Apr 2026, with no arrival date, so it is guessed from the UK's days for post.",
            states: &["downlink-wait-post-sent"],
            build: post_sent,
        },
        Scenario {
            name: "downlink-wait-de-by-weekend-asked",
            about: "From downlink-lives-de-by: Bücherwurm's access sent by email on 16 Apr 2026, due Saturday 16 May, shown Monday 18 May; more time claimed on 24 Apr, to Saturday 13 Jun; ID asked on 27 Apr, note DLCANARY-D25-123. The deadline is paused under the GDPR.",
            states: &["downlink-wait-de-by-weekend-asked"],
            build: de_by_weekend_asked,
        },
        Scenario {
            name: "downlink-wait-uk-extended-asked",
            about: "From downlink-wait-past-limit: Larkspur Rail asked for ID on 13 May 2026, note DLCANARY-D25-124. The deadline is paused, and proof starts a new month under the UK GDPR.",
            states: &["downlink-wait-uk-extended-asked"],
            build: uk_extended_asked,
        },
    ]
}

fn larkspur_sent(core: &Core) -> Result<(), CoreError> {
    four_drafted_with(core, |name, ask| {
        if name == "Larkspur Rail" {
            sent(&P_UK, "2026-03-02", SentBy::Form)
        } else {
            ask
        }
    })
}

fn asked_with(core: &Core, note: &str) -> Result<(), CoreError> {
    one_sent_gb(core)?;
    let id = request_of(core, "Bright Kettle")?;
    record(core, id, at(EventKind::IdAsked, "2026-04-27").note(note))?;
    on_requests(core)
}

fn proof_asked(core: &Core) -> Result<(), CoreError> {
    asked_with(core, "")
}

fn proof_pushback(core: &Core) -> Result<(), CoreError> {
    asked_with(
        core,
        "SYNTHETIC: asked for a passport scan DLCANARY-D25-201",
    )
}

fn no_sent(core: &Core) -> Result<(), CoreError> {
    lives_no(core)?;
    let fjord = add(core, named("c-fjord"))?;
    ask(core, fjord, sent(&P_EEA, "2026-04-20", SentBy::Email))?;
    on_requests(core)
}

/// `downlink-wait-form-acked`, with Larkspur Rail's details as given. The
/// acknowledgement's reference becomes the company's (DR-10), so a state
/// with its own reference passes it here too.
pub(crate) fn form_acked_with(core: &Core, larkspur: Details) -> Result<(), CoreError> {
    let reference = if larkspur.reference.is_empty() {
        "TEST-REF-LR-01".to_owned()
    } else {
        larkspur.reference.clone()
    };
    four_drafted_with(core, |name, ask| {
        if name != "Larkspur Rail" {
            return ask;
        }
        let mut acked = sent(&P_UK, "2026-04-28", SentBy::Form)
            .rights(&[RightId::Access, RightId::Erasure])
            .mark(
                at(EventKind::Acknowledged, "2026-04-30")
                    .value(reference.clone())
                    .note("DLCANARY-D25-121"),
            );
        acked.details = Some(larkspur.clone());
        acked
    })
}

fn form_acked(core: &Core) -> Result<(), CoreError> {
    form_acked_with(core, details(&P_UK))
}

fn post_sent(core: &Core) -> Result<(), CoreError> {
    four_drafted_with(core, |name, ask| {
        if name == "Hollin & Daughters" {
            sent(&P_UK, "2026-04-20", SentBy::Post)
        } else {
            ask
        }
    })
}

fn de_by_weekend_asked(core: &Core) -> Result<(), CoreError> {
    lives_de_by(core)?;
    let wurm = add(core, named("c-wurm"))?;
    let asked = sent(&P_EU, "2026-04-16", SentBy::Email)
        .mark(at(EventKind::Extended, "2026-04-24").value("2026-06-13"))
        .mark(at(EventKind::IdAsked, "2026-04-27").note("DLCANARY-D25-123"));
    ask(core, wurm, asked)?;
    on_requests(core)
}

fn uk_extended_asked(core: &Core) -> Result<(), CoreError> {
    past_limit(core)?;
    let id = request_of(core, "Larkspur Rail")?;
    record(
        core,
        id,
        at(EventKind::IdAsked, "2026-05-13").note("DLCANARY-D25-124"),
    )?;
    on_requests(core)
}

fn past_limit(core: &Core) -> Result<(), CoreError> {
    form_acked(core)?;
    let id = request_of(core, "Larkspur Rail")?;
    let claim = at(EventKind::Extended, "2026-05-12")
        .value("2026-08-28")
        .note("DLCANARY-D25-122");
    record(core, id, claim)?;
    on_requests(core)
}
