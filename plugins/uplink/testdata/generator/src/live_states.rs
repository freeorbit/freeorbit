//! Journey points the app reads live, added for chunk 35i. Each signs in to
//! the screens' GreenMail on its fixed ports, so the sign-in a scenario keeps
//! still works when the app opens it. Each writes only to a mailbox user of
//! its own, so apps shooting at once do not change each other's counts.

use freeorbit_core::{Core, CoreError};
use freeorbit_plugin_api::PluginError;
use freeorbit_uplink as uplink;

use super::move_mail::{self, states::read_d32};
use super::prepared::{copy, folders, forwarding_on, move_done, read_zip, save, set_up};
use crate::greenmail::{Greenmail, PASSWORD, SCREEN_IMAP, SCREEN_SMTP, USER};
use crate::testkit::Scenario;

const UPLINK: &str = freeorbit_uplink::ID;
/// The mailbox users these scenarios write to, one each. Uplink's seed list
/// makes them in the screens' GreenMail, so the pool is these and no count
/// kept by hand elsewhere (MOD-377).
pub(crate) const COPIED_USER: &str = "copied@newmail.example.net";
pub(crate) const LIVE_WATCH_USER: &str = "watch-live@newmail.example.net";
pub(crate) const RUNNING_USER: &str = "running@newmail.example.net";
pub(crate) const OVERVIEW_RUNNING_USER: &str = "overview-running@newmail.example.net";
pub(crate) const MEDIA_COPY_USER: &str = "media-copy@newmail.example.net";

/// Every live Uplink scenario, in the order the screen list names them.
pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "gmail-imap-offered-live",
            about: "As gmail-imap-offered, with the screens' GreenMail up at 127.0.0.1:11143 serving DS-GM-28 small for a live Gmail sign-in on Prepare, as tomas.okafor@gmail.test with DS-GM-28's app password. Needs Podman.",
            states: &[],
            build: imap_offered_live,
        },
        Scenario {
            name: "gmail-copy-live",
            about: "As gmail-move-choosing (DS-GM-32 small, Fastmail), signed in to the screens' GreenMail as mara.lindqvist@newmail.example.net, before copying. Needs Podman.",
            states: &[],
            build: copy_live,
        },
        Scenario {
            name: "gmail-move-connect-live",
            about: "As gmail-move-choosing, with the screens' GreenMail up for a live sign-in on Move. Needs Podman.",
            states: &[],
            build: move_connect_live,
        },
        Scenario {
            name: "gmail-copied-live",
            about: "DS-GM-32 small: every ticked folder copied to its own GreenMail user; contacts saved, imported, and their count typed; calendars skipped. Ready to check the copy live. Needs Podman.",
            states: &[],
            build: copied_live,
        },
        Scenario {
            name: "gmail-copy-running-live",
            about: "DS-GM-32 small with only Inbox ticked, signed in through the stand-in's slow pass-through, so a copy started on screen is still running for the picture. Needs Podman.",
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
            name: "gmail-copy-fast-live",
            about: "As gmail-copy-running-live, as its own GreenMail user, signed in to GreenMail itself, so a copy runs at the server's own speed, for media/'s copying clip (D-APP-130). Needs Podman.",
            states: &[],
            build: |core| {
                screen(core)?;
                inbox_only_as(core, MEDIA_COPY_USER, SCREEN_IMAP)
            },
        },
        Scenario {
            name: "gmail-tell-live",
            about: "DS-GM-36 tiny read and scanned, Fastmail set up and Move done with contacts copied, and signed in to the screens' GreenMail, so Tell your contacts can send. Needs Podman.",
            states: &[],
            build: tell_live,
        },
        Scenario {
            name: "gmail-watch-live",
            about: "As gmail-watch-ready, signed in to its own GreenMail user, which got DS-GM-37's mail: Dropbox and Tidewater to review, Parkwise dismissed. Needs Podman.",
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

/// DS-GM-28's door: the screens' GreenMail gives DS-GM-28's Gmail login its own
/// password and mailbox (`mail_server_seed` in `uplink/mod.rs`).
fn imap_offered_live(core: &Core) -> Result<(), CoreError> {
    super::assess::imap::offered(core)?;
    screen(core)
}

/// Approve the screens' GreenMail (or `port`) and sign in as `user`.
fn connect(core: &Core, user: &str, port: u16) -> Result<(), CoreError> {
    core.approve_host(UPLINK, uplink::COPY_HOST_ID, "127.0.0.1", port)?;
    match uplink::copy_connect(&core.context(UPLINK)?, user, PASSWORD)? {
        Some(refused) => Err(other(refused)),
        None => Ok(()),
    }
}

fn copy_live(core: &Core) -> Result<(), CoreError> {
    screen(core)?;
    read_d32(core, move_mail::Profile::Small)?;
    connect(core, USER, SCREEN_IMAP)
}

fn move_connect_live(core: &Core) -> Result<(), CoreError> {
    read_d32(core, move_mail::Profile::Small)?;
    screen(core)
}

/// DS-GM-32 small read, Fastmail set up at `user`, and signed in as `user` at `port`.
fn signed_in_as(core: &Core, user: &str, port: u16) -> Result<(), CoreError> {
    read_d32(core, move_mail::Profile::Small)?;
    set_up(core, "fastmail", user)?;
    connect(core, user, port)?;
    core.set_journey_place(UPLINK, "move", "")?;
    Ok(())
}

/// The check as gm-move-check-imap draws it: mail copied, contacts imported
/// with their count typed, and calendars skipped (Q-115).
fn copied_live(core: &Core) -> Result<(), CoreError> {
    screen(core)?;
    signed_in_as(core, COPIED_USER, SCREEN_IMAP)?;
    copy(core, &folders(core)?.1)?;
    save(core, uplink::MoveItem::Contacts, move_mail::SCRATCH_D32)?;
    let ctx = core.context(UPLINK)?;
    uplink::move_mark(
        &ctx,
        uplink::MoveItem::Contacts,
        uplink::ItemState::Imported,
    )?;
    let contacts = uplink::move_state(&ctx, &[])?.contacts_item.saved;
    uplink::move_set_count(&ctx, uplink::MoveItem::Contacts, Some(contacts))?;
    uplink::move_mark(&ctx, uplink::MoveItem::Calendar, uplink::ItemState::Skipped)?;
    Ok(())
}

fn copy_running_live(core: &Core) -> Result<(), CoreError> {
    running_as(core, RUNNING_USER)
}

/// Signed in through the stand-in's slow pass-through as test user `user`,
/// so a copy started on screen is still running for the picture.
fn running_as(core: &Core, user: &str) -> Result<(), CoreError> {
    screen(core)?;
    crate::stand_in::start().map_err(other)?;
    inbox_only_as(core, user, crate::stand_in::SLOW_IMAP)?;
    // The stand-in must be up when the app opens, to carry the copy.
    crate::stand_in::use_stand_in(core)
}

/// Signed in as mailbox user `user` at `port`, with only Inbox ticked: it is
/// always there, so each new app session adds to it. A folder the sign-in
/// planned as new would exist after the first session and fail in the next.
fn inbox_only_as(core: &Core, user: &str, port: u16) -> Result<(), CoreError> {
    signed_in_as(core, user, port)?;
    let ctx = core.context(UPLINK)?;
    for folder in folders(core)?.0 {
        if folder != "Inbox" {
            uplink::move_choose(&ctx, "folder", &folder, false)?;
        }
    }
    Ok(())
}

/// DS-GM-36 tiny with Move done, signed in to the screens' GreenMail as `USER`.
fn tell_live(core: &Core) -> Result<(), CoreError> {
    screen(core)?;
    let profile = super::notify::Profile::Tiny;
    read_zip(
        core,
        &format!("Takeout-d36-{}.zip", profile.name()),
        &super::notify::files(profile, crate::DEFAULT_SEED),
    )?;
    crate::read_scan(&core.context(UPLINK)?, &mut || false)?;
    set_up(core, "fastmail", USER)?;
    move_done(core, USER, super::notify::states::SCRATCH)?;
    core.approve_host(UPLINK, uplink::COPY_HOST_ID, "127.0.0.1", SCREEN_IMAP)?;
    if let Some(refused) = uplink::copy_connect(&core.context(UPLINK)?, USER, PASSWORD)? {
        return Err(other(refused));
    }
    core.approve_host(UPLINK, uplink::TELL_HOST_ID, "127.0.0.1", SCREEN_SMTP)?;
    core.set_journey_place(UPLINK, "accounts", "contacts")?;
    Ok(())
}

/// `gmail-watch-ready` at the screens' GreenMail: DS-GM-37's mail delivered to
/// its own user, checked, and N3 dismissed (GM-21).
fn watch_live(core: &Core) -> Result<(), CoreError> {
    screen(core)?;
    let user = LIVE_WATCH_USER;
    crate::updates::midway(core)?;
    set_up(core, "fastmail", user)?;
    move_done(core, user, super::retire::states::SCRATCH)?;
    forwarding_on(core, true)?;
    let ctx = core.context(UPLINK)?;
    core.approve_host(UPLINK, uplink::COPY_HOST_ID, "127.0.0.1", SCREEN_IMAP)?;
    if let Some(refused) = uplink::copy_connect(&ctx, user, PASSWORD)? {
        return Err(other(refused));
    }
    let (now, _) = super::retire::inbox_later(user);
    for raw in now {
        crate::greenmail::deliver(SCREEN_SMTP, user, &String::from_utf8_lossy(&raw))
            .map_err(other)?;
    }
    uplink::run_watch_job(&ctx, &mut || false)?;
    uplink::watch_decide(&ctx, super::retire::states::N3, false)?;
    core.set_journey_place(UPLINK, "finish", "watch")?;
    Ok(())
}
