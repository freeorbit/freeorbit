//! Wait's states of `wait/states.md`, on today 2026-05-14. In
//! `downlink-wait-proof-pushback` the ask is recorded with its note; the
//! reply that it goes too far is drafted on screen and not kept, as the
//! plugin keeps a reply only once it is marked sent.

use freeorbit_core::{Core, CoreError};

use freeorbit_downlink::{EventKind, SentBy};

use crate::downlink::ask::states::four_drafted_with;
use crate::downlink::shared::companies::named;
use crate::downlink::shared::states::{lives_no, one_sent_gb};
use crate::downlink::shared::{add, ask, at, on_requests, record, request_of, sent, P_EEA, P_UK};
use crate::scenarios::Scenario;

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
            about: "As downlink-wait-proof-asked, the ask noted as SYNTHETIC: asked for a passport scan DLCANARY-D27-1, so the reply that it goes too far is offered.",
            states: &["downlink-wait-proof-pushback"],
            build: proof_pushback,
        },
        Scenario {
            name: "downlink-wait-de-by-sent",
            about: "From downlink-lives-de-by: Bücherwurm picked, an access request sent by email on 20 Apr 2026 under GDPR.",
            states: &["downlink-wait-de-by-sent"],
            build: crate::downlink::prepare::states::wurm_sent,
        },
        Scenario {
            name: "downlink-wait-no-sent",
            about: "From downlink-lives-no: Fjordlys picked, an access request sent by email on 20 Apr 2026 under GDPR as an EEA country.",
            states: &["downlink-wait-no-sent"],
            build: no_sent,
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
    asked_with(core, "SYNTHETIC: asked for a passport scan DLCANARY-D27-1")
}

fn no_sent(core: &Core) -> Result<(), CoreError> {
    lives_no(core)?;
    let fjord = add(core, named("c-fjord"))?;
    ask(core, fjord, sent(&P_EEA, "2026-04-20", SentBy::Email))?;
    on_requests(core)
}
