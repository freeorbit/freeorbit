//! The new `gmail-notify-` states of `notify/states.md`: Mara with D36
//! `tiny` and D39 `ok`, from an empty app home, AI off, no model, fixed
//! today 2026-11-13. Prepare and Move are held as done (R-132), contacts
//! copied. `gmail-notify-ready`, the shared state, is D36's ready point,
//! `ready`, which the others build from.

use freeorbit_core::{Core, CoreError};
use freeorbit_uplink as gmail;
use gmail::{ItemState, MoveItem};

use super::{files, Profile, BODY, CARDS, PICKED, SUBJECT};
use crate::scenarios::Scenario;
use crate::stand_in::mailbox::MailboxStandIn;
use crate::uplink::new_provider::{self, Script, MARA, TOMAS};
use crate::uplink::prepared::{connect_new_mailbox, move_done, other, read_zip, set_up};

const UPLINK: &str = freeorbit_uplink::ID;
/// Where Move's files go in these states (R-122).
pub const SCRATCH: &str = "DLPH-D36-SCRATCH";

/// Every state here, which open on the fixed today.
#[cfg(test)]
pub const NAMES: &[&str] = &[
    "gmail-notify-ready",
    "gmail-notify-copy-skipped",
    "gmail-notify-told-none",
    "gmail-notify-picked",
    "gmail-notify-some-failed",
    "gmail-notify-all-sent",
    "gmail-notify-by-hand",
    "gmail-notify-imap",
    "gmail-notify-typical",
];

pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "gmail-notify-ready",
            about: "D36 tiny read and scanned; Fastmail set up at mara.lindqvist@newmail.example.net, Move done with contacts copied; signed in to D39. Tell your contacts is open, nothing selected, the template shown.",
            states: &["gmail-notify-ready"],
            build: |core| ready(core, Script::Ok).map(drop),
        },
        Scenario {
            name: "gmail-notify-copy-skipped",
            about: "D36 tiny read and scanned, Fastmail set up and Move done with the contacts copy skipped; Tell your contacts lists the archive's contacts, nothing selected.",
            states: &["gmail-notify-copy-skipped"],
            build: |core| ready_with(core, Profile::Tiny, Script::Ok, true).map(drop),
        },
        Scenario {
            name: "gmail-notify-told-none",
            about: "From D36's ready point: none selected and the phase finished; nothing sent.",
            states: &["gmail-notify-told-none"],
            build: told_none,
        },
        Scenario {
            name: "gmail-notify-picked",
            about: "From D36's ready point: C1, C2, C3, C4, and C7 selected; the subject and body edited. Not confirmed.",
            states: &["gmail-notify-picked"],
            build: |core| picked(core, Script::Ok).map(drop),
        },
        Scenario {
            name: "gmail-notify-some-failed",
            about: "From gmail-notify-picked, sent under D39 smtp-mixed: C1, C3, and C7 sent; C2 failed with 550, C4 with 451.",
            states: &["gmail-notify-some-failed"],
            build: |core| sent(core, Script::SmtpMixed).map(drop),
        },
        Scenario {
            name: "gmail-notify-all-sent",
            about: "From gmail-notify-picked, sent under D39 ok: all five sent.",
            states: &["gmail-notify-all-sent"],
            build: |core| sent(core, Script::Ok).map(drop),
        },
        Scenario {
            name: "gmail-notify-by-hand",
            about: "As gmail-notify-picked with D39 proton: the addresses and message shown to copy; C1 and C2 recorded as told.",
            states: &["gmail-notify-by-hand"],
            build: by_hand,
        },
        Scenario {
            name: "gmail-notify-imap",
            about: "Tomás on D28 small, which has no contacts; Prepare done at tomas@okafor.example.org. The step says contacts come with a Takeout archive. Needs Podman to build.",
            states: &["gmail-notify-imap"],
            build: imap,
        },
        Scenario {
            name: "gmail-notify-typical",
            about: "D36 typical: every contact with an email selected; not confirmed.",
            states: &["gmail-notify-typical"],
            build: typical,
        },
    ]
}

/// D36 read and scanned, Fastmail (or Proton) set up, Move done with
/// contacts copied or skipped, D39 signed in, and Tell open (R-132).
pub(crate) fn ready_with(
    core: &Core,
    profile: Profile,
    script: Script,
    skip_contacts: bool,
) -> Result<Option<MailboxStandIn>, CoreError> {
    read_zip(
        core,
        &format!("Takeout-d36-{}.zip", profile.name()),
        &files(profile, crate::DEFAULT_SEED),
    )?;
    let ctx = core.context(UPLINK)?;
    gmail::read_scan(&ctx, &mut || false)?;
    let provider = if script == Script::Proton {
        "proton"
    } else {
        "fastmail"
    };
    set_up(core, provider, MARA)?;
    move_done(core, MARA, SCRATCH)?;
    if skip_contacts {
        gmail::move_mark(&ctx, MoveItem::Contacts, ItemState::Skipped)?;
    }
    let d39 = new_provider::start(script, MARA).map_err(other)?;
    if let Some(server) = &d39 {
        connect_new_mailbox(core, server, MARA)?;
    }
    core.set_journey_place(UPLINK, "accounts", "contacts")?;
    Ok(d39)
}

/// D36 `tiny`'s ready point, `gmail-notify-ready`.
pub(crate) fn ready(core: &Core, script: Script) -> Result<Option<MailboxStandIn>, CoreError> {
    ready_with(core, Profile::Tiny, script, false)
}

/// The addresses the app lists for these cards, by name.
pub(crate) fn emails_of(core: &Core, numbers: &[u32]) -> Result<Vec<String>, CoreError> {
    let tell = gmail::tell_state(&core.context(UPLINK)?, &[])?;
    numbers
        .iter()
        .map(|n| {
            let name = CARDS[*n as usize - 1].name;
            tell.people
                .iter()
                .find(|p| p.name == name || (*n == 12 && p.name.contains("Brandt")))
                .and_then(|p| p.email.clone())
                .ok_or_else(|| other(format!("C{n} is listed with an email")))
        })
        .collect()
}

fn told_none(core: &Core) -> Result<(), CoreError> {
    ready(core, Script::Ok)?;
    gmail::tell_finish_without(&core.context(UPLINK)?)?;
    Ok(())
}

/// The five selected and the message edited, with D39 under `script`.
pub(crate) fn picked(core: &Core, script: Script) -> Result<Option<MailboxStandIn>, CoreError> {
    let d39 = ready(core, script)?;
    let ctx = core.context(UPLINK)?;
    gmail::tell_pick(&ctx, &emails_of(core, &PICKED)?, true)?;
    gmail::tell_set_message(&ctx, SUBJECT, BODY)?;
    Ok(d39)
}

/// Picked, then the send job run once against D39 under `script`.
pub(crate) fn sent(core: &Core, script: Script) -> Result<Option<MailboxStandIn>, CoreError> {
    let d39 = picked(core, script)?;
    gmail::run_tell_job(&core.context(UPLINK)?, &mut || false)?;
    Ok(d39)
}

fn by_hand(core: &Core) -> Result<(), CoreError> {
    ready(core, Script::Proton)?;
    let ctx = core.context(UPLINK)?;
    gmail::tell_set_message(&ctx, SUBJECT, BODY)?;
    gmail::tell_pick(&ctx, &emails_of(core, &[1, 2])?, true)?;
    gmail::tell_mark_told(&ctx)?;
    gmail::tell_pick(&ctx, &emails_of(core, &[3, 4, 7])?, true)?;
    Ok(())
}

fn imap(core: &Core) -> Result<(), CoreError> {
    let _gmail_side = crate::uplink::move_mail::states::tomas_read(core)?;
    move_done(core, TOMAS, SCRATCH)?;
    let d39 = new_provider::start(Script::Ok, TOMAS).map_err(other)?;
    if let Some(server) = &d39 {
        connect_new_mailbox(core, server, TOMAS)?;
    }
    core.set_journey_place(UPLINK, "accounts", "contacts")?;
    Ok(())
}

fn typical(core: &Core) -> Result<(), CoreError> {
    ready_with(core, Profile::Typical, Script::Ok, false)?;
    gmail::tell_pick_all(&core.context(UPLINK)?, true)?;
    Ok(())
}
