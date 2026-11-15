//! The `gmail-provider-` and `gmail-setup-` states of `provider/states.md`:
//! Mara with DS-GM-27 `small` unless the row says otherwise, from an empty app
//! home, AI off, no model, fixed today 2026-11-13. The app reads the shipped
//! list, which has Fastmail and Proton (R-GM-109).

use freeorbit_core::{Core, CoreError};
use freeorbit_uplink as gmail;

use crate::scenarios::Scenario;
use crate::uplink::assess::{imap, states as d27};
use crate::uplink::new_provider::{MARA, TOMAS};
use crate::uplink::prepared::other;

const UPLINK: &str = freeorbit_uplink::ID;
/// Ines's new address (DS-GM-31).
pub const INES: &str = "ines.varga@newmail.example.net";

/// Every state here, which open on the fixed today.
#[cfg(test)]
pub const NAMES: &[&str] = &[
    "gmail-provider-list-open",
    "gmail-provider-writable-picked",
    "gmail-provider-pick-dropped",
    "gmail-provider-file-picked",
    "gmail-provider-repicked",
    "gmail-setup-signup-paused",
    "gmail-setup-address-set",
    "gmail-setup-file-address-set",
    "gmail-setup-own-domain-set",
    "gmail-setup-ines-set",
];

/// Uplink's provider scenarios, each a state its test-data spec names.
pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "gmail-provider-list-open",
            about: "From gmail-assess-summary, continued: Choose a provider shows the shipped list with nothing picked.",
            states: &["gmail-provider-list-open"],
            build: list_open,
        },
        Scenario {
            name: "gmail-provider-writable-picked",
            about: "From gmail-provider-list-open: Fastmail, which the app writes to, is picked. Set up is shown with no address.",
            states: &["gmail-provider-writable-picked"],
            build: writable_picked,
        },
        Scenario {
            name: "gmail-provider-pick-dropped",
            about: "From gmail-provider-writable-picked: the stored pick names Lanternmail, lanternmail.test, which the shipped list lacks, so it reads as no pick (R-GM-233).",
            states: &["gmail-provider-pick-dropped"],
            build: pick_dropped,
        },
        Scenario {
            name: "gmail-provider-file-picked",
            about: "From gmail-provider-list-open: Proton, which gets mail as a file, is picked. Set up is shown with no address.",
            states: &["gmail-provider-file-picked"],
            build: file_picked,
        },
        Scenario {
            name: "gmail-provider-repicked",
            about: "From gmail-move-mail-copied: Proton picked in place of Fastmail, which still holds every copied message.",
            states: &["gmail-provider-repicked"],
            build: repicked,
        },
        Scenario {
            name: "gmail-setup-signup-paused",
            about: "From gmail-provider-writable-picked: Fastmail's guide was shown, then the app was left on Set up and restarted.",
            states: &["gmail-setup-signup-paused"],
            build: writable_picked,
        },
        Scenario {
            name: "gmail-setup-address-set",
            about: "From gmail-provider-writable-picked: mara.lindqvist@newmail.example.net accepted. Move not started.",
            states: &["gmail-setup-address-set"],
            build: address_set,
        },
        Scenario {
            name: "gmail-setup-file-address-set",
            about: "From gmail-provider-file-picked: mara.lindqvist@newmail.example.net accepted for Proton. Move not started.",
            states: &["gmail-setup-file-address-set"],
            build: file_address_set,
        },
        Scenario {
            name: "gmail-setup-own-domain-set",
            about: "Tomás, from gmail-imap-at-setup with Fastmail picked: tomas@okafor.example.org accepted.",
            states: &["gmail-setup-own-domain-set"],
            build: own_domain_set,
        },
        Scenario {
            name: "gmail-setup-ines-set",
            about: "Ines, from gmail-assess-ines: Fastmail picked and ines.varga@newmail.example.net accepted.",
            states: &["gmail-setup-ines-set"],
            build: ines_set,
        },
    ]
}

fn accept(core: &Core, address: &str) -> Result<(), CoreError> {
    if let Some(refused) = gmail::use_address(&core.context(UPLINK)?, address)?.refused {
        return Err(other(format!("{address}: {refused}")));
    }
    core.set_journey_place(UPLINK, "prepare", "")?;
    Ok(())
}

pub(crate) fn list_open(core: &Core) -> Result<(), CoreError> {
    d27::summary(core)?;
    core.set_journey_place(UPLINK, "prepare", "provider")?;
    Ok(())
}

fn picked(core: &Core, provider: &str) -> Result<(), CoreError> {
    list_open(core)?;
    gmail::pick_provider(&core.context(UPLINK)?, provider)?;
    core.set_journey_place(UPLINK, "prepare", "")?;
    Ok(())
}

pub(crate) fn writable_picked(core: &Core) -> Result<(), CoreError> {
    picked(core, "fastmail")
}

/// The pick stored as data: Lanternmail, P1 of fixture list v1, which the
/// shipped list never ships (R-GM-233). The shipped list is never edited for it.
fn pick_dropped(core: &Core) -> Result<(), CoreError> {
    writable_picked(core)?;
    gmail::pick_provider_with(&core.context(UPLINK)?, "lanternmail", &super::list(1))?;
    Ok(())
}

pub(crate) fn file_picked(core: &Core) -> Result<(), CoreError> {
    picked(core, "proton")
}

fn repicked(core: &Core) -> Result<(), CoreError> {
    crate::uplink::move_mail::states::mail_copied(core)?;
    gmail::pick_provider(&core.context(UPLINK)?, "proton")?;
    core.set_journey_place(UPLINK, "prepare", "provider")?;
    Ok(())
}

pub(crate) fn address_set(core: &Core) -> Result<(), CoreError> {
    writable_picked(core)?;
    accept(core, MARA)
}

pub(crate) fn file_address_set(core: &Core) -> Result<(), CoreError> {
    file_picked(core)?;
    accept(core, MARA)
}

pub(crate) fn own_domain_set(core: &Core) -> Result<(), CoreError> {
    imap::at_setup(core)?;
    gmail::pick_provider(&core.context(UPLINK)?, "fastmail")?;
    accept(core, TOMAS)
}

pub(crate) fn ines_set(core: &Core) -> Result<(), CoreError> {
    d27::ines(core)?;
    gmail::pick_provider(&core.context(UPLINK)?, "fastmail")?;
    accept(core, INES)
}
