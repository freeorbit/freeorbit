//! Ask's states of `ask/states.md`, for `p-uk` on today 2026-05-14.

use freeorbit_core::{Core, CoreError};
use freeorbit_downlink as downlink;

use crate::downlink::shared::companies::{named, MOSS};
use crate::downlink::shared::states::{four_not_sent, one_sent_gb};
use crate::downlink::shared::{add, ask, company_id, drafted, on_requests, Ask, P_EU, P_UK};
use crate::scenarios::Scenario;
use downlink::RightId;

/// Downlink's ask scenarios, each a state its test-data spec names.
pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "downlink-ask-four-drafted",
            about: "From downlink-four-not-sent with Quillon Bank: each of the five has an access letter drafted with Rhea's details. Nothing sent.",
            states: &["downlink-ask-four-drafted"],
            build: four_drafted,
        },
        Scenario {
            name: "downlink-ask-details-kept",
            about: "From downlink-one-sent-gb: Rhea's name, rhea.marlow+shop@example.com, and TEST-RM-0417 kept for Bright Kettle. Larkspur Rail's access letter is open, its details blank.",
            states: &["downlink-ask-details-kept"],
            build: details_kept,
        },
        Scenario {
            name: "downlink-ask-moved-de-by",
            about: "From downlink-one-sent-gb: the other three letters drafted, Larkspur Rail's with an edit carrying DLCANARY-D23-5, then where I live changed to Germany, Bavaria.",
            states: &["downlink-ask-moved-de-by"],
            build: moved_de_by,
        },
        Scenario {
            name: "downlink-ask-hand-edited",
            about: "From downlink-ask-four-drafted: Bright Kettle's letter asks for access and a correction of SYNTHETIC: DLCANARY-D23-7, then edited by hand with a line carrying DLCANARY-D23-8. Rhea's details filled, not sent.",
            states: &["downlink-ask-hand-edited"],
            build: hand_edited,
        },
    ]
}

/// The five companies of `downlink-ask-four-drafted`, in the order they are drafted.
pub const FIVE: [&str; 5] = [
    "Bright Kettle",
    "Larkspur Rail",
    "Hollin & Daughters",
    "Quillon Bank",
    "Moss & Pike",
];

pub(crate) fn four_drafted(core: &Core) -> Result<(), CoreError> {
    four_drafted_with(core, |_, ask| ask)
}

/// `downlink-ask-four-drafted`, each letter as `change` leaves it.
pub(crate) fn four_drafted_with(
    core: &Core,
    change: impl Fn(&str, Ask) -> Ask,
) -> Result<(), CoreError> {
    four_not_sent(core)?;
    add(core, named("c-quillon"))?;
    for name in FIVE {
        ask(core, company_id(core, name)?, change(name, drafted(&P_UK)))?;
    }
    on_requests(core)
}

fn details_kept(core: &Core) -> Result<(), CoreError> {
    one_sent_gb(core)?;
    let blank = Ask {
        details: None,
        ..drafted(&P_UK)
    };
    ask(core, company_id(core, "Larkspur Rail")?, blank)?;
    on_requests(core)
}

fn moved_de_by(core: &Core) -> Result<(), CoreError> {
    one_sent_gb(core)?;
    let larkspur = drafted(&P_UK).added("Please reply by email only. DLCANARY-D23-5");
    ask(core, company_id(core, "Larkspur Rail")?, larkspur)?;
    ask(
        core,
        company_id(core, "Hollin & Daughters")?,
        drafted(&P_UK),
    )?;
    ask(core, company_id(core, MOSS.name)?, drafted(&P_UK))?;
    downlink::set_residence(&core.context(downlink::ID)?, P_EU.country, P_EU.state)?;
    on_requests(core)
}

/// Bright Kettle's letter for a copy and a correction, with a line of my own
/// under the template, as `downlink-ask-hand-edited` and the assistant's
/// `downlink-ai-on-local-edited` hold it.
pub(crate) fn hand_edited_letter(ask: Ask, correction: &str, edit: &str) -> Ask {
    Ask {
        rights: vec![RightId::Access, RightId::Correction],
        correction: format!("SYNTHETIC: {correction}"),
        ..ask
    }
    .added(format!("Please reply by email. {edit}"))
}

fn hand_edited(core: &Core) -> Result<(), CoreError> {
    four_drafted_with(core, |name, ask| {
        if name == "Bright Kettle" {
            hand_edited_letter(ask, "DLCANARY-D23-7", "DLCANARY-D23-8")
        } else {
            ask
        }
    })
}
