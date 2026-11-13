//! Journey points that a mail server has to leave behind. Each starts its own
//! GreenMail, which stops when the state is built. The results stay, but
//! scenarios keep passwords in memory, so the app shows these as signed out,
//! and going on from one needs a new sign-in against a running server.

use std::collections::BTreeSet;

use freeorbit_core::{Core, CoreError};
use freeorbit_plugin_api::PluginError;
use freeorbit_uplink as gmail;

use super::gmail_mailbox;
use super::journey_states::{small_with_provider, tick_people};
use super::scenarios::{gmail_checklist_mixed, gmail_prepare_started, note_archive};
use super::stragglers;
use super::takeout::Profile;
use super::{GMAIL_USER, WATCH_USER};
use crate::greenmail::{DropProxy, Greenmail, PASSWORD, USER};
use crate::scenarios::Scenario;

const UPLINK: &str = freeorbit_uplink::ID;
/// Bytes through the proxy before it drops the connection, just after the
/// sign-in, or partway through a message.
const DROP_COPY_AFTER: u64 = 300;
/// The folder the connection drops on. The others copy first.
const FAILING_FOLDER: &str = "Travel";
const DROP_SEND_AFTER: u64 = 400;

pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "gmail-provider-repick-after-copy",
            about: "Inbox and Receipts were copied to Fastmail, Travel was not, and the user is back on Prepare to pick again. Needs Podman to build.",
            states: &["gmail-provider-repick-after-copy"],
            build: repick_after_copy,
        },
        Scenario {
            name: "gmail-move-folder-failed",
            about: "The other folders are copied, and the connection dropped on Travel, so it is marked failed. Needs Podman to build.",
            states: &["gmail-move-folder-failed"],
            build: move_folder_failed,
        },
        Scenario {
            name: "gmail-overview-folder-failed",
            about: "Travel failed to copy, forwarding waits on its confirmation code, and Accounts is in progress with three services handled. Needs Podman to build.",
            states: &["gmail-overview-folder-failed"],
            build: overview_folder_failed,
        },
        Scenario {
            name: "gmail-notify-partial-fail",
            about: "12 people with the message edited: 8 were sent, and the connection dropped for the rest. Needs Podman to build.",
            states: &["gmail-notify-partial-fail"],
            build: notify_partial_fail,
        },
        Scenario {
            name: "gmail-advanced-imap",
            about: "Gmail was read over IMAP with an app password, and the summary is shown. Needs Podman to build.",
            states: &["gmail-advanced-imap"],
            build: advanced_imap,
        },
        Scenario {
            name: "gmail-monitor-proposals",
            about: "D09: the D10 checklist, Fastmail picked with the GreenMail watch user as the new address, the forwarded stragglers checked, and Quill Mark dismissed, so Lumen Energy and Strava wait. Needs Podman to build. Connect on Move again to check.",
            states: &["gmail-monitor-proposals"],
            build: monitor_proposals,
        },
        Scenario {
            name: "gmail-finished-dormant",
            about: "From gmail-monitor-proposals: the backup is done, Gmail is kept dormant, and the journey is finished. Watching is on. The late batch waits in the GreenMail watch mailbox. Needs Podman to build.",
            states: &["gmail-finished-dormant"],
            build: finished_dormant,
        },
        Scenario {
            name: "gmail-finished-deleted",
            about: "From gmail-monitor-proposals: the backup is skipped with confirmation, and deletion was started on Google's page. Watching is on. Needs Podman to build.",
            states: &["gmail-finished-deleted"],
            build: finished_deleted,
        },
        Scenario {
            name: "gmail-monitor-stopped",
            about: "From gmail-finished-dormant, back on the watch step with watching stopped. Needs Podman to build.",
            states: &["gmail-monitor-stopped"],
            build: monitor_stopped,
        },
        Scenario {
            name: "gmail-imap-copied",
            about: "From gmail-advanced-imap, the scan ran over IMAP, Inbox was copied to the GreenMail user, and contacts and calendars were skipped. Scenarios keep no password, so the app shows Gmail signed out. Needs Podman to build.",
            states: &["gmail-imap-copied"],
            build: imap_copied,
        },
    ]
}

fn other(message: impl ToString) -> CoreError {
    PluginError::Other(message.to_string()).into()
}

fn server() -> Result<Greenmail, CoreError> {
    Greenmail::start()
        .map_err(other)?
        .ok_or_else(|| other("This state needs Podman. See docs/workflow/tools.md."))
}

/// A GreenMail with only D14's Gmail and the new mailbox. The shared and
/// screens' GreenMail give `GMAIL_USER` D28's password, so D14 has its own.
fn d14_server() -> Result<Greenmail, CoreError> {
    Greenmail::start_with_users(&[(GMAIL_USER, PASSWORD), (USER, PASSWORD)])
        .map_err(other)?
        .ok_or_else(|| other("This state needs Podman. See docs/workflow/tools.md."))
}

/// The tiny archive read, Fastmail picked, and signed in at `port`.
pub(super) fn copy_ready(core: &Core, port: u16) -> Result<(), CoreError> {
    note_archive(core, Profile::Tiny)?;
    let ctx = core.context(UPLINK)?;
    gmail::read_takeout(&ctx, &mut || false)?;
    gmail::pick_provider(&ctx, "fastmail")?;
    gmail::use_address(&ctx, USER)?;
    core.approve_host(UPLINK, gmail::COPY_HOST_ID, "127.0.0.1", port)?;
    let names: Vec<String> = folders(core)?.into_iter().map(|f| f.name).collect();
    if let Some(refused) = gmail::copy_connect(&ctx, USER, PASSWORD, &names)? {
        return Err(other(refused));
    }
    core.set_journey_place(UPLINK, "move", "")?;
    Ok(())
}

pub(super) fn folders(core: &Core) -> Result<Vec<gmail::CopyFolder>, CoreError> {
    let state = gmail::move_state(&core.context(UPLINK)?, &core.jobs()?)?;
    Ok(state.copy.map(|copy| copy.folders).unwrap_or_default())
}

pub(super) fn begin(core: &Core, included: BTreeSet<String>) -> Result<(), CoreError> {
    gmail::copy_begin(&core.context(UPLINK)?, &included)?;
    Ok(())
}

pub(super) fn every_folder(core: &Core) -> Result<BTreeSet<String>, CoreError> {
    let state = gmail::move_state(&core.context(UPLINK)?, &core.jobs()?)?;
    Ok(state
        .folders
        .into_iter()
        .filter(|folder| folder.included)
        .map(|folder| folder.name)
        .collect())
}

fn repick_after_copy(core: &Core) -> Result<(), CoreError> {
    let mail = server()?;
    copy_ready(core, mail.port)?;
    begin(core, ["Inbox", "Receipts"].map(str::to_owned).into())?;
    gmail::run_copy_job(&core.context(UPLINK)?, &mut || false)?;
    core.set_journey_place(UPLINK, "prepare", "")?;
    Ok(())
}

fn move_folder_failed(core: &Core) -> Result<(), CoreError> {
    let mail = server()?;
    let proxy = DropProxy::start(mail.port, DROP_COPY_AFTER).map_err(other)?;
    proxy.stop_dropping();
    copy_ready(core, proxy.port)?;
    let mut included = every_folder(core)?;
    included.remove(FAILING_FOLDER);
    begin(core, included)?;
    let ctx = core.context(UPLINK)?;
    gmail::run_copy_job(&ctx, &mut || false)?;
    proxy.start_dropping();
    begin(core, [FAILING_FOLDER.to_owned()].into())?;
    gmail::run_copy_job(&ctx, &mut || false)?;
    Ok(())
}

/// `gmail-overview-folder-failed` (core.md): the failed folder, forwarding added, and three services handled.
fn overview_folder_failed(core: &Core) -> Result<(), CoreError> {
    move_folder_failed(core)?;
    let ctx = core.context(UPLINK)?;
    gmail::forward_step(&ctx, gmail::ForwardStep::Added)?;
    gmail::read_scan(&ctx, &mut || false)?;
    let status = gmail::scan_status(&ctx, None)?;
    for (row, mark) in status.services.iter().zip(["done", "done", "unsubscribe"]) {
        gmail::set_status(&ctx, &row.organization, mark)?;
    }
    core.set_journey_place(UPLINK, "", "")?;
    Ok(())
}

fn notify_partial_fail(core: &Core) -> Result<(), CoreError> {
    let mail = server()?;
    small_with_provider(core, "fastmail", USER)?;
    let ctx = core.context(UPLINK)?;
    core.approve_host(UPLINK, gmail::COPY_HOST_ID, "127.0.0.1", mail.port)?;
    if let Some(refused) = gmail::copy_connect(&ctx, USER, PASSWORD, &[])? {
        return Err(other(refused));
    }
    gmail::tell_set_message(
        &ctx,
        "My new address",
        "I have moved. Please use my new address from now on.",
    )?;
    tick_people(core, 0, 8)?;
    core.approve_host(UPLINK, gmail::TELL_HOST_ID, "127.0.0.1", mail.smtp_port)?;
    gmail::run_tell_job(&ctx, &mut || false)?;
    tick_people(core, 8, 4)?;
    let proxy = DropProxy::start(mail.smtp_port, DROP_SEND_AFTER).map_err(other)?;
    core.approve_host(UPLINK, gmail::TELL_HOST_ID, "127.0.0.1", proxy.port)?;
    gmail::run_tell_job(&ctx, &mut || false)?;
    core.set_journey_place(UPLINK, "accounts", "contacts")?;
    Ok(())
}

fn advanced_imap(core: &Core) -> Result<(), CoreError> {
    let mail = d14_server()?;
    gmail_mailbox::seed(mail.port, GMAIL_USER).map_err(other)?;
    gmail_prepare_started(core)?;
    let ctx = core.context(UPLINK)?;
    gmail::pick_provider(&ctx, "fastmail")?;
    gmail::use_address(&ctx, USER)?;
    core.approve_host(UPLINK, gmail::GMAIL_IMAP_HOST_ID, "127.0.0.1", mail.port)?;
    let signed_in = gmail::gmail_imap_connect(&ctx, GMAIL_USER, PASSWORD)?;
    if let Some(problem) = signed_in.problem {
        return Err(other(problem));
    }
    gmail::gmail_imap_read(&ctx, &mut || false)?;
    Ok(())
}

fn imap_copied(core: &Core) -> Result<(), CoreError> {
    let mail = d14_server()?;
    gmail_mailbox::seed(mail.port, GMAIL_USER).map_err(other)?;
    gmail_prepare_started(core)?;
    let ctx = core.context(UPLINK)?;
    gmail::pick_provider(&ctx, "fastmail")?;
    gmail::use_address(&ctx, USER)?;
    core.approve_host(UPLINK, gmail::GMAIL_IMAP_HOST_ID, "127.0.0.1", mail.port)?;
    let signed_in = gmail::gmail_imap_connect(&ctx, GMAIL_USER, PASSWORD)?;
    if let Some(problem) = signed_in.problem {
        return Err(other(problem));
    }
    gmail::gmail_imap_read(&ctx, &mut || false)?;
    gmail::read_scan(&ctx, &mut || false)?;
    core.approve_host(UPLINK, gmail::COPY_HOST_ID, "127.0.0.1", mail.port)?;
    let names: Vec<String> = folders(core)?.into_iter().map(|f| f.name).collect();
    if let Some(refused) = gmail::copy_connect(&ctx, USER, PASSWORD, &names)? {
        return Err(other(refused));
    }
    begin(core, ["Inbox".to_owned()].into())?;
    gmail::run_copy_job(&ctx, &mut || false)?;
    for item in [gmail::MoveItem::Contacts, gmail::MoveItem::Calendar] {
        gmail::move_mark(&ctx, item, gmail::ItemState::Skipped)?;
    }
    core.set_journey_place(UPLINK, "move", "")?;
    Ok(())
}

/// D09 at Fastmail: the D10 checklist, the watch mailbox signed in, the
/// straggler mix forwarded and checked, and Quill Mark dismissed (GM-21).
fn monitor_proposals(core: &Core) -> Result<(), CoreError> {
    let mail = server()?;
    gmail_checklist_mixed(core)?;
    let ctx = core.context(UPLINK)?;
    gmail::pick_provider(&ctx, "fastmail")?;
    if let Some(message) = gmail::use_address(&ctx, WATCH_USER)?.refused {
        return Err(other(message));
    }
    core.approve_host(UPLINK, gmail::COPY_HOST_ID, "127.0.0.1", mail.port)?;
    if let Some(refused) = gmail::copy_connect(&ctx, WATCH_USER, PASSWORD, &[])? {
        return Err(other(refused));
    }
    for (n, straggler) in stragglers::mix().iter().enumerate() {
        let raw = stragglers::forwarded(straggler, n, WATCH_USER);
        crate::greenmail::deliver(mail.smtp_port, WATCH_USER, &raw).map_err(other)?;
    }
    gmail::run_watch_job(&ctx, &mut || false)?;
    gmail::watch_decide(&ctx, "quill-mark.test", false)?;
    core.set_journey_place(UPLINK, "finish", "watch")?;
    Ok(())
}

fn finished_dormant(core: &Core) -> Result<(), CoreError> {
    monitor_proposals(core)?;
    let ctx = core.context(UPLINK)?;
    gmail::set_backup(&ctx, gmail::BackupState::Done)?;
    gmail::retire(&ctx, gmail::RetireChoice::Dormant)?;
    core.set_journey_place(UPLINK, "finish", "retire")?;
    Ok(())
}

fn finished_deleted(core: &Core) -> Result<(), CoreError> {
    monitor_proposals(core)?;
    let ctx = core.context(UPLINK)?;
    gmail::set_backup(&ctx, gmail::BackupState::Skipped)?;
    gmail::retire(&ctx, gmail::RetireChoice::Deleted)?;
    core.set_journey_place(UPLINK, "finish", "retire")?;
    Ok(())
}

fn monitor_stopped(core: &Core) -> Result<(), CoreError> {
    finished_dormant(core)?;
    gmail::watch_set_stopped(&core.context(UPLINK)?, true, &[])?;
    core.set_journey_place(UPLINK, "finish", "watch")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenarios::build;
    use gmail::{FolderState, TellOutcome};

    fn states(core: &Core) -> Vec<(String, FolderState)> {
        folders(core)
            .unwrap()
            .into_iter()
            .map(|folder| (folder.name, folder.state))
            .collect()
    }

    /// About a minute, one GreenMail per state, so it is left out of a normal
    /// run. Run it after changing the copy, the send, or Gmail over IMAP:
    /// `cargo test -p freeorbit-testdata mail_server_states -- --ignored`
    #[test]
    #[ignore = "about a minute of GreenMail"]
    fn the_mail_server_states_hold_what_they_say() {
        if !crate::greenmail::podman_available() {
            eprintln!("skipped: Podman is not installed, so there is no GreenMail");
            return;
        }
        let (_dir, core) = build("gmail-provider-repick-after-copy");
        let held = states(&core);
        let state = |name: &str| held.iter().find(|(n, _)| n == name).map(|(_, s)| *s);
        assert_eq!(state("Inbox"), Some(FolderState::Copied));
        assert_eq!(state("Receipts"), Some(FolderState::Copied));
        assert_ne!(state("Travel"), Some(FolderState::Copied));

        let (_dir, core) = build("gmail-move-folder-failed");
        let held = states(&core);
        assert!(
            held.iter().any(|(_, s)| *s == FolderState::Failed),
            "{held:?}"
        );
        assert!(
            held.iter().any(|(_, s)| *s == FolderState::Copied),
            "{held:?}"
        );

        let (_dir, core) = build("gmail-notify-partial-fail");
        let tell = gmail::tell_state(&core.context(UPLINK).unwrap(), &[]).unwrap();
        let count = |outcome| {
            tell.people
                .iter()
                .filter(|p| p.outcome == Some(outcome))
                .count()
        };
        assert_eq!(count(TellOutcome::Sent), 8);
        assert!(count(TellOutcome::Failed) > 0);

        let (_dir, core) = build("gmail-advanced-imap");
        let ctx = core.context(UPLINK).unwrap();
        assert!(
            gmail::prepare_status(&ctx, None, None)
                .unwrap()
                .mail_from_gmail
        );

        let (_dir, core) = build("gmail-imap-copied");
        assert_eq!(
            states(&core)
                .into_iter()
                .filter(|(_, s)| *s == FolderState::Copied)
                .map(|(n, _)| n)
                .collect::<Vec<_>>(),
            ["Inbox"]
        );
        let ctx = core.context(UPLINK).unwrap();
        assert!(!gmail::scan_status(&ctx, None).unwrap().services.is_empty());

        let pending = |core: &Core| {
            gmail::finish_view(&core.context(UPLINK).unwrap(), &[])
                .unwrap()
                .watch
                .pending
                .into_iter()
                .map(|p| p.organization)
                .collect::<Vec<_>>()
        };
        let (_dir, core) = build("gmail-monitor-proposals");
        let view = gmail::finish_view(&core.context(UPLINK).unwrap(), &[]).unwrap();
        assert_eq!(view.watch.mode, gmail::WatchMode::Mailbox);
        assert_eq!(view.watch.dismissed.len(), 1);
        assert_eq!(pending(&core), ["lumen-energy.test", "strava.com"]);
        for (name, retired) in [
            ("gmail-finished-dormant", gmail::RetireChoice::Dormant),
            ("gmail-finished-deleted", gmail::RetireChoice::Deleted),
        ] {
            let (_dir, core) = build(name);
            let view = gmail::finish_view(&core.context(UPLINK).unwrap(), &[]).unwrap();
            assert_eq!(view.retired, Some(retired), "{name}");
            assert!(!view.watch.stopped, "{name}");
            assert_eq!(pending(&core).len(), 2, "{name}");
        }
        let (_dir, core) = build("gmail-monitor-stopped");
        let view = gmail::finish_view(&core.context(UPLINK).unwrap(), &[]).unwrap();
        assert!(view.watch.stopped);
        assert_eq!(pending(&core).len(), 2, "pending stays after the stop");
    }
}
