//! The overview's states of `overview/states.md`, each for `p-uk` on
//! today 2026-05-14. `downlink-overview-went-late` holds the data of its
//! first open; its second open moves only today, to 2026-05-21 (R-DR-37).

use freeorbit_core::{Core, CoreError};
use freeorbit_downlink as downlink;

use downlink::{CloseOutcome, EventKind, RightId, SentBy};

use crate::downlink::shared::companies::{named, MOSS};
use crate::downlink::shared::states::lives_gb;
use crate::downlink::shared::{add, ask, at, drafted, on_requests, sent, P_UK};
use crate::scenarios::Scenario;

/// Downlink's overview scenarios, each a state its test-data spec names.
pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "downlink-overview-window",
            about: "W1 to W9 of DS-DR-18: one late, two due within seven days, one just outside, refused, answered in full, closed, waiting on ID, and one Not sent.",
            states: &["downlink-overview-window"],
            build: window,
        },
        Scenario {
            name: "downlink-overview-ladder",
            about: "Four next-step candidates: Larkspur Rail late, Quillon Bank's erasure check due today, Bright Kettle due 20 May, and Hollin & Daughters Not sent.",
            states: &["downlink-overview-ladder"],
            build: ladder,
        },
        Scenario {
            name: "downlink-overview-ties",
            about: "Three late requests: Larkspur Rail and Fjordlys both due 8 May, and Quillon Bank due 11 May.",
            states: &["downlink-overview-ties"],
            build: ties,
        },
        Scenario {
            name: "downlink-overview-went-late",
            about: "One Bright Kettle access request sent 20 Apr 2026, due 20 May, nothing since. Opened on 14 May; open it again on 21 May to see it late.",
            states: &["downlink-overview-went-late"],
            build: went_late,
        },
    ]
}

fn window(core: &Core) -> Result<(), CoreError> {
    use EventKind::*;
    lives_gb(core)?;
    let to = |key: &str| add(core, named(key));
    ask(
        core,
        to("c-larkspur")?,
        sent(&P_UK, "2026-04-13", SentBy::Form),
    )?;
    ask(
        core,
        to("c-quillon")?,
        sent(&P_UK, "2026-04-14", SentBy::Email),
    )?;
    let fjord = sent(&P_UK, "2026-04-21", SentBy::Email).mark(at(Acknowledged, "2026-04-22"));
    ask(core, to("c-fjord")?, fjord)?;
    ask(
        core,
        to("c-stube")?,
        sent(&P_UK, "2026-04-22", SentBy::Email),
    )?;
    let refused = sent(&P_UK, "2026-04-01", SentBy::Email)
        .mark(at(Refused, "2026-04-20").value("SYNTHETIC: they say the law does not reach them"));
    ask(core, to("c-tamarind")?, refused)?;
    let full = sent(&P_UK, "2026-04-01", SentBy::Email).mark(at(Answered, "2026-04-28"));
    ask(core, to("c-bright")?, full)?;
    let closed = sent(&P_UK, "2026-04-01", SentBy::Email)
        .mark(at(Answered, "2026-04-20"))
        .close(CloseOutcome::Done, "2026-04-21", "", None);
    ask(core, to("c-netflix")?, closed)?;
    let waiting = sent(&P_UK, "2026-04-06", SentBy::Email).mark(at(IdAsked, "2026-04-25"));
    ask(core, to("c-ostrava")?, waiting)?;
    ask(core, add(core, &MOSS)?, drafted(&P_UK))?;
    on_requests(core)
}

fn ladder(core: &Core) -> Result<(), CoreError> {
    lives_gb(core)?;
    let to = |key: &str| add(core, named(key));
    ask(
        core,
        to("c-larkspur")?,
        sent(&P_UK, "2026-04-08", SentBy::Email),
    )?;
    let erasure = sent(&P_UK, "2025-10-01", SentBy::Email)
        .rights(&[RightId::Erasure])
        .mark(at(EventKind::Answered, "2025-10-20"))
        .close(CloseOutcome::Done, "2025-11-14", "", Some("2026-05-14"));
    ask(core, to("c-quillon")?, erasure)?;
    ask(
        core,
        to("c-bright")?,
        sent(&P_UK, "2026-04-20", SentBy::Email),
    )?;
    to("c-hollin")?;
    on_requests(core)
}

fn ties(core: &Core) -> Result<(), CoreError> {
    lives_gb(core)?;
    let to = |key: &str| add(core, named(key));
    ask(
        core,
        to("c-larkspur")?,
        sent(&P_UK, "2026-04-08", SentBy::Email),
    )?;
    ask(
        core,
        to("c-fjord")?,
        sent(&P_UK, "2026-04-08", SentBy::Email),
    )?;
    ask(
        core,
        to("c-quillon")?,
        sent(&P_UK, "2026-04-11", SentBy::Email),
    )?;
    on_requests(core)
}

fn went_late(core: &Core) -> Result<(), CoreError> {
    lives_gb(core)?;
    let bright = add(core, named("c-bright"))?;
    ask(core, bright, sent(&P_UK, "2026-04-20", SentBy::Email))?;
    on_requests(core)
}
