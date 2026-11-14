//! `gmail-move-copy-frozen` (R-GM-159, R-GM-160): DS-GM-32 `small`'s copy held by the
//! provider stand-in at 62% of the selected copies, with no sleep. The build
//! checks the rows while it is held, then pauses the copy there, since the
//! app pauses a running job when it starts and the stand-in ends with the
//! build.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use freeorbit_core::{Core, CoreError};
use freeorbit_plugin_api::JobRun;
use freeorbit_uplink as gmail;
use gmail::{FolderState, MoveItem};

use super::states::choosing;
use super::{hold_at, HOLD_FOLDER, HOLD_PERCENT, SCRATCH_D32, UNTICKED};
use crate::stand_in::mailbox::{Config, Hold, Imap, MailboxStandIn};
use crate::uplink::new_provider::{MARA, PASSWORD};
use crate::uplink::prepared::{copy, folders, other, save, sign_in};
use crate::DEFAULT_SEED;

const UPLINK: &str = freeorbit_uplink::ID;
/// Where the app copies Archived at a provider with an Archive folder.
const ARCHIVE_AT_PROVIDER: &str = "Archive";

/// The provider stand-in for `gmail-move-copy-frozen`: DS-GM-32 `small`'s, with
/// `hold` on Archived's folder there (R-GM-159).
fn hold_stand_in(destination: &str) -> Result<MailboxStandIn, CoreError> {
    let mut config = Config::new(MARA, PASSWORD, Imap::Writable(None));
    config.hold = Some(Hold {
        folder: destination.to_owned(),
        at: hold_at(DEFAULT_SEED),
    });
    MailboxStandIn::start(config).map_err(other)
}

/// How long a build waits for the copy to reach the hold before it fails.
const HOLD_LIMIT: Duration = Duration::from_secs(120);

/// `gmail-move-copy-frozen`: contacts written, Inbox copied, then every other
/// selected folder copied until `hold` holds Archived at 62% of the copies.
/// The rows are checked while it is held (R-GM-160), then the copy is paused
/// there and the stand-in released. The stand-in is returned.
pub(crate) fn copy_frozen(core: &Core) -> Result<MailboxStandIn, CoreError> {
    choosing(core)?;
    save(core, MoveItem::Contacts, SCRATCH_D32)?;
    let server = hold_stand_in(ARCHIVE_AT_PROVIDER)?;
    sign_in(core, server.imap_port, MARA)?;
    let ctx = core.context(UPLINK)?;
    let held = gmail::move_state(&ctx, &[])?
        .copy
        .and_then(|c| c.folders.into_iter().find(|f| f.name == HOLD_FOLDER))
        .and_then(|f| f.destination);
    if held.as_deref() != Some(ARCHIVE_AT_PROVIDER) {
        return Err(other(format!("Archived goes to {held:?} at the provider")));
    }
    copy(core, &BTreeSet::from(["Inbox".to_owned()]))?;
    gmail::copy_begin(&ctx, &folders(core)?.1)?;
    let pause = AtomicBool::new(false);
    let run = std::thread::scope(|scope| {
        let job = scope.spawn(|| -> Result<JobRun, CoreError> {
            let ctx = core.context(UPLINK)?;
            Ok(gmail::run_copy_job(&ctx, &mut || {
                pause.load(Ordering::SeqCst)
            })?)
        });
        let reached = server.wait_held(HOLD_LIMIT);
        let rows = reached.then(|| frozen_rows(core));
        pause.store(true, Ordering::SeqCst);
        server.release();
        let run = job.join().map_err(|_| other("the copy job panicked"))?;
        match rows {
            None => Err(other("the copy never reached the hold (R-GM-160)")),
            Some(rows) => rows.and(run),
        }
    })?;
    if run != JobRun::Paused {
        return Err(other("the copy finished instead of pausing at the hold"));
    }
    core.add_paused_job(
        UPLINK,
        gmail::COPY_JOB_KIND,
        gmail::COPY_JOB_TITLE,
        gmail::MOVE_JOB_PART,
    )?;
    frozen_share(core)?;
    core.set_journey_place(UPLINK, "move", "")?;
    Ok(server)
}

/// The rows `gmail-move-copy-frozen` holds while it is held: Inbox copied,
/// Spam and Trash left out, every other folder copying (R-GM-160).
fn frozen_rows(core: &Core) -> Result<(), CoreError> {
    let copy = gmail::move_state(&core.context(UPLINK)?, &[])?
        .copy
        .ok_or_else(|| other("Fastmail is copied over IMAP"))?;
    for folder in copy.folders {
        let want = match folder.name.as_str() {
            "Inbox" => FolderState::Copied,
            name if UNTICKED.contains(&name) => FolderState::LeftOut,
            _ => FolderState::Copying,
        };
        if folder.state != want {
            return Err(other(format!(
                "{} is {:?} at the hold, not {want:?} (R-GM-160)",
                folder.name, folder.state
            )));
        }
    }
    Ok(())
}

/// The share of the selected copies the paused copy shows, which must read
/// 62% (R-GM-160).
pub(crate) fn frozen_share(core: &Core) -> Result<u64, CoreError> {
    let copy = gmail::move_state(&core.context(UPLINK)?, &core.jobs()?)?
        .copy
        .ok_or_else(|| other("Fastmail is copied over IMAP"))?;
    let copied: u64 = copy
        .folders
        .iter()
        .filter(|f| f.included)
        .map(|f| f.copied)
        .sum();
    let share = (copied * 100 + copy.copies / 2) / copy.copies.max(1);
    if share != HOLD_PERCENT {
        return Err(other(format!(
            "the copy shows {share}%, not {HOLD_PERCENT}% (R-GM-160)"
        )));
    }
    Ok(share)
}
