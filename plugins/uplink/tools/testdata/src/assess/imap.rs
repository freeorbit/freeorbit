//! DS-GM-28, the IMAP door (GM-26), and its `gmail-imap-` states. The Gmail
//! IMAP stand-in is the in-process mailbox stand-in, read-only, started for
//! the state with one user, Tomás, whose one accepted password is the fake
//! app password (R-GM-30). It serves DS-GM-27's mail for the same profile,
//! addressed to Tomás, so both doors give the same counts and scan rows.
//!
//! The stand-in gives these folders no special-use flags and has no
//! `X-GM-EXT-1`, so the folders carry Gmail's own `[Gmail]/` names, which
//! the plugin reads as labels.
//! DS-GM-23 has no user labels, so there are no label folders. Scenarios keep
//! passwords in memory, so the app shows a built state as signed out.
//!
//! The shared and screens' GreenMail serve DS-GM-28 `small` for the same login
//! and password (`mail_server_seed` in `uplink/mod.rs`), so
//! `gmail-imap-offered-live` and `pnpm try gmail-imap-offered` sign in live.

use freeorbit_core::{Core, CoreError};
use freeorbit_plugin_api::PluginError;
use freeorbit_uplink as uplink;

use super::{mbox, messages, place, Owner, Place, Profile};
use crate::greenmail;
use crate::scenarios::gmail_prepare_started;
use crate::stand_in::mailbox::{Config, Imap, MailboxStandIn};
use crate::testkit::Scenario;
use crate::DEFAULT_SEED;

const UPLINK: &str = freeorbit_uplink::ID;
/// Tomás's Gmail, the one user of DS-GM-28's stand-in.
pub const USER: &str = "tomas.okafor@gmail.test";
/// The one app password the stand-in accepts. A fake not in a real
/// secret's shape (R-GM-30), and the app-password canary (R-GM-21, R-GM-99).
pub const PASSWORD: &str = "DLPH-D28-CANARY-APPPW-1";
/// The wrong password `gmail-imap-refused` tries.
pub const WRONG_PASSWORD: &str = "dlph-d28-wrong-password";
/// Every folder, made even when empty (RFC 6154 names as Gmail gives them).
pub const FOLDERS: [&str; 8] = [
    "INBOX",
    "[Gmail]/All Mail",
    "[Gmail]/Sent Mail",
    "[Gmail]/Drafts",
    "[Gmail]/Spam",
    "[Gmail]/Trash",
    "[Gmail]/Starred",
    "[Gmail]/Important",
];

/// The folders one message of DS-GM-27 sits in over IMAP. Spam and Trash are not
/// in All Mail, as in Gmail.
fn folders_of(at: Place) -> &'static [&'static str] {
    match at {
        Place::Inbox => &["INBOX", "[Gmail]/All Mail"],
        Place::Spam => &["[Gmail]/Spam"],
        Place::Trash => &["[Gmail]/Trash"],
        Place::Drafts => &["[Gmail]/Drafts", "[Gmail]/All Mail"],
    }
}

/// Each `(folder, flags, raw message)` to append, for a DS-GM-28 profile: `tiny`,
/// `small`, or `large`.
pub fn mailbox(profile: Profile, seed: u64) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    for message in messages(profile, seed) {
        let raw = String::from_utf8_lossy(&mbox(std::slice::from_ref(&message), Owner::Tomas))
            .into_owned();
        // The mbox `From ` line is Takeout's, not part of the message.
        let raw = raw
            .split_once('\n')
            .map_or(raw.clone(), |(_, rest)| rest.to_owned());
        for folder in folders_of(place(&message)) {
            out.push(((*folder).to_owned(), "\\Seen".to_owned(), raw.clone()));
        }
    }
    out
}

/// Messages per folder, as the stand-in counts them.
pub fn folder_counts(profile: Profile, seed: u64) -> Vec<(&'static str, u64)> {
    let filled = mailbox(profile, seed);
    FOLDERS
        .iter()
        .map(|folder| {
            let n = filled.iter().filter(|(f, _, _)| f == folder).count() as u64;
            (*folder, n)
        })
        .collect()
}

/// Fill Tomás's mailbox on a running GreenMail, for the screens'.
pub fn seed(port: u16, profile: Profile) -> Result<(), String> {
    greenmail::fill(
        port,
        USER,
        PASSWORD,
        &FOLDERS,
        &mailbox(profile, DEFAULT_SEED),
    )
}

/// Uplink's assess scenarios over IMAP, each a state its test-data spec names.
pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "gmail-imap-offered",
            about: "As Tomás, Prepare's Bring in your mail is open with nothing typed. Choose IMAP on screen. Connecting needs DS-GM-28's stand-in, which only the gmail-imap- states start.",
            states: &["gmail-imap-offered"],
            build: offered,
        },
        Scenario {
            name: "gmail-imap-refused",
            about: "From gmail-imap-offered: one wrong password was tried against DS-GM-28's stand-in and refused. The refusal is screen memory, so the screen shows offered with the server approved.",
            states: &["gmail-imap-refused"],
            build: refused,
        },
        Scenario {
            name: "gmail-imap-connected",
            about: "Tomás connected to DS-GM-28 small with the fake app password; the folders and counts are read, and the summary is shown. Scenarios keep no password, so the app shows Gmail signed out.",
            states: &["gmail-imap-connected"],
            build: connected,
        },
        Scenario {
            name: "gmail-imap-scanned",
            about: "From gmail-imap-connected: the summary was continued and the scan finished over IMAP. Move's contacts and calendar are not started.",
            states: &["gmail-imap-scanned"],
            build: scanned,
        },
        Scenario {
            name: "gmail-imap-disconnected",
            about: "From gmail-imap-scanned: disconnected, so the password is gone and the scan rows stay.",
            states: &["gmail-imap-disconnected"],
            build: disconnected,
        },
        Scenario {
            name: "gmail-imap-over-takeout",
            about: "As Tomás: his DS-GM-28 Takeout (small) is read, then Gmail is connected to DS-GM-28 small. Mail counts come from IMAP, and the Takeout is forgotten at once.",
            states: &["gmail-imap-over-takeout"],
            build: over_takeout,
        },
        Scenario {
            name: "gmail-imap-at-setup",
            about: "From gmail-imap-scanned: Proton Mail is picked, and Set up is open with no address entered.",
            states: &["gmail-imap-at-setup"],
            build: at_setup,
        },
    ]
}

fn other(message: impl ToString) -> CoreError {
    PluginError::Other(message.to_string()).into()
}

/// DS-GM-28's mailbox for `user`, read-only and filled with `profile`, as the
/// in-process stand-in plays it.
pub fn stand_in_config(user: &str, password: &str, profile: Profile) -> Config {
    let mut by_folder: Vec<(String, Vec<Vec<u8>>)> = FOLDERS
        .iter()
        .map(|folder| ((*folder).to_owned(), Vec::new()))
        .collect();
    for (folder, _, raw) in mailbox(profile, DEFAULT_SEED) {
        let raw = raw.replace("\r\n", "\n").replace('\n', "\r\n");
        if let Some((_, mail)) = by_folder.iter_mut().find(|(name, _)| *name == folder) {
            mail.push(raw.into_bytes());
        }
    }
    let mut config = Config::new(user, password, Imap::ReadOnly);
    config.inbox = by_folder.remove(0).1;
    config.folders = by_folder;
    config
}

/// DS-GM-28's stand-in, filled with `profile`. It stops when dropped.
pub fn stand_in(profile: Profile) -> Result<MailboxStandIn, CoreError> {
    MailboxStandIn::start(stand_in_config(USER, PASSWORD, profile)).map_err(other)
}

/// The prepare step opened with the Gmail IMAP offer shown and no server signed in.
pub(crate) fn offered(core: &Core) -> Result<(), CoreError> {
    gmail_prepare_started(core)?;
    core.set_journey_place(UPLINK, "prepare", "")?;
    Ok(())
}

/// Approve the stand-in as the Gmail server and sign in with `password`.
fn sign_in(core: &Core, port: u16, password: &str) -> Result<Option<String>, CoreError> {
    let ctx = core.context(UPLINK)?;
    core.approve_host(UPLINK, uplink::GMAIL_IMAP_HOST_ID, "127.0.0.1", port)?;
    Ok(uplink::gmail_imap_connect(&ctx, USER, password)?.problem)
}

fn refused(core: &Core) -> Result<(), CoreError> {
    let server = stand_in(Profile::Small)?;
    offered(core)?;
    match sign_in(core, server.imap_port, WRONG_PASSWORD)? {
        Some(_) => Ok(()),
        None => Err(other("DS-GM-28's stand-in took a wrong password")),
    }
}

/// Connected and read, with the stand-in still running for what follows.
fn connect_and_read(core: &Core) -> Result<MailboxStandIn, CoreError> {
    let server = stand_in(Profile::Small)?;
    offered(core)?;
    if let Some(problem) = sign_in(core, server.imap_port, PASSWORD)? {
        return Err(other(problem));
    }
    uplink::gmail_imap_read(&core.context(UPLINK)?, &mut || false)?;
    Ok(server)
}

/// Tomás's Takeout read first, then Gmail connected: mail comes from one
/// source, so IMAP's mail takes over and the archive is forgotten at once
/// (GM-01.12, D-GM-166).
fn over_takeout(core: &Core) -> Result<(), CoreError> {
    let server = stand_in(Profile::Small)?;
    offered(core)?;
    let mut files: Vec<(String, Vec<u8>)> = super::build(Profile::Small, DEFAULT_SEED)
        .files()
        .cloned()
        .collect();
    for (path, bytes) in files.iter_mut() {
        if path == super::MBOX {
            *bytes = mbox(&messages(Profile::Small, DEFAULT_SEED), Owner::Tomas);
        }
    }
    let path = core
        .data_dir()
        .join("DLPH-D28-takeout")
        .join(super::part_name(1, super::Form::Zip));
    let zip = crate::takeout::zip_bytes(&files, DEFAULT_SEED).map_err(other)?;
    crate::takeout::write_file(&path, &zip).map_err(other)?;
    super::files::choose(core, &[path])?;
    uplink::read_takeout(&core.context(UPLINK)?, &mut || false)?;
    // Signed in as the app does, applying what the sign-in decides: the
    // archive that was the mail source is forgotten.
    let ctx = core.context(UPLINK)?;
    core.approve_host(
        UPLINK,
        uplink::GMAIL_IMAP_HOST_ID,
        "127.0.0.1",
        server.imap_port,
    )?;
    let signed_in = uplink::gmail_imap_connect(&ctx, USER, PASSWORD)?;
    if let Some(problem) = signed_in.problem {
        return Err(other(problem));
    }
    core.apply(UPLINK, &signed_in.steps)?;
    uplink::gmail_imap_read(&core.context(UPLINK)?, &mut || false)?;
    Ok(())
}

fn connected(core: &Core) -> Result<(), CoreError> {
    connect_and_read(core)?;
    Ok(())
}

fn scan(core: &Core) -> Result<MailboxStandIn, CoreError> {
    let server = connect_and_read(core)?;
    crate::read_scan(&core.context(UPLINK)?, &mut || false)?;
    core.set_journey_place(UPLINK, "accounts", "checklist")?;
    Ok(server)
}

fn scanned(core: &Core) -> Result<(), CoreError> {
    scan(core)?;
    Ok(())
}

fn disconnected(core: &Core) -> Result<(), CoreError> {
    let _server = scan(core)?;
    uplink::gmail_imap_disconnect(&core.context(UPLINK)?)?;
    Ok(())
}

/// The Gmail mailbox read over IMAP and scanned, Proton picked as the new provider, back on the prepare step.
pub(crate) fn at_setup(core: &Core) -> Result<(), CoreError> {
    let _server = scan(core)?;
    uplink::pick_provider(&core.context(UPLINK)?, "proton")?;
    core.set_journey_place(UPLINK, "prepare", "")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::assess::{build as build_archive, counts};
    use crate::testkit::build;

    fn rows(core: &Core) -> BTreeMap<String, u64> {
        uplink::scan_status(&core.context(UPLINK).unwrap(), None)
            .unwrap()
            .services
            .into_iter()
            .map(|row| (row.organization, row.count))
            .collect()
    }

    fn no_file_holds_the_password(dir: &std::path::Path) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                no_file_holds_the_password(&path);
            } else if path.ends_with(crate::TEST_SECRETS_FILE) {
                // The keychain's stand-in, where the password belongs (37i).
                continue;
            } else {
                let bytes = std::fs::read(&path).unwrap();
                assert!(
                    !String::from_utf8_lossy(&bytes).contains(PASSWORD),
                    "R-GM-99: {}",
                    path.display()
                );
            }
        }
    }

    #[test]
    fn offered_has_no_server_and_no_mail() {
        let (_dir, core) = build("gmail-imap-offered");
        let ctx = core.context(UPLINK).unwrap();
        let view = uplink::gmail_imap_view(&ctx).unwrap();
        assert!(!view.connected && view.folders.is_empty());
        assert!(uplink::takeout_summary(&ctx).unwrap().is_none());
    }

    // GM-26.6, GM-26.7, R-GM-99
    #[test]
    fn the_imap_states_hold_what_they_say() {
        let small = counts(&build_archive(Profile::Small, DEFAULT_SEED));

        let (dir, core) = build("gmail-imap-refused");
        let view = uplink::gmail_imap_view(&core.context(UPLINK).unwrap()).unwrap();
        assert!(view.user.is_none() && !view.connected);
        no_file_holds_the_password(dir.path());

        let (dir, core) = build("gmail-imap-connected");
        let ctx = core.context(UPLINK).unwrap();
        let view = uplink::gmail_imap_view(&ctx).unwrap();
        assert_eq!(view.user.as_deref(), Some(USER));
        let shown: BTreeMap<String, u64> = view
            .folders
            .iter()
            .map(|f| (f.name.clone(), f.count))
            .collect();
        for (folder, count) in folder_counts(Profile::Small, DEFAULT_SEED) {
            let name = match folder {
                "INBOX" => "Inbox",
                other => other.trim_start_matches("[Gmail]/"),
            };
            assert_eq!(shown.get(name), Some(&count), "{name} in {shown:?}");
        }
        let summary = uplink::takeout_summary(&ctx).unwrap().unwrap();
        assert_eq!(summary.messages, small.messages);
        assert_eq!(summary.service_estimate, small.service_estimate);
        no_file_holds_the_password(dir.path());
        // Once saved, the password is not shown again, nor written into a
        // checklist export or a backup in plain text (GM-26.6).
        let shown = format!("{:?}", uplink::prepare_status(&ctx, None, None).unwrap());
        assert!(!shown.contains(PASSWORD), "shown again");
        for format in ["markdown", "csv"] {
            let export = uplink::export_checklist(&ctx, format).unwrap();
            assert!(!export.contains(PASSWORD), "{format} export");
        }
        let backup = dir.path().join("backup.age");
        core.back_up("a test passphrase", &backup).unwrap();
        let bytes = std::fs::read(&backup).unwrap();
        assert!(
            !String::from_utf8_lossy(&bytes).contains(PASSWORD),
            "backup"
        );

        let (_dir, core) = build("gmail-imap-scanned");
        let over_imap = rows(&core);
        let (_dir, archive) = build("gmail-assess-summary");
        crate::read_scan(&archive.context(UPLINK).unwrap(), &mut || false).unwrap();
        assert_eq!(over_imap, rows(&archive), "the same scan rows");

        let (_dir, core) = build("gmail-imap-disconnected");
        let ctx = core.context(UPLINK).unwrap();
        assert!(!uplink::gmail_imap_view(&ctx).unwrap().connected);
        assert_eq!(rows(&core), over_imap, "the scan rows stay");

        let (_dir, core) = build("gmail-imap-at-setup");
        let setup = uplink::setup(&core.context(UPLINK).unwrap())
            .unwrap()
            .unwrap();
        assert_eq!(setup.provider_id, "proton");
        assert_eq!(setup.address, None);
    }
}
