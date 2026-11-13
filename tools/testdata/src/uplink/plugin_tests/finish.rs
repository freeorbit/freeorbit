//! Finish (GM-21, GM-22, GM-23) on D37 and D38: D37's mail forwarded into
//! GreenMail, its newer Takeout, an unreadable new mailbox, and retiring,
//! all from `gmail-updates-midway` (D23 `tiny`). The GreenMail tests say so
//! and pass when Podman is missing.

use std::collections::BTreeSet;

use freeorbit_core::Core;
use freeorbit_uplink::{self as gmail, BackupState, RetireChoice, ServiceStatus};

use crate::greenmail::{self, PASSWORD};
use crate::uplink::retire::{self, states::N3, Mail};
use crate::uplink::takeout::{write_file, zip_bytes};

const UPLINK: &str = freeorbit_uplink::ID;
const N2: &str = retire::states::N2;
const N6: &str = retire::states::N6;

/// `gmail-updates-midway` with `provider` set up at `address`.
fn ready(provider: &str, address: &str) -> (tempfile::TempDir, Core) {
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    crate::uplink::updates::midway(&core).unwrap();
    crate::uplink::prepared::set_up(&core, provider, address).unwrap();
    (dir, core)
}

/// Fastmail signed in to a GreenMail mailbox of its own.
fn watching() -> Option<(tempfile::TempDir, Core, u16, String)> {
    let Some(server) = greenmail::shared() else {
        eprintln!("skipped: Podman is not installed, so there is no GreenMail");
        return None;
    };
    let user = greenmail::next_user();
    let (dir, core) = ready("fastmail", &user);
    core.approve_host(UPLINK, gmail::COPY_HOST_ID, "127.0.0.1", server.port)
        .unwrap();
    let ctx = core.context(UPLINK).unwrap();
    assert_eq!(
        gmail::copy_connect(&ctx, &user, PASSWORD, &[]).unwrap(),
        None
    );
    Some((dir, core, server.smtp_port, user))
}

/// D37's mail, N`n` message `k`.
fn d37(n: u32, k: u32) -> Mail {
    retire::mail()
        .into_iter()
        .find(|m| m.n == n && m.k == k)
        .unwrap()
}

fn deliver(smtp: u16, user: &str, mail: &Mail) {
    greenmail::deliver(smtp, user, &String::from_utf8_lossy(&mail.raw(user))).unwrap();
}

fn check(core: &Core) {
    gmail::run_watch_job(&core.context(UPLINK).unwrap(), &mut || false).unwrap();
}

fn finish(core: &Core) -> gmail::Finish {
    gmail::finish_view(&core.context(UPLINK).unwrap(), &[]).unwrap()
}

fn pending(core: &Core) -> BTreeSet<String> {
    finish(core)
        .watch
        .pending
        .into_iter()
        .map(|p| p.organization)
        .collect()
}

fn names(list: &[&str]) -> BTreeSet<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

fn checklist(core: &Core) -> Vec<gmail::FoundService> {
    gmail::scan_status(&core.context(UPLINK).unwrap(), None)
        .unwrap()
        .services
}

#[test]
fn forwarded_mail_proposes_only_new_services_and_nothing_is_added_until_accepted() {
    let Some((_dir, core, smtp, user)) = watching() else {
        return;
    };
    let (now, _) = retire::inbox_later(&user);
    for raw in &now {
        greenmail::deliver(smtp, &user, &String::from_utf8_lossy(raw)).unwrap();
    }
    let rows_before = checklist(&core).len();
    check(&core);
    let view = finish(&core);
    assert_eq!(view.watch.mode, gmail::WatchMode::Mailbox);
    assert_eq!(view.watch.forwarded, 9, "R-145: N8 and N9 came straight");
    assert_eq!(pending(&core), names(&[N2, N3, N6]), "R-146");
    assert_eq!(
        checklist(&core).len(),
        rows_before,
        "a proposal is not a row yet"
    );

    let ctx = core.context(UPLINK).unwrap();
    gmail::watch_decide(&ctx, N3, false).unwrap();
    gmail::watch_decide(&ctx, N2, true).unwrap();
    let rows = checklist(&core);
    let dropbox = rows
        .iter()
        .find(|r| r.organization == N2)
        .expect("accepted is a row");
    assert_eq!(dropbox.status, ServiceStatus::Todo);
    assert_eq!(dropbox.count, 1);
    gmail::set_status(&ctx, N2, "done").unwrap();

    deliver(smtp, &user, &d37(3, 3));
    check(&core);
    assert_eq!(pending(&core), names(&[N6]), "dismissed stays dismissed");
    let view = finish(&core);
    assert_eq!(view.watch.dismissed.len(), 1);
    assert_eq!(
        pending(&core),
        names(&[N6]),
        "leaving and coming back keeps them"
    );
}

#[test]
fn watching_goes_on_after_finishing_until_it_is_stopped() {
    let Some((_dir, core, smtp, user)) = watching() else {
        return;
    };
    deliver(smtp, &user, &d37(2, 1));
    check(&core);
    let ctx = core.context(UPLINK).unwrap();
    gmail::set_backup(&ctx, BackupState::Done).unwrap();
    gmail::retire(&ctx, RetireChoice::Dormant).unwrap();
    assert_eq!(
        ctx.journey_status().unwrap(),
        gmail::JourneyStatus::Finished
    );

    deliver(smtp, &user, &d37(6, 1));
    assert!(gmail::watch_should_check(&ctx).unwrap());
    check(&core);
    assert_eq!(pending(&core), names(&[N2, N6]));

    gmail::watch_set_stopped(&ctx, true, &[]).unwrap();
    deliver(smtp, &user, &d37(3, 2));
    assert!(!gmail::watch_should_check(&ctx).unwrap());
    check(&core);
    assert_eq!(
        pending(&core),
        names(&[N2, N6]),
        "stopped proposes nothing and keeps what waits"
    );

    gmail::watch_set_stopped(&ctx, false, &[]).unwrap();
    check(&core);
    assert!(pending(&core).contains(N3), "watching can start again");
}

#[test]
fn a_refused_sign_in_offers_a_newer_takeout() {
    let Some((_dir, core, _smtp, _user)) = watching() else {
        return;
    };
    let ctx = core.context(UPLINK).unwrap();
    ctx.set_server_secret("new-mailbox-imap", "new-mailbox-password", "not-it")
        .unwrap();
    check(&core);
    let watch = finish(&core).watch;
    assert_eq!(watch.problem, Some(gmail::WatchProblem::Refused));
    assert_eq!(watch.mode, gmail::WatchMode::Takeout);
}

#[test]
fn a_new_sign_in_clears_a_refusal_and_the_watch_goes_on() {
    let Some((_dir, core, _smtp, user)) = watching() else {
        return;
    };
    let ctx = core.context(UPLINK).unwrap();
    ctx.set_server_secret("new-mailbox-imap", "new-mailbox-password", "not-it")
        .unwrap();
    check(&core);
    assert!(
        !gmail::watch_should_check(&ctx).unwrap(),
        "a refused password is not tried again by itself"
    );
    assert_eq!(
        gmail::copy_connect(&ctx, &user, PASSWORD, &[]).unwrap(),
        None
    );
    assert_eq!(finish(&core).watch.problem, None);
    assert!(gmail::watch_should_check(&ctx).unwrap());
}

#[test]
fn a_pause_stops_the_watch_between_batches() {
    let Some((_dir, core, smtp, user)) = watching() else {
        return;
    };
    deliver(smtp, &user, &d37(1, 1));
    let ctx = core.context(UPLINK).unwrap();
    let mut asked = 0;
    let run = gmail::run_watch_job(&ctx, &mut || {
        asked += 1;
        asked > 1
    })
    .unwrap();
    assert_eq!(run, freeorbit_plugin_api::JobRun::Paused);
}

#[test]
fn a_mailbox_with_no_listener_keeps_trying_and_a_good_check_clears_it() {
    let Some((_dir, core, _smtp, _user)) = watching() else {
        return;
    };
    let port = greenmail::shared().unwrap().port;
    let closed = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    core.approve_host(UPLINK, gmail::COPY_HOST_ID, "127.0.0.1", closed)
        .unwrap();
    let ctx = core.context(UPLINK).unwrap();
    assert_eq!(
        ctx.server_secret(gmail::COPY_HOST_ID, "new-mailbox-password")
            .unwrap(),
        None,
        "a password stays with the server it was saved for"
    );
    ctx.set_server_secret(gmail::COPY_HOST_ID, "new-mailbox-password", PASSWORD)
        .unwrap();
    check(&core);
    let watch = finish(&core).watch;
    assert_eq!(watch.problem, Some(gmail::WatchProblem::Unreachable));
    assert_eq!(watch.mode, gmail::WatchMode::Mailbox, "Check now stays");
    assert!(watch.failed.is_some());
    assert!(gmail::watch_should_check(&ctx).unwrap());

    core.approve_host(UPLINK, gmail::COPY_HOST_ID, "127.0.0.1", port)
        .unwrap();
    ctx.set_server_secret(gmail::COPY_HOST_ID, "new-mailbox-password", PASSWORD)
        .unwrap();
    check(&core);
    let watch = finish(&core).watch;
    assert_eq!(watch.problem, None);
    assert_eq!(watch.failed, None);
}

/// Proton cannot be read, so the step offers a newer Takeout (GM-21).
fn proton() -> (tempfile::TempDir, Core) {
    ready("proton", crate::uplink::new_provider::MARA)
}

fn read_watch_archive(core: &Core, files: &[(String, Vec<u8>)], name: &str) {
    let path = core.data_dir().join(name);
    write_file(&path, &zip_bytes(files, crate::DEFAULT_SEED).unwrap()).unwrap();
    core.note_file(UPLINK, gmail::WATCH_FILE_KEY, &path)
        .unwrap();
    gmail::run_watch_takeout_job(&core.context(UPLINK).unwrap(), &mut || false).unwrap();
}

#[test]
fn a_newer_takeout_proposes_new_senders_and_leaves_prepare_and_the_move_alone() {
    let (_dir, core) = proton();
    let ctx = core.context(UPLINK).unwrap();
    let watch = finish(&core).watch;
    assert_eq!(watch.problem, Some(gmail::WatchProblem::NoImap));
    assert!(!gmail::watch_should_check(&ctx).unwrap());

    let summary_before = gmail::takeout_summary(&ctx).unwrap();
    let file_before = ctx.file(gmail::FILE_KEY).unwrap().map(|f| f.name);
    let move_before = format!("{:?}", gmail::move_state(&ctx, &[]).unwrap());
    let rows_before = checklist(&core).len();

    read_watch_archive(
        &core,
        &retire::newer_takeout(crate::DEFAULT_SEED),
        "Takeout-newer.zip",
    );
    assert_eq!(pending(&core), names(&[N2, N3, N6]));
    assert_eq!(gmail::takeout_summary(&ctx).unwrap(), summary_before);
    assert_eq!(
        ctx.file(gmail::FILE_KEY).unwrap().map(|f| f.name),
        file_before
    );
    assert_eq!(
        format!("{:?}", gmail::move_state(&ctx, &[]).unwrap()),
        move_before
    );
    assert_eq!(checklist(&core).len(), rows_before);
    assert!(finish(&core).watch.archive_read.is_some());
}

#[test]
fn the_prepare_archive_again_proposes_nothing() {
    let (_dir, core) = proton();
    let again = crate::uplink::checklist_mailbox::build(
        crate::uplink::checklist_mailbox::Profile::Tiny,
        crate::DEFAULT_SEED,
    );
    read_watch_archive(&core, &again.files, "Takeout-again.zip");
    assert!(pending(&core).is_empty());
}

#[test]
fn retire_waits_for_the_backup_and_either_choice_finishes() {
    let (_dir, core) = proton();
    let ctx = core.context(UPLINK).unwrap();
    assert!(gmail::retire(&ctx, RetireChoice::Dormant).is_err());
    assert_eq!(
        ctx.journey_status().unwrap(),
        gmail::JourneyStatus::InProgress
    );

    gmail::set_backup(&ctx, BackupState::Skipped).unwrap();
    let view = finish(&core);
    assert_eq!(view.backup, BackupState::Skipped);
    assert!(view.backup_on.is_some());
    let to_do = checklist(&core)
        .iter()
        .filter(|row| row.status == ServiceStatus::Todo)
        .count();
    assert_eq!(view.to_do as usize, to_do, "R-151: the to-do rows");

    gmail::retire(&ctx, RetireChoice::Deleted).unwrap();
    let view = finish(&core);
    assert_eq!(view.retired, Some(RetireChoice::Deleted));
    assert!(view
        .delete_page
        .starts_with("https://myaccount.google.com/"));
    assert_eq!(
        ctx.journey_status().unwrap(),
        gmail::JourneyStatus::Finished
    );
}

#[test]
fn still_to_do_counts_only_to_do_rows_including_added_names() {
    let (_dir, core) = proton();
    let ctx = core.context(UPLINK).unwrap();
    let marks = ["done", "skipped", "delete-account", "unsubscribe"];
    for (n, row) in checklist(&core).iter().enumerate() {
        gmail::set_status(&ctx, &row.organization, marks[n % marks.len()]).unwrap();
    }
    assert_eq!(finish(&core).to_do, 0, "retire-none-to-do");
    gmail::add_service(&ctx, "Corner Bakery").unwrap();
    assert_eq!(finish(&core).to_do, 1, "retire-added-name-to-do");
    gmail::set_backup(&ctx, BackupState::Done).unwrap();
    gmail::retire(&ctx, RetireChoice::Dormant).unwrap();
}
