//! What the later phases' states hold as already done (R-132): an archive
//! picked and read, a provider and new address, Move done, the new mailbox
//! signed in, and forwarding marked. Shared by the provider, move,
//! forwarding, notify, and retire states (D30 to D39).
//!
//! The plugin keeps no way to mark an IMAP copy done but the copy itself,
//! so Move to Fastmail runs it against the provider stand-in. It is quick
//! at `tiny` and `small`, and leaves D39's own log empty.

use std::collections::BTreeSet;
use std::path::PathBuf;

use freeorbit_core::{Core, CoreError};
use freeorbit_plugin_api::PluginError;
use freeorbit_uplink as gmail;
use gmail::{ItemState, MoveItem};

use super::new_provider::PASSWORD;
use super::scenarios::gmail_prepare_started;
use super::takeout::{write_file, zip_bytes};
use crate::stand_in::mailbox::{Config, Imap, MailboxStandIn};
use crate::DEFAULT_SEED;

const UPLINK: &str = freeorbit_uplink::ID;

pub(crate) fn other(message: impl ToString) -> CoreError {
    PluginError::Other(message.to_string()).into()
}

/// Write a Takeout zip of `files` into the app home as `name`, pick it on
/// Prepare, and read it.
pub(crate) fn read_zip(
    core: &Core,
    name: &str,
    files: &[(String, Vec<u8>)],
) -> Result<PathBuf, CoreError> {
    gmail_prepare_started(core)?;
    let path = core.data_dir().join(name);
    write_file(&path, &zip_bytes(files, DEFAULT_SEED).map_err(other)?).map_err(other)?;
    core.note_file(UPLINK, gmail::FILE_KEY, &path)?;
    gmail::read_takeout(&core.context(UPLINK)?, &mut || false)?;
    Ok(path)
}

/// Pick a provider and accept an address on Set up.
pub(crate) fn set_up(core: &Core, provider: &str, address: &str) -> Result<(), CoreError> {
    let ctx = core.context(UPLINK)?;
    gmail::pick_provider(&ctx, provider)?;
    match gmail::use_address(&ctx, address)?.refused {
        Some(refused) => Err(other(format!("{address}: {refused}"))),
        None => Ok(()),
    }
}

/// Save one Move item under `folder` in the app home, and run its job.
pub(crate) fn save(core: &Core, item: MoveItem, folder: &str) -> Result<PathBuf, CoreError> {
    let ctx = core.context(UPLINK)?;
    let dir = core.data_dir().join(folder);
    std::fs::create_dir_all(&dir)?;
    let target = match item {
        MoveItem::Mail => dir.join("mail.mbox"),
        MoveItem::Contacts => dir.join("contacts.vcf"),
        MoveItem::Calendar => dir.join("calendars"),
    };
    if item.saves_to_folder() {
        std::fs::create_dir_all(&target)?;
    }
    core.note_save_target(UPLINK, item.target(), &target, item.saves_to_folder())?;
    gmail::move_begin_save(&ctx, item)?;
    gmail::run_move_job(&ctx, item.job(), &mut || false)?;
    Ok(target)
}

/// The Gmail folders Move lists, and those ticked.
pub(crate) fn folders(core: &Core) -> Result<(Vec<String>, BTreeSet<String>), CoreError> {
    let state = gmail::move_state(&core.context(UPLINK)?, &core.jobs()?)?;
    let all = state.folders.iter().map(|f| f.name.clone()).collect();
    let ticked = state
        .folders
        .into_iter()
        .filter(|f| f.included)
        .map(|f| f.name)
        .collect();
    Ok((all, ticked))
}

/// Sign in to the provider stand-in at `port` as `user`, as Move's sign-in does.
pub(crate) fn sign_in(core: &Core, port: u16, user: &str) -> Result<(), CoreError> {
    core.approve_host(UPLINK, gmail::COPY_HOST_ID, "127.0.0.1", port)?;
    let (names, _) = folders(core)?;
    match gmail::copy_connect(&core.context(UPLINK)?, user, PASSWORD, &names)? {
        Some(refused) => Err(other(refused)),
        None => Ok(()),
    }
}

/// Copy `included` to the provider stand-in in one run of the copy job.
pub(crate) fn copy(core: &Core, included: &BTreeSet<String>) -> Result<(), CoreError> {
    let ctx = core.context(UPLINK)?;
    gmail::copy_begin(&ctx, included)?;
    gmail::run_copy_job(&ctx, &mut || false)?;
    Ok(())
}

/// A writable provider stand-in for `user`, with no fault (R-116).
pub(crate) fn provider_stand_in(user: &str) -> Result<MailboxStandIn, CoreError> {
    MailboxStandIn::start(Config::new(user, PASSWORD, Imap::Writable(None))).map_err(other)
}

/// Contacts and calendars saved under `scratch`, imported, and counted as
/// the provider shows them; skipped when the archive has none.
pub(crate) fn people_done(core: &Core, scratch: &str) -> Result<(), CoreError> {
    let ctx = core.context(UPLINK)?;
    let state = gmail::move_state(&ctx, &[])?;
    for (item, any) in [
        (MoveItem::Contacts, state.contacts > 0),
        (MoveItem::Calendar, !state.calendars.is_empty()),
    ] {
        if !any {
            gmail::move_mark(&ctx, item, ItemState::Skipped)?;
            continue;
        }
        save(core, item, scratch)?;
        gmail::move_mark(&ctx, item, ItemState::Imported)?;
        let saved = gmail::move_state(&ctx, &[])?;
        let count = match item {
            MoveItem::Contacts => saved.contacts_item.saved,
            _ => saved.calendar.saved,
        };
        gmail::move_set_count(&ctx, item, Some(count))?;
    }
    Ok(())
}

/// Move done as data (R-132). A provider the app writes to gets every
/// ticked folder copied and counted; one it cannot gets the file saved,
/// marked imported, and its count typed. Contacts and calendars as
/// `people_done`.
pub(crate) fn move_done(core: &Core, user: &str, scratch: &str) -> Result<(), CoreError> {
    let ctx = core.context(UPLINK)?;
    let state = gmail::move_state(&ctx, &[])?;
    if state.copy.is_some() {
        let server = provider_stand_in(user)?;
        sign_in(core, server.imap_port, user)?;
        copy(core, &folders(core)?.1)?;
        if let Some(problem) = gmail::copy_count(&ctx)? {
            return Err(other(problem));
        }
        for folder in gmail::move_state(&ctx, &[])?
            .copy
            .map(|c| c.folders)
            .unwrap_or_default()
        {
            if folder.counted.is_some_and(|n| n != folder.copied) {
                gmail::copy_accept(&ctx, &folder.name)?;
            }
        }
    } else {
        save(core, MoveItem::Mail, scratch)?;
        gmail::move_mark(&ctx, MoveItem::Mail, ItemState::Imported)?;
        let saved = gmail::move_state(&ctx, &[])?.mail.saved;
        gmail::move_set_count(&ctx, MoveItem::Mail, Some(saved))?;
    }
    people_done(core, scratch)
}

/// Sign in to D39 as Move's sign-in leaves it, and approve its SMTP for Tell.
/// The same mailbox signed in again keeps what was copied.
pub(crate) fn connect_new_mailbox(
    core: &Core,
    d39: &MailboxStandIn,
    user: &str,
) -> Result<(), CoreError> {
    let ctx = core.context(UPLINK)?;
    core.approve_host(UPLINK, gmail::COPY_HOST_ID, "127.0.0.1", d39.imap_port)?;
    if let Some(refused) = gmail::copy_connect(&ctx, user, PASSWORD, &[])? {
        return Err(other(refused));
    }
    core.approve_host(UPLINK, gmail::TELL_HOST_ID, "127.0.0.1", d39.smtp_port)?;
    Ok(())
}

/// Forwarding marked added, confirmed, and on, keeping a copy or not (GM-11).
pub(crate) fn forwarding_on(core: &Core, keep_copy: bool) -> Result<(), CoreError> {
    let ctx = core.context(UPLINK)?;
    let on = if keep_copy {
        gmail::ForwardStep::OnKeepingCopy
    } else {
        gmail::ForwardStep::OnNotKeeping
    };
    for step in [gmail::ForwardStep::Added, gmail::ForwardStep::Confirmed, on] {
        gmail::forward_step(&ctx, step)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    /// The 38e states that need Podman for D28's GreenMail, or are slow.
    pub(crate) const PODMAN_OR_SLOW: [&str; 6] = [
        "gmail-setup-own-domain-set",
        "gmail-move-imap-ready",
        "gmail-move-imap-copied",
        "gmail-forward-imap",
        "gmail-notify-imap",
        "gmail-move-copy-paused",
    ];

    fn new_names() -> Vec<&'static str> {
        [
            super::super::provider::NAMES,
            super::super::move_mail::states::NAMES,
            super::super::forwarding::states::NAMES,
            super::super::notify::states::NAMES,
            super::super::retire::states::NAMES,
        ]
        .concat()
    }

    #[test]
    fn every_38e_state_builds_and_opens_on_its_fixed_today() {
        for name in new_names() {
            assert_eq!(
                crate::scenarios::today_for(name),
                Some("2026-11-13"),
                "R-37: {name}"
            );
            if PODMAN_OR_SLOW.contains(&name) {
                continue;
            }
            let started = std::time::Instant::now();
            crate::scenarios::build(name);
            eprintln!("{name}: {:?}", started.elapsed());
        }
        assert_eq!(
            new_names().len(),
            64,
            "64 states, the shared names among them (38e2, 38e3), and gmail-provider-pick-dropped"
        );
    }

    /// Tomás's states start D28's GreenMail, and the paused copy reads D32
    /// large: `cargo test -p freeorbit-testdata podman_or_slow -- --ignored`
    #[test]
    #[ignore = "GreenMail for D28, and D32 large"]
    fn the_podman_or_slow_38e_states_build() {
        if !crate::greenmail::podman_available() {
            eprintln!("skipped: Podman is not installed, so there is no GreenMail");
            return;
        }
        for name in PODMAN_OR_SLOW {
            let started = std::time::Instant::now();
            crate::scenarios::build(name);
            eprintln!("{name}: {:?}", started.elapsed());
        }
    }
}
