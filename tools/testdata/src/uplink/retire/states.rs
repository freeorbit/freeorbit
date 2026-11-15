//! The `gmail-watch-`, `gmail-retire-`, and `gmail-finished-` states of
//! `retire/states.md`: Mara on `gmail-updates-midway` (DS-GM-23 `tiny`) with DS-GM-39
//! `inbox-later`, from an empty app home, AI off, no model, fixed today
//! 2026-11-13. Prepare, Move, and forwarding are held as done (R-GM-132).

use freeorbit_core::{Core, CoreError};
use freeorbit_uplink as gmail;

use super::{newer_takeout, NEWER_STAMP};
use crate::scenarios::Scenario;
use crate::stand_in::mailbox::MailboxStandIn;
use crate::uplink::new_provider::{self, Script, MARA};
use crate::uplink::prepared::{connect_new_mailbox, forwarding_on, move_done, other, set_up};
use crate::uplink::takeout::{write_file, zip_bytes};
use crate::DEFAULT_SEED;

const UPLINK: &str = freeorbit_uplink::ID;
/// Where Move's files go in these states (R-GM-122).
pub const SCRATCH: &str = "DLPH-D37-SCRATCH";
/// The accepted, accepted-and-done, and dismissed senders of `gmail-watch-decided`.
pub const N2: &str = "dropbox.com";
pub const N3: &str = "parkwise.test";
pub const N6: &str = "tidewater-tickets.test";

/// Every state here, which open on the fixed today.
#[cfg(test)]
pub const NAMES: &[&str] = &[
    "gmail-watch-ready",
    "gmail-watch-proposals",
    "gmail-watch-decided",
    "gmail-watch-unreadable",
    "gmail-watch-newer-takeout",
    "gmail-watch-stopped",
    "gmail-retire-start",
    "gmail-retire-start-two-new",
    "gmail-retire-dormant-chosen",
    "gmail-retire-backed-up",
    "gmail-retire-backup-skipped",
    "gmail-retire-delete-warned",
    "gmail-retire-nothing-left",
    "gmail-finished-kept-dormant",
    "gmail-finished-delete-started",
    "gmail-finished-dormant-proton",
];

/// Uplink's retire scenarios, each a state its test-data spec names.
pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "gmail-watch-ready",
            about: "gmail-updates-midway with Fastmail set up, Move done, and forwarding marked on; DS-GM-39 inbox-later holds DS-GM-37's mail. Monitor not opened.",
            states: &["gmail-watch-ready"],
            build: |core| ready(core, Script::InboxLater).map(drop),
        },
        Scenario {
            name: "gmail-watch-proposals",
            about: "From gmail-watch-ready: Monitor opened and DS-GM-39 read; Dropbox, Parkwise, and Tidewater proposed, none decided.",
            states: &["gmail-watch-proposals"],
            build: |core| proposals(core).map(drop),
        },
        Scenario {
            name: "gmail-watch-decided",
            about: "From gmail-watch-proposals: Dropbox accepted (to do), Tidewater accepted and marked done, Parkwise dismissed.",
            states: &["gmail-watch-decided"],
            build: |core| decided(core).map(drop),
        },
        Scenario {
            name: "gmail-watch-unreadable",
            about: "As gmail-watch-ready with DS-GM-39 proton: Proton set up, mail saved as a file and marked imported. No Inbox to read; the newer-Takeout line shows.",
            states: &["gmail-watch-unreadable"],
            build: unreadable,
        },
        Scenario {
            name: "gmail-watch-newer-takeout",
            about: "From gmail-watch-unreadable: DS-GM-37 newer-takeout read in Monitor, its proposals listed. The first archive is unchanged.",
            states: &["gmail-watch-newer-takeout"],
            build: newer,
        },
        Scenario {
            name: "gmail-watch-stopped",
            about: "From gmail-watch-decided: watching stopped on this step.",
            states: &["gmail-watch-stopped"],
            build: stopped,
        },
        Scenario {
            name: "gmail-retire-start",
            about: "DS-GM-38 from gmail-watch-decided: Retire open, backup not marked, 8 services to do, forwarding on.",
            states: &["gmail-retire-start"],
            build: start,
        },
        Scenario {
            name: "gmail-retire-start-two-new",
            about: "DS-GM-38 two-new, from gmail-watch-proposals with only Parkwise dismissed: Retire open, backup not marked, 7 services to do, forwarding on. The watch shows Dropbox and Tidewater to review.",
            states: &["gmail-retire-start-two-new"],
            build: |core| start_two_new(core).map(drop),
        },
        Scenario {
            name: "gmail-retire-dormant-chosen",
            about: "From gmail-retire-start-two-new: the final backup marked done, keep dormant selected and not finished. Dropbox and Tidewater still to review.",
            states: &["gmail-retire-dormant-chosen"],
            build: dormant_chosen,
        },
        Scenario {
            name: "gmail-retire-backed-up",
            about: "From gmail-retire-start: the final backup marked done.",
            states: &["gmail-retire-backed-up"],
            build: backed_up,
        },
        Scenario {
            name: "gmail-retire-backup-skipped",
            about: "From gmail-retire-start: skipping the backup confirmed.",
            states: &["gmail-retire-backup-skipped"],
            build: backup_skipped,
        },
        Scenario {
            name: "gmail-retire-delete-warned",
            about: "From gmail-retire-backed-up: choose delete on screen for the warning and Confirm; the choice is screen memory until confirmed.",
            states: &["gmail-retire-delete-warned"],
            build: backed_up,
        },
        Scenario {
            name: "gmail-retire-nothing-left",
            about: "DS-GM-38 none-left: every service handled, the backup done, 0 to do.",
            states: &["gmail-retire-nothing-left"],
            build: nothing_left,
        },
        Scenario {
            name: "gmail-finished-kept-dormant",
            about: "From gmail-retire-backed-up: Gmail kept dormant and the journey finished; watching and forwarding still on.",
            states: &["gmail-finished-kept-dormant"],
            build: kept_dormant,
        },
        Scenario {
            name: "gmail-finished-delete-started",
            about: "From gmail-retire-backed-up: delete confirmed and the journey finished, saying deletion was started on Google; watching on, nothing new to review.",
            states: &["gmail-finished-delete-started"],
            build: delete_started,
        },
        Scenario {
            name: "gmail-finished-dormant-proton",
            about: "As gmail-finished-kept-dormant, built from gmail-watch-unreadable: Proton, the backup done, Gmail kept dormant, and the journey finished. The watch offers a newer Takeout.",
            states: &["gmail-finished-dormant-proton"],
            build: dormant_proton,
        },
    ]
}

/// `gmail-updates-midway`, with Prepare, Move, and forwarding done, and DS-GM-39
/// signed in under `script` (none for `proton`).
pub(crate) fn ready(core: &Core, script: Script) -> Result<Option<MailboxStandIn>, CoreError> {
    crate::uplink::updates::midway(core)?;
    let provider = if script == Script::Proton {
        "proton"
    } else {
        "fastmail"
    };
    set_up(core, provider, MARA)?;
    move_done(core, MARA, SCRATCH)?;
    forwarding_on(core, true)?;
    let d39 = new_provider::start(script, MARA).map_err(other)?;
    if let Some(server) = &d39 {
        connect_new_mailbox(core, server, MARA)?;
    }
    core.set_journey_place(UPLINK, "finish", "watch")?;
    Ok(d39)
}

pub(crate) fn proposals(core: &Core) -> Result<Option<MailboxStandIn>, CoreError> {
    let d39 = ready(core, Script::InboxLater)?;
    gmail::run_watch_job(&core.context(UPLINK)?, &mut || false)?;
    Ok(d39)
}

pub(crate) fn decided(core: &Core) -> Result<Option<MailboxStandIn>, CoreError> {
    let d39 = proposals(core)?;
    let ctx = core.context(UPLINK)?;
    gmail::watch_decide(&ctx, N2, true)?;
    gmail::watch_decide(&ctx, N6, true)?;
    gmail::set_status(&ctx, N6, "done")?;
    gmail::watch_decide(&ctx, N3, false)?;
    if let Some(server) = &d39 {
        server.release_later();
    }
    Ok(d39)
}

fn unreadable(core: &Core) -> Result<(), CoreError> {
    ready(core, Script::Proton)?;
    Ok(())
}

fn newer(core: &Core) -> Result<(), CoreError> {
    unreadable(core)?;
    let path = core
        .data_dir()
        .join(format!("takeout-{NEWER_STAMP}-001.zip"));
    write_file(
        &path,
        &zip_bytes(&newer_takeout(DEFAULT_SEED), DEFAULT_SEED).map_err(other)?,
    )
    .map_err(other)?;
    core.note_file(UPLINK, gmail::WATCH_FILE_KEY, &path)?;
    gmail::run_watch_takeout_job(&core.context(UPLINK)?, &mut || false)?;
    Ok(())
}

fn stopped(core: &Core) -> Result<(), CoreError> {
    decided(core)?;
    gmail::watch_set_stopped(&core.context(UPLINK)?, true, &[])?;
    Ok(())
}

pub(crate) fn start(core: &Core) -> Result<(), CoreError> {
    decided(core)?;
    core.set_journey_place(UPLINK, "finish", "retire")?;
    Ok(())
}

/// DS-GM-38 `two-new`: the proposals with only N3 dismissed, and Retire open.
pub(crate) fn start_two_new(core: &Core) -> Result<Option<MailboxStandIn>, CoreError> {
    let d39 = proposals(core)?;
    gmail::watch_decide(&core.context(UPLINK)?, N3, false)?;
    if let Some(server) = &d39 {
        server.release_later();
    }
    core.set_journey_place(UPLINK, "finish", "retire")?;
    Ok(d39)
}

/// Keep dormant is the choice Retire opens on, so only the backup is marked.
fn dormant_chosen(core: &Core) -> Result<(), CoreError> {
    let _d39 = start_two_new(core)?;
    gmail::set_backup(&core.context(UPLINK)?, gmail::BackupState::Done)?;
    Ok(())
}

fn backed_up(core: &Core) -> Result<(), CoreError> {
    start(core)?;
    gmail::set_backup(&core.context(UPLINK)?, gmail::BackupState::Done)?;
    Ok(())
}

fn backup_skipped(core: &Core) -> Result<(), CoreError> {
    start(core)?;
    gmail::set_backup(&core.context(UPLINK)?, gmail::BackupState::Skipped)?;
    Ok(())
}

/// Every row still to do marked done, as DS-GM-38 `none-left` has it.
pub(crate) fn handle_all(core: &Core, leave: &[&str]) -> Result<(), CoreError> {
    let ctx = core.context(UPLINK)?;
    for row in gmail::scan_status(&ctx, None)?.services {
        if row.status == gmail::ServiceStatus::Todo && !leave.contains(&row.organization.as_str()) {
            gmail::set_status(&ctx, &row.organization, "done")?;
        }
    }
    Ok(())
}

fn nothing_left(core: &Core) -> Result<(), CoreError> {
    start(core)?;
    handle_all(core, &[])?;
    gmail::set_backup(&core.context(UPLINK)?, gmail::BackupState::Done)?;
    Ok(())
}

fn kept_dormant(core: &Core) -> Result<(), CoreError> {
    backed_up(core)?;
    gmail::retire(&core.context(UPLINK)?, gmail::RetireChoice::Dormant)?;
    Ok(())
}

fn delete_started(core: &Core) -> Result<(), CoreError> {
    backed_up(core)?;
    gmail::retire(&core.context(UPLINK)?, gmail::RetireChoice::Deleted)?;
    Ok(())
}

/// DS-GM-38 `proton` kept dormant: `gmail-finished-dormant-proton`.
pub(crate) fn dormant_proton(core: &Core) -> Result<(), CoreError> {
    unreadable(core)?;
    let ctx = core.context(UPLINK)?;
    gmail::set_backup(&ctx, gmail::BackupState::Done)?;
    gmail::retire(&ctx, gmail::RetireChoice::Dormant)?;
    core.set_journey_place(UPLINK, "finish", "retire")?;
    Ok(())
}
