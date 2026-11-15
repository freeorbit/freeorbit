//! The `gmail-forward-` and `gmail-filters-` states of
//! `forwarding/states.md`: Mara with DS-GM-35 `tiny` and DS-GM-39 `ok`, from an empty
//! app home, AI off, no model, fixed today 2026-11-13. Prepare and Move are
//! held as done (R-GM-132).

use freeorbit_core::{Core, CoreError};
use freeorbit_uplink as gmail;

use super::{files, Profile};
use crate::scenarios::Scenario;
use crate::stand_in::mailbox::MailboxStandIn;
use crate::uplink::new_provider::{self, Script, MARA, TOMAS};
use crate::uplink::prepared::{
    connect_new_mailbox, forwarding_on, move_done, other, read_zip, set_up,
};

const UPLINK: &str = freeorbit_uplink::ID;
/// Where Move's files go in these states (R-GM-122).
pub const SCRATCH: &str = "DLPH-D35-SCRATCH";

/// Every state here, which open on the fixed today.
#[cfg(test)]
pub const NAMES: &[&str] = &[
    "gmail-forward-ready",
    "gmail-forward-pending",
    "gmail-forward-on",
    "gmail-forward-on-nocopy",
    "gmail-forward-off",
    "gmail-forward-proton",
    "gmail-forward-imap",
    "gmail-filters-listed",
    "gmail-filters-marked",
    "gmail-filters-none",
];

/// Uplink's forwarding scenarios, each a state its test-data spec names.
pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "gmail-forward-ready",
            about: "DS-GM-35 tiny read and scanned; Fastmail set up at mara.lindqvist@newmail.example.net and Move done; signed in to DS-GM-39. Forwarding is open with nothing marked.",
            states: &["gmail-forward-ready"],
            build: |core| ready(core, Script::Ok).map(drop),
        },
        Scenario {
            name: "gmail-forward-pending",
            about: "From gmail-forward-ready: the address is said to be added in Gmail, and DS-GM-39 inbox-confirm holds Google's confirmation. Not yet confirmed.",
            states: &["gmail-forward-pending"],
            build: |core| pending(core).map(drop),
        },
        Scenario {
            name: "gmail-forward-on",
            about: "From gmail-forward-pending: confirmed and marked on, keeping a copy in Gmail as by default.",
            states: &["gmail-forward-on"],
            build: |core| on(core, true),
        },
        Scenario {
            name: "gmail-forward-on-nocopy",
            about: "As gmail-forward-on, with keep a copy turned off.",
            states: &["gmail-forward-on-nocopy"],
            build: |core| on(core, false),
        },
        Scenario {
            name: "gmail-forward-off",
            about: "From gmail-forward-on: turned off again on this step.",
            states: &["gmail-forward-off"],
            build: off,
        },
        Scenario {
            name: "gmail-forward-proton",
            about: "As gmail-forward-ready with DS-GM-39 proton: Proton set up, mail saved as a file and marked imported. No port at the provider.",
            states: &["gmail-forward-proton"],
            build: |core| ready(core, Script::Proton).map(drop),
        },
        Scenario {
            name: "gmail-forward-imap",
            about: "Tomás: DS-GM-35 imap, DS-GM-28 small read and scanned over the Gmail stand-in, Fastmail set up at tomas@okafor.example.org, Move done, DS-GM-39 signed in.",
            states: &["gmail-forward-imap"],
            build: imap,
        },
        Scenario {
            name: "gmail-filters-listed",
            about: "From gmail-forward-ready: Filters and labels open with L1 to L8 and DS-GM-35's four labels, nothing marked.",
            states: &["gmail-filters-listed"],
            build: listed,
        },
        Scenario {
            name: "gmail-filters-marked",
            about: "As gmail-filters-listed, built from gmail-forward-on (copy kept): L1, L5, and Money/Bank marked recreate myself; L3 and L6 marked ignore.",
            states: &["gmail-filters-marked"],
            build: marked,
        },
        Scenario {
            name: "gmail-filters-none",
            about: "DS-GM-35 nofilters read and scanned, Prepare and Move done, forwarding on with a copy kept: Filters and labels open with DS-GM-35's four labels and no filter export.",
            states: &["gmail-filters-none"],
            build: nofilters_listed,
        },
    ]
}

/// DS-GM-35 `profile` read and scanned, Prepare and Move done, and DS-GM-39 signed in
/// with `script`. The stand-in is returned, so a caller can keep it up.
pub(crate) fn ready_with(
    core: &Core,
    profile: Profile,
    script: Script,
) -> Result<Option<MailboxStandIn>, CoreError> {
    read_zip(
        core,
        &format!("Takeout-d35-{}.zip", profile.name()),
        &files(profile, crate::DEFAULT_SEED),
    )?;
    crate::uplink::read_scan(&core.context(UPLINK)?, &mut || false)?;
    let provider = if script == Script::Proton {
        "proton"
    } else {
        "fastmail"
    };
    set_up(core, provider, MARA)?;
    move_done(core, MARA, SCRATCH)?;
    let d39 = new_provider::start(script, MARA).map_err(other)?;
    if let Some(server) = &d39 {
        connect_new_mailbox(core, server, MARA)?;
    }
    core.set_journey_place(UPLINK, "move", "forward")?;
    Ok(d39)
}

pub(crate) fn ready(core: &Core, script: Script) -> Result<Option<MailboxStandIn>, CoreError> {
    ready_with(core, Profile::Tiny, script)
}

/// `gmail-forward-pending`, with DS-GM-39's INBOX holding the confirmation.
pub(crate) fn pending(core: &Core) -> Result<Option<MailboxStandIn>, CoreError> {
    let d39 = ready(core, Script::InboxConfirm)?;
    gmail::forward_step(&core.context(UPLINK)?, gmail::ForwardStep::Added)?;
    Ok(d39)
}

fn on(core: &Core, keep_copy: bool) -> Result<(), CoreError> {
    let _d39 = pending(core)?;
    forwarding_on(core, keep_copy)
}

fn off(core: &Core) -> Result<(), CoreError> {
    on(core, true)?;
    gmail::forward_step(&core.context(UPLINK)?, gmail::ForwardStep::Off)?;
    Ok(())
}

fn imap(core: &Core) -> Result<(), CoreError> {
    let _gmail_side = crate::uplink::move_mail::states::tomas_read(core)?;
    move_done(core, TOMAS, SCRATCH)?;
    let d39 = new_provider::start(Script::Ok, TOMAS).map_err(other)?;
    if let Some(server) = &d39 {
        connect_new_mailbox(core, server, TOMAS)?;
    }
    core.set_journey_place(UPLINK, "move", "forward")?;
    Ok(())
}

fn listed(core: &Core) -> Result<(), CoreError> {
    ready(core, Script::Ok)?;
    core.set_journey_place(UPLINK, "move", "filters")?;
    Ok(())
}

/// The review row whose title or detail holds `text`.
fn row_key(rows: &[gmail::ReviewRow], text: &str) -> Result<String, CoreError> {
    rows.iter()
        .find(|row| row.title.contains(text) || row.detail.contains(text) || row.key.contains(text))
        .map(|row| row.key.clone())
        .ok_or_else(|| other(format!("no review row for {text}")))
}

/// Filters and labels open after forwarding is on with a copy kept.
fn marked(core: &Core) -> Result<(), CoreError> {
    on(core, true)?;
    core.set_journey_place(UPLINK, "move", "filters")?;
    let ctx = core.context(UPLINK)?;
    let review = gmail::move_state(&ctx, &[])?.review;
    for (text, mark) in [
        ("alerts@northbank.test", gmail::Mark::Recreate),
        ("Rechnung", gmail::Mark::Recreate),
        ("weekly-digest.test", gmail::Mark::Ignore),
        ("club-news.test", gmail::Mark::Ignore),
    ] {
        gmail::review_mark(&ctx, "filter", &row_key(&review.filters, text)?, Some(mark))?;
    }
    gmail::review_mark(
        &ctx,
        "label",
        &row_key(&review.labels, "Money/Bank")?,
        Some(gmail::Mark::Recreate),
    )?;
    Ok(())
}

/// DS-GM-35 `nofilters` listed: `gmail-filters-none`.
/// Forwarding is on with a copy kept, as gm-move-filters-none draws it.
pub(crate) fn nofilters_listed(core: &Core) -> Result<(), CoreError> {
    ready_with(core, Profile::NoFilters, Script::Ok)?;
    gmail::forward_step(&core.context(UPLINK)?, gmail::ForwardStep::OnKeepingCopy)?;
    core.set_journey_place(UPLINK, "move", "filters")?;
    Ok(())
}
