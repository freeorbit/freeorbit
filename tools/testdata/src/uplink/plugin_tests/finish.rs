//! Finish (GM-21, GM-22, GM-23) on D09 and D15: forwarded stragglers in
//! GreenMail, a newer Takeout, an unreadable new mailbox, and retiring.
//! The GreenMail tests say so and pass when Podman is missing.

use std::collections::BTreeSet;

use freeorbit_core::Core;
use freeorbit_uplink::{self as gmail, BackupState, RetireChoice, ServiceStatus};

use crate::greenmail::{self, PASSWORD};
use crate::uplink::stragglers::{self, Straggler};
use crate::uplink::takeout::{self, Profile};

const UPLINK: &str = freeorbit_uplink::ID;

/// The tiny archive read and scanned, `provider` picked, and `address` kept.
fn ready(provider: &str, address: &str) -> (tempfile::TempDir, Core) {
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    crate::scenarios::fresh(&core).unwrap();
    core.install(UPLINK, &[]).unwrap();
    let ctx = core.context(UPLINK).unwrap();
    gmail::start_journey(&ctx).unwrap();
    let path = core.data_dir().join("Takeout.zip");
    takeout::write_zip(&takeout::build(Profile::Tiny, crate::DEFAULT_SEED), &path).unwrap();
    core.note_file(UPLINK, gmail::FILE_KEY, &path).unwrap();
    gmail::read_takeout(&ctx, &mut || false).unwrap();
    gmail::read_scan(&ctx, &mut || false).unwrap();
    gmail::pick_provider(&ctx, provider).unwrap();
    gmail::use_address(&ctx, address).unwrap();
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

fn deliver(smtp: u16, user: &str, mail: &Straggler, n: usize) {
    greenmail::deliver(smtp, user, &stragglers::forwarded(mail, n, user)).unwrap();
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
    for (n, mail) in stragglers::mix().iter().enumerate() {
        deliver(smtp, &user, mail, n);
    }
    let rows_before = checklist(&core).len();
    check(&core);
    let view = finish(&core);
    assert_eq!(view.watch.mode, gmail::WatchMode::Mailbox);
    assert_eq!(view.watch.forwarded, 7);
    assert_eq!(
        pending(&core),
        names(&["lumen-energy.test", "quill-mark.test", "strava.com"])
    );
    assert_eq!(
        checklist(&core).len(),
        rows_before,
        "a proposal is not a row yet"
    );

    let ctx = core.context(UPLINK).unwrap();
    gmail::watch_decide(&ctx, "quill-mark.test", false).unwrap();
    gmail::watch_decide(&ctx, "lumen-energy.test", true).unwrap();
    let rows = checklist(&core);
    let lumen = rows
        .iter()
        .find(|r| r.organization == "lumen-energy.test")
        .expect("accepted is a row");
    assert_eq!(lumen.status, ServiceStatus::Todo);
    assert_eq!(lumen.count, 3);
    gmail::set_status(&ctx, "lumen-energy.test", "done").unwrap();

    deliver(smtp, &user, &stragglers::dismissed_again(), 20);
    check(&core);
    assert_eq!(
        pending(&core),
        names(&["strava.com"]),
        "dismissed stays dismissed"
    );
    let view = finish(&core);
    assert_eq!(view.watch.dismissed.len(), 1);
    assert_eq!(
        pending(&core),
        names(&["strava.com"]),
        "leaving and coming back keeps them"
    );
}

#[test]
fn watching_goes_on_after_finishing_until_it_is_stopped() {
    let Some((_dir, core, smtp, user)) = watching() else {
        return;
    };
    deliver(smtp, &user, &stragglers::mix()[4], 4);
    check(&core);
    let ctx = core.context(UPLINK).unwrap();
    gmail::set_backup(&ctx, BackupState::Done).unwrap();
    gmail::retire(&ctx, RetireChoice::Dormant).unwrap();
    assert_eq!(
        gmail::journey_status(&ctx).unwrap(),
        gmail::JourneyStatus::Finished
    );

    deliver(smtp, &user, &stragglers::after_finished(), 30);
    assert!(gmail::watch_should_check(&ctx).unwrap());
    check(&core);
    assert_eq!(pending(&core), names(&["orbitline.test", "strava.com"]));

    gmail::watch_set_stopped(&ctx, true, &[]).unwrap();
    deliver(smtp, &user, &stragglers::after_stopped(), 31);
    assert!(!gmail::watch_should_check(&ctx).unwrap());
    check(&core);
    assert_eq!(
        pending(&core),
        names(&["orbitline.test", "strava.com"]),
        "stopped proposes nothing and keeps what waits"
    );

    gmail::watch_set_stopped(&ctx, false, &[]).unwrap();
    check(&core);
    assert!(
        pending(&core).contains("pebblecart.test"),
        "watching can start again"
    );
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
    deliver(smtp, &user, &stragglers::mix()[0], 0);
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
    ready("proton", "you@proton.example.net")
}

fn read_watch_archive(core: &Core, built: &takeout::Built, name: &str) {
    let path = core.data_dir().join(name);
    takeout::write_zip(built, &path).unwrap();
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
        &stragglers::newer_takeout(Profile::Tiny, crate::DEFAULT_SEED),
        "Takeout-newer.zip",
    );
    assert_eq!(
        pending(&core),
        names(&["lumen-energy.test", "quill-mark.test", "strava.com"])
    );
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
    read_watch_archive(
        &core,
        &takeout::build(Profile::Tiny, crate::DEFAULT_SEED),
        "Takeout-again.zip",
    );
    assert!(pending(&core).is_empty());
}

#[test]
fn retire_waits_for_the_backup_and_either_choice_finishes() {
    let (_dir, core) = proton();
    let ctx = core.context(UPLINK).unwrap();
    assert!(gmail::retire(&ctx, RetireChoice::Dormant).is_err());
    assert_eq!(
        gmail::journey_status(&ctx).unwrap(),
        gmail::JourneyStatus::InProgress
    );

    gmail::set_backup(&ctx, BackupState::Skipped).unwrap();
    let view = finish(&core);
    assert_eq!(view.backup, BackupState::Skipped);
    assert!(view.backup_on.is_some());
    assert_eq!(
        view.to_do as usize,
        checklist(&core).len(),
        "nothing marked yet"
    );

    gmail::retire(&ctx, RetireChoice::Deleted).unwrap();
    let view = finish(&core);
    assert_eq!(view.retired, Some(RetireChoice::Deleted));
    assert!(view
        .delete_page
        .starts_with("https://myaccount.google.com/"));
    assert_eq!(
        gmail::journey_status(&ctx).unwrap(),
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
