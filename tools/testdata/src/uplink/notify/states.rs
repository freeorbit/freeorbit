//! The new `gmail-notify-` states of `notify/states.md`: Mara with DS-GM-36
//! `tiny` and DS-GM-39 `ok`, from an empty app home, AI off, no model, fixed
//! today 2026-11-13. Prepare and Move are held as done (R-GM-132), contacts
//! copied. `gmail-notify-ready`, the shared state, is DS-GM-36's ready point,
//! `ready`, which the others build from.

use freeorbit_core::{Core, CoreError};
use freeorbit_uplink as gmail;
use gmail::{ItemState, MoveItem};

use super::{files, Profile, BODY, CARDS, PICKED, SUBJECT, TWELVE, TWELVE_FROM_D27};
use crate::scenarios::Scenario;
use crate::stand_in::mailbox::MailboxStandIn;
use crate::uplink::new_provider::{self, Script, MARA, TOMAS};
use crate::uplink::prepared::{connect_new_mailbox, move_done, other, read_zip, set_up};

const UPLINK: &str = freeorbit_uplink::ID;
/// Where Move's files go in these states (R-GM-122).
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
    "gmail-notify-twelve-picked",
    "gmail-notify-twelve-ai",
    "gmail-notify-twelve-two-failed",
];

/// Uplink's notify scenarios, each a state its test-data spec names.
pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "gmail-notify-ready",
            about: "DS-GM-36 tiny read and scanned; Fastmail set up at mara.lindqvist@newmail.example.net, Move done with contacts copied; signed in to DS-GM-39. Tell your contacts is open, nothing selected, the template shown.",
            states: &["gmail-notify-ready"],
            build: |core| ready(core, Script::Ok).map(drop),
        },
        Scenario {
            name: "gmail-notify-copy-skipped",
            about: "DS-GM-36 tiny read and scanned, Fastmail set up and Move done with the contacts copy skipped; Tell your contacts lists the archive's contacts, nothing selected.",
            states: &["gmail-notify-copy-skipped"],
            build: |core| ready_with(core, Profile::Tiny, Script::Ok, true).map(drop),
        },
        Scenario {
            name: "gmail-notify-told-none",
            about: "From DS-GM-36's ready point: none selected and the phase finished; nothing sent.",
            states: &["gmail-notify-told-none"],
            build: told_none,
        },
        Scenario {
            name: "gmail-notify-picked",
            about: "From DS-GM-36's ready point: C1, C2, C3, C4, and C7 selected; the subject and body edited. Not confirmed.",
            states: &["gmail-notify-picked"],
            build: |core| picked(core, Script::Ok).map(drop),
        },
        Scenario {
            name: "gmail-notify-some-failed",
            about: "From gmail-notify-picked, sent under DS-GM-39 smtp-mixed: C1, C3, and C7 sent; C2 failed with 550, C4 with 451.",
            states: &["gmail-notify-some-failed"],
            build: |core| sent(core, Script::SmtpMixed).map(drop),
        },
        Scenario {
            name: "gmail-notify-all-sent",
            about: "From gmail-notify-picked, sent under DS-GM-39 ok: all five sent.",
            states: &["gmail-notify-all-sent"],
            build: |core| sent(core, Script::Ok).map(drop),
        },
        Scenario {
            name: "gmail-notify-by-hand",
            about: "As gmail-notify-picked with DS-GM-39 proton: the addresses and message shown to copy; C1 and C2 recorded as told.",
            states: &["gmail-notify-by-hand"],
            build: by_hand,
        },
        Scenario {
            name: "gmail-notify-imap",
            about: "Tomás on DS-GM-28 small, which has no contacts; Prepare done at tomas@okafor.example.org. The step says contacts come with a Takeout archive.",
            states: &["gmail-notify-imap"],
            build: imap,
        },
        Scenario {
            name: "gmail-notify-typical",
            about: "DS-GM-36 typical: every contact with an email selected; not confirmed.",
            states: &["gmail-notify-typical"],
            build: typical,
        },
        Scenario {
            name: "gmail-notify-twelve-picked",
            about: "DS-GM-36 small: C1, C2, C3, C4, C7, C12, and the first 6 small contacts with a plain ASCII email selected; the subject and body edited as in gmail-notify-picked. Not confirmed.",
            states: &["gmail-notify-twelve-picked"],
            build: |core| twelve_picked(core, Script::Ok).map(drop),
        },
        Scenario {
            name: "gmail-notify-twelve-ai",
            about: "As gmail-notify-twelve-picked, with AI on and the stand-in model answering DS-GM-24's scripts. No draft asked for.",
            states: &["gmail-notify-twelve-ai"],
            build: twelve_ai,
        },
        Scenario {
            name: "gmail-notify-twelve-two-failed",
            about: "From gmail-notify-twelve-picked, sent under DS-GM-39 smtp-mixed: 10 sent; C2 failed with 550, C4 with 451. The sign-in is still stored, and Retry is offered for the 2.",
            states: &["gmail-notify-twelve-two-failed"],
            build: twelve_two_failed,
        },
    ]
}

/// DS-GM-36 read and scanned, Fastmail (or Proton) set up, Move done with
/// contacts copied or skipped, DS-GM-39 signed in, and Tell open (R-GM-132).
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
    crate::uplink::read_scan(&ctx, &mut || false)?;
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

/// DS-GM-36 `tiny`'s ready point, `gmail-notify-ready`.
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

/// The five selected and the message edited, with DS-GM-39 under `script`.
pub(crate) fn picked(core: &Core, script: Script) -> Result<Option<MailboxStandIn>, CoreError> {
    let d39 = ready(core, script)?;
    let ctx = core.context(UPLINK)?;
    gmail::tell_pick(&ctx, &emails_of(core, &PICKED)?, true)?;
    gmail::tell_set_message(&ctx, SUBJECT, BODY)?;
    Ok(d39)
}

/// Picked, then the send job run once against DS-GM-39 under `script`.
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

/// DS-GM-36 `small`'s twelve: `TWELVE` and the first 6 of DS-GM-27's contacts the app
/// lists with a plain ASCII email, selected and the message edited.
pub(crate) fn twelve_picked(
    core: &Core,
    script: Script,
) -> Result<Option<MailboxStandIn>, CoreError> {
    let d39 = ready_with(core, Profile::Small, script, false)?;
    let ctx = core.context(UPLINK)?;
    // DS-GM-27 `small` holds persona cards under C1's to C7's names, so the cards
    // are picked by the address they are told at, not by name.
    let mut emails: Vec<String> = TWELVE
        .iter()
        .filter_map(|n| CARDS[*n as usize - 1].told_at.map(str::to_owned))
        .collect();
    let tell = gmail::tell_state(&ctx, &[])?;
    let plain = |email: &str| {
        email.is_ascii() && email.matches('@').count() == 1 && !email.contains(char::is_whitespace)
    };
    emails.extend(
        tell.people
            .iter()
            .filter(|p| !CARDS.iter().any(|card| p.name.contains(card.name)))
            .filter(|p| !p.name.contains("Brandt"))
            .filter_map(|p| p.email.clone())
            .filter(|email| plain(email))
            .take(TWELVE_FROM_D27),
    );
    if emails.len() != TWELVE.len() + TWELVE_FROM_D27 {
        return Err(other("DS-GM-36 small lists 6 contacts with a plain email"));
    }
    gmail::tell_pick(&ctx, &emails, true)?;
    gmail::tell_set_message(&ctx, SUBJECT, BODY)?;
    Ok(d39)
}

fn twelve_ai(core: &Core) -> Result<(), CoreError> {
    twelve_picked(core, Script::Ok)?;
    crate::stand_in::point_at(core)
}

fn twelve_two_failed(core: &Core) -> Result<(), CoreError> {
    let _d39 = twelve_picked(core, Script::SmtpMixed)?;
    gmail::run_tell_job(&core.context(UPLINK)?, &mut || false)?;
    Ok(())
}

fn typical(core: &Core) -> Result<(), CoreError> {
    ready_with(core, Profile::Typical, Script::Ok, false)?;
    gmail::tell_pick_all(&core.context(UPLINK)?, true)?;
    Ok(())
}
