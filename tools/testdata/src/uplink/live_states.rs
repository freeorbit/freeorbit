//! Journey points the app reads live, added for chunk 35i. Each signs in to
//! the screens' GreenMail on its fixed ports, so the sign-in a scenario keeps
//! still works when the app opens it. Each writes only to a mailbox user of
//! its own, so apps shooting at once do not change each other's counts.

use freeorbit_core::{Core, CoreError};
use freeorbit_plugin_api::PluginError;
use freeorbit_uplink as gmail;

use super::journey_states::notify_ready;
use super::mail_server_states::{begin, copy_ready, every_folder};
use super::scenarios::{gmail_checklist_mixed, gmail_move_imap_ready};
use super::stragglers;
use crate::greenmail::{test_user, Greenmail, PASSWORD, SCREEN_IMAP, SCREEN_SMTP, USER};
use crate::scenarios::Scenario;

const UPLINK: &str = freeorbit_uplink::ID;
/// The test users these scenarios write to, after the ones plugin tests take.
const COPIED_USER: usize = 28;
const WATCH_USER: usize = 29;
const RUNNING_USER: usize = 30;
const OVERVIEW_RUNNING_USER: usize = 31;

pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "gmail-imap-offered-live",
            about: "As gmail-imap-offered, with the screens' GreenMail up at 127.0.0.1:11143 serving D28 small for a live Gmail sign-in on Prepare, as tomas.okafor@gmail.test with D28's app password. Needs Podman.",
            states: &[],
            build: imap_offered_live,
        },
        Scenario {
            name: "gmail-copy-live",
            about: "The tiny archive read, Fastmail picked, and signed in to the screens' GreenMail, before copying. Needs Podman.",
            states: &[],
            build: copy_live,
        },
        Scenario {
            name: "gmail-move-connect-live",
            about: "As gmail-move-imap-ready, with the screens' GreenMail up for a live sign-in on Move. Needs Podman.",
            states: &[],
            build: move_connect_live,
        },
        Scenario {
            name: "gmail-copied-live",
            about: "Every folder copied to its own GreenMail user, ready to check the copy live. Needs Podman.",
            states: &[],
            build: copied_live,
        },
        Scenario {
            name: "gmail-copy-running-live",
            about: "Signed in through the stand-in's slow pass-through, so a copy started on screen is still running for the picture. Needs Podman.",
            states: &[],
            build: copy_running_live,
        },
        Scenario {
            name: "gmail-overview-running-live",
            about: "As gmail-copy-running-live, as its own GreenMail user, so the overview's copy runs apart from Move's. Needs Podman.",
            states: &[],
            build: |core| running_as(core, OVERVIEW_RUNNING_USER),
        },
        Scenario {
            name: "gmail-tell-live",
            about: "Fastmail, contacts imported, and signed in to the screens' GreenMail, so Tell your contacts can send. Needs Podman.",
            states: &[],
            build: tell_live,
        },
        Scenario {
            name: "gmail-watch-live",
            about: "Fastmail, signed in to its own GreenMail user, on the watch step with forwarded senders to review and one dismissed. Needs Podman.",
            states: &[],
            build: watch_live,
        },
    ]
}

fn other(message: impl ToString) -> CoreError {
    PluginError::Other(message.to_string()).into()
}

fn screen(core: &Core) -> Result<(), CoreError> {
    Greenmail::use_screen(core.data_dir()).map_err(other)
}

/// D28's door: the screens' GreenMail gives D28's Gmail login its own
/// password and mailbox (`mail_server_seed` in `uplink/mod.rs`).
fn imap_offered_live(core: &Core) -> Result<(), CoreError> {
    super::assess::imap::offered(core)?;
    screen(core)
}

fn copy_live(core: &Core) -> Result<(), CoreError> {
    screen(core)?;
    copy_ready(core, SCREEN_IMAP)
}

fn move_connect_live(core: &Core) -> Result<(), CoreError> {
    gmail_move_imap_ready(core)?;
    screen(core)
}

/// Signed in as `user` at `port`, with the tiny archive read and Fastmail picked.
fn signed_in_as(core: &Core, user: &str, port: u16) -> Result<(), CoreError> {
    super::scenarios::note_archive(core, super::takeout::Profile::Tiny)?;
    let ctx = core.context(UPLINK)?;
    gmail::read_takeout(&ctx, &mut || false)?;
    gmail::pick_provider(&ctx, "fastmail")?;
    gmail::use_address(&ctx, user)?;
    core.approve_host(UPLINK, gmail::COPY_HOST_ID, "127.0.0.1", port)?;
    let names: Vec<String> = super::mail_server_states::folders(core)?
        .into_iter()
        .map(|f| f.name)
        .collect();
    if let Some(refused) = gmail::copy_connect(&ctx, user, PASSWORD, &names)? {
        return Err(other(refused));
    }
    core.set_journey_place(UPLINK, "move", "")?;
    Ok(())
}

fn copied_live(core: &Core) -> Result<(), CoreError> {
    screen(core)?;
    signed_in_as(core, &test_user(COPIED_USER), SCREEN_IMAP)?;
    begin(core, every_folder(core)?)?;
    gmail::run_copy_job(&core.context(UPLINK)?, &mut || false)?;
    Ok(())
}

fn copy_running_live(core: &Core) -> Result<(), CoreError> {
    running_as(core, RUNNING_USER)
}

/// Signed in through the stand-in's slow pass-through as test user `user`,
/// so a copy started on screen is still running for the picture.
fn running_as(core: &Core, user: usize) -> Result<(), CoreError> {
    screen(core)?;
    crate::stand_in::start().map_err(other)?;
    signed_in_as(core, &test_user(user), crate::stand_in::SLOW_IMAP)?;
    // Inbox only: it is always there, so each new app session adds to it. A
    // folder the sign-in planned as new would exist after the first session
    // and fail in the next.
    let ctx = core.context(UPLINK)?;
    for folder in super::mail_server_states::folders(core)? {
        if folder.name != "Inbox" {
            gmail::move_choose(&ctx, "folder", &folder.name, false)?;
        }
    }
    // The stand-in must be up when the app opens, to carry the copy.
    crate::stand_in::use_stand_in(core)
}

fn tell_live(core: &Core) -> Result<(), CoreError> {
    screen(core)?;
    notify_ready(core)?;
    let ctx = core.context(UPLINK)?;
    core.approve_host(UPLINK, gmail::COPY_HOST_ID, "127.0.0.1", SCREEN_IMAP)?;
    if let Some(refused) = gmail::copy_connect(&ctx, USER, PASSWORD, &[])? {
        return Err(other(refused));
    }
    core.approve_host(UPLINK, gmail::TELL_HOST_ID, "127.0.0.1", SCREEN_SMTP)?;
    core.set_journey_place(UPLINK, "accounts", "contacts")?;
    Ok(())
}

fn watch_live(core: &Core) -> Result<(), CoreError> {
    screen(core)?;
    let user = test_user(WATCH_USER);
    gmail_checklist_mixed(core)?;
    let ctx = core.context(UPLINK)?;
    gmail::pick_provider(&ctx, "fastmail")?;
    if let Some(message) = gmail::use_address(&ctx, &user)?.refused {
        return Err(other(message));
    }
    core.approve_host(UPLINK, gmail::COPY_HOST_ID, "127.0.0.1", SCREEN_IMAP)?;
    if let Some(refused) = gmail::copy_connect(&ctx, &user, PASSWORD, &[])? {
        return Err(other(refused));
    }
    for (n, straggler) in stragglers::mix().iter().enumerate() {
        let raw = stragglers::forwarded(straggler, n, &user);
        crate::greenmail::deliver(SCREEN_SMTP, &user, &raw).map_err(other)?;
    }
    gmail::run_watch_job(&ctx, &mut || false)?;
    gmail::watch_decide(&ctx, "quill-mark.test", false)?;
    core.set_journey_place(UPLINK, "finish", "watch")?;
    Ok(())
}
