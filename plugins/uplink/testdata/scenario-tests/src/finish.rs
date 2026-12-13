//! Finish (GM-21, GM-22, GM-23) on DS-GM-37: DS-GM-37's mail forwarded into
//! the provider stand-in, its newer Takeout, an unreadable new mailbox, and
//! retiring, all from `gmail-updates-midway` (DS-GM-23 `tiny`).

use std::collections::{BTreeMap, BTreeSet};

use freeorbit_core::Core;
use freeorbit_uplink::{self as uplink, BackupState, RetireChoice, ServiceStatus};

use freeorbit_testdata_base::stand_in::mailbox::MailboxStandIn;
use freeorbit_testdata_uplink::new_provider::{MARA, PASSWORD};
use freeorbit_testdata_uplink::prepared::provider_stand_in;
use freeorbit_testdata_uplink::retire::{self, states::N3, Mail};
use freeorbit_testdata_uplink::takeout::{write_file, zip_bytes};

const UPLINK: &str = freeorbit_uplink::ID;
const N2: &str = retire::states::N2;
const N6: &str = retire::states::N6;

/// `gmail-updates-midway` with `provider` set up at `address`.
fn ready(provider: &str, address: &str) -> (tempfile::TempDir, Core) {
    let dir = tempfile::tempdir().unwrap();
    let core = freeorbit_testdata_uplink::testkit::open(dir.path()).unwrap();
    freeorbit_testdata_uplink::updates::midway(&core).unwrap();
    freeorbit_testdata_uplink::prepared::set_up(&core, provider, address).unwrap();
    (dir, core)
}

/// Fastmail signed in to a provider stand-in of its own.
fn watching() -> (tempfile::TempDir, Core, MailboxStandIn, String) {
    let server = provider_stand_in(MARA).unwrap();
    let user = MARA.to_owned();
    let (dir, core) = ready("fastmail", &user);
    core.approve_host(UPLINK, uplink::COPY_HOST_ID, "127.0.0.1", server.imap_port)
        .unwrap();
    let ctx = core.context(UPLINK).unwrap();
    assert_eq!(uplink::copy_connect(&ctx, &user, PASSWORD).unwrap(), None);
    (dir, core, server, user)
}

/// DS-GM-37's mail, N`n` message `k`.
fn d37(n: u32, k: u32) -> Mail {
    retire::mail()
        .into_iter()
        .find(|m| m.n == n && m.k == k)
        .unwrap()
}

fn deliver(server: &MailboxStandIn, user: &str, mail: &Mail) {
    server.deliver(&mail.raw(user));
}

fn check(core: &Core) {
    uplink::run_watch_job(&core.context(UPLINK).unwrap(), &mut || false).unwrap();
}

fn finish(core: &Core) -> uplink::Finish {
    uplink::finish_view(&core.context(UPLINK).unwrap(), &[]).unwrap()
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

fn checklist(core: &Core) -> Vec<uplink::FoundService> {
    uplink::scan_status(&core.context(UPLINK).unwrap(), None)
        .unwrap()
        .services
}

#[test]
fn forwarded_mail_proposes_only_new_services_and_nothing_is_added_until_accepted() {
    // GM-21.3
    let (_dir, core, server, user) = watching();
    let (now, _) = retire::inbox_later(&user);
    for raw in &now {
        server.deliver(raw);
    }
    let rows_before = checklist(&core).len();
    check(&core);
    let view = finish(&core);
    assert_eq!(view.watch.mode, uplink::WatchMode::Mailbox);
    assert_eq!(view.watch.forwarded, 9, "N8 and N9 came straight");
    let newest = view
        .watch
        .takeout_on
        .as_deref()
        .expect("the Takeout's newest mail");
    assert!(
        newest.len() == 10 && newest.starts_with("20"),
        "a YYYY-MM-DD day the forwarded count starts from, not {newest}"
    );
    assert_eq!(pending(&core), names(&[N2, N3, N6]));
    assert_eq!(
        checklist(&core).len(),
        rows_before,
        "a proposal is not a row yet"
    );

    let ctx = core.context(UPLINK).unwrap();
    uplink::watch_decide(&ctx, N3, false).unwrap();
    uplink::watch_decide(&ctx, N2, true).unwrap();
    let rows = checklist(&core);
    let dropbox = rows
        .iter()
        .find(|r| r.organization == N2)
        .expect("accepted is a row");
    assert_eq!(dropbox.status, ServiceStatus::Todo);
    assert_eq!(dropbox.count, 1);
    uplink::set_status(&ctx, N2, "done").unwrap();

    deliver(&server, &user, &d37(3, 3));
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

/// A proposal's count, by organization.
fn counts(core: &Core) -> BTreeMap<String, u64> {
    finish(core)
        .watch
        .pending
        .into_iter()
        .map(|p| (p.organization, p.count))
        .collect()
}

// D-GM-140, PERF-015: a check reads only mail newer than the last one, so a
// check with nothing new changes nothing, and new mail adds to the counts.
#[test]
fn a_check_reads_only_new_mail_and_counts_add_up() {
    let (_dir, core, server, user) = watching();
    let (now, _) = retire::inbox_later(&user);
    for raw in &now {
        server.deliver(raw);
    }
    check(&core);
    let first = counts(&core);
    assert_eq!(finish(&core).watch.forwarded, 9);

    check(&core);
    assert_eq!(counts(&core), first, "nothing new, nothing counted twice");
    assert_eq!(finish(&core).watch.forwarded, 9);

    deliver(&server, &user, &d37(6, 1));
    check(&core);
    let after = counts(&core);
    assert_eq!(after[N6], first[N6] + 1, "the new mail adds one");
    assert_eq!(after[N2], first[N2], "the rest stay");
}

// D-GM-140, TEST-045: a new sign-in reads the Inbox afresh, so its counts
// replace what was there, and a check paused part way counts nothing twice.
#[test]
fn a_new_sign_in_or_a_pause_never_counts_mail_twice() {
    let (_dir, core, server, user) = watching();
    let (now, _) = retire::inbox_later(&user);
    for raw in &now {
        server.deliver(raw);
    }
    check(&core);
    let first = counts(&core);
    assert!(!first.is_empty(), "{:?}", finish(&core).watch);

    let ctx = core.context(UPLINK).unwrap();
    assert_eq!(uplink::copy_connect(&ctx, &user, PASSWORD).unwrap(), None);
    check(&core);
    assert_eq!(
        counts(&core),
        first,
        "a fresh read replaces, it does not add"
    );
    assert_eq!(
        finish(&core).watch.forwarded,
        9,
        "{:?}",
        finish(&core).watch
    );

    deliver(&server, &user, &d37(6, 1));
    let mut asked = 0;
    let run = uplink::run_watch_job(&ctx, &mut || {
        asked += 1;
        asked > 1
    })
    .unwrap();
    assert_eq!(run, freeorbit_plugin_api::JobRun::Paused);
    assert_eq!(counts(&core), first, "a paused check saves nothing");
    check(&core);
    assert_eq!(counts(&core)[N6], first[N6] + 1, "then counts it once");
}

#[test]
fn watching_goes_on_after_finishing_until_it_is_stopped() {
    // GM-21.11
    let (_dir, core, server, user) = watching();
    deliver(&server, &user, &d37(2, 1));
    check(&core);
    let ctx = core.context(UPLINK).unwrap();
    uplink::set_backup(&ctx, BackupState::Done).unwrap();
    uplink::retire(&ctx, RetireChoice::Dormant).unwrap();
    assert_eq!(
        ctx.journey_status().unwrap(),
        uplink::JourneyStatus::Finished
    );

    deliver(&server, &user, &d37(6, 1));
    assert!(uplink::watch_should_check(&ctx).unwrap());
    check(&core);
    assert_eq!(pending(&core), names(&[N2, N6]));

    uplink::watch_set_stopped(&ctx, true, &[]).unwrap();
    deliver(&server, &user, &d37(3, 2));
    assert!(!uplink::watch_should_check(&ctx).unwrap());
    check(&core);
    assert_eq!(
        pending(&core),
        names(&[N2, N6]),
        "stopped proposes nothing and keeps what waits"
    );

    uplink::watch_set_stopped(&ctx, false, &[]).unwrap();
    check(&core);
    assert!(pending(&core).contains(N3), "watching can start again");
}

#[test]
fn a_refused_sign_in_offers_a_newer_takeout() {
    let (_dir, core, _server, _user) = watching();
    let ctx = core.context(UPLINK).unwrap();
    ctx.set_server_secret("new-mailbox-imap", "new-mailbox-password", "not-it")
        .unwrap();
    check(&core);
    let watch = finish(&core).watch;
    assert_eq!(watch.problem, Some(uplink::WatchProblem::Refused));
    assert_eq!(watch.mode, uplink::WatchMode::Takeout);
}

#[test]
fn a_new_sign_in_clears_a_refusal_and_the_watch_goes_on() {
    let (_dir, core, _server, user) = watching();
    let ctx = core.context(UPLINK).unwrap();
    ctx.set_server_secret("new-mailbox-imap", "new-mailbox-password", "not-it")
        .unwrap();
    check(&core);
    assert!(
        !uplink::watch_should_check(&ctx).unwrap(),
        "a refused password is not tried again by itself"
    );
    assert_eq!(uplink::copy_connect(&ctx, &user, PASSWORD).unwrap(), None);
    assert_eq!(finish(&core).watch.problem, None);
    assert!(uplink::watch_should_check(&ctx).unwrap());
}

#[test]
fn a_pause_stops_the_watch_between_batches() {
    let (_dir, core, server, user) = watching();
    deliver(&server, &user, &d37(1, 1));
    let ctx = core.context(UPLINK).unwrap();
    let mut asked = 0;
    let run = uplink::run_watch_job(&ctx, &mut || {
        asked += 1;
        asked > 1
    })
    .unwrap();
    assert_eq!(run, freeorbit_plugin_api::JobRun::Paused);
}

#[test]
fn a_mailbox_with_no_listener_keeps_trying_and_a_good_check_clears_it() {
    let (_dir, core, server, _user) = watching();
    let port = server.imap_port;
    let closed = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    core.approve_host(UPLINK, uplink::COPY_HOST_ID, "127.0.0.1", closed)
        .unwrap();
    let ctx = core.context(UPLINK).unwrap();
    assert_eq!(
        ctx.server_secret(uplink::COPY_HOST_ID, "new-mailbox-password")
            .unwrap(),
        None,
        "a password stays with the server it was saved for"
    );
    ctx.set_server_secret(uplink::COPY_HOST_ID, "new-mailbox-password", PASSWORD)
        .unwrap();
    check(&core);
    let watch = finish(&core).watch;
    assert_eq!(watch.problem, Some(uplink::WatchProblem::Unreachable));
    assert_eq!(watch.mode, uplink::WatchMode::Mailbox, "Check now stays");
    assert!(watch.failed.is_some());
    assert!(uplink::watch_should_check(&ctx).unwrap());

    core.approve_host(UPLINK, uplink::COPY_HOST_ID, "127.0.0.1", port)
        .unwrap();
    ctx.set_server_secret(uplink::COPY_HOST_ID, "new-mailbox-password", PASSWORD)
        .unwrap();
    check(&core);
    let watch = finish(&core).watch;
    assert_eq!(watch.problem, None);
    assert_eq!(watch.failed, None);
}

/// Proton cannot be read, so the step offers a newer Takeout (GM-21).
fn proton() -> (tempfile::TempDir, Core) {
    ready("proton", freeorbit_testdata_uplink::new_provider::MARA)
}

fn read_watch_archive(core: &Core, files: &[(String, Vec<u8>)], name: &str) {
    let path = core.data_dir().join(name);
    write_file(
        &path,
        &zip_bytes(files, freeorbit_testdata_base::DEFAULT_SEED).unwrap(),
    )
    .unwrap();
    core.note_file(UPLINK, uplink::WATCH_FILE_KEY, &path)
        .unwrap();
    uplink::run_watch_takeout_job(&core.context(UPLINK).unwrap(), &mut || false).unwrap();
}

#[test]
fn a_newer_takeout_proposes_new_senders_and_leaves_prepare_and_the_move_alone() {
    // GM-21.6
    let (_dir, core) = proton();
    let ctx = core.context(UPLINK).unwrap();
    let watch = finish(&core).watch;
    assert_eq!(watch.problem, Some(uplink::WatchProblem::NoImap));
    assert!(!uplink::watch_should_check(&ctx).unwrap());

    let summary_before = uplink::takeout_summary(&ctx).unwrap();
    let file_before = ctx.file(uplink::FILE_KEY).unwrap().map(|f| f.name);
    let move_before = format!("{:?}", uplink::move_state(&ctx, &[]).unwrap());
    let rows_before = checklist(&core).len();

    read_watch_archive(
        &core,
        &retire::newer_takeout(freeorbit_testdata_base::DEFAULT_SEED),
        "Takeout-newer.zip",
    );
    assert_eq!(pending(&core), names(&[N2, N3, N6]));
    assert_eq!(uplink::takeout_summary(&ctx).unwrap(), summary_before);
    assert_eq!(
        ctx.file(uplink::FILE_KEY).unwrap().map(|f| f.name),
        file_before
    );
    assert_eq!(
        format!("{:?}", uplink::move_state(&ctx, &[]).unwrap()),
        move_before
    );
    assert_eq!(checklist(&core).len(), rows_before);
    assert!(finish(&core).watch.archive_read.is_some());
}

#[test]
fn the_prepare_archive_again_proposes_nothing() {
    let (_dir, core) = proton();
    let again = freeorbit_testdata_uplink::checklist_mailbox::build(
        freeorbit_testdata_uplink::checklist_mailbox::Profile::Tiny,
        freeorbit_testdata_base::DEFAULT_SEED,
    );
    read_watch_archive(&core, &again.files, "Takeout-again.zip");
    assert!(pending(&core).is_empty());
}

#[test]
fn retire_waits_for_the_backup_and_either_choice_finishes() {
    // GM-23.1
    let (_dir, core) = proton();
    let ctx = core.context(UPLINK).unwrap();
    assert!(uplink::retire(&ctx, RetireChoice::Dormant).is_err());
    assert_eq!(
        ctx.journey_status().unwrap(),
        uplink::JourneyStatus::InProgress
    );

    uplink::set_backup(&ctx, BackupState::Skipped).unwrap();
    let view = finish(&core);
    assert_eq!(view.backup, BackupState::Skipped);
    assert!(view.backup_on.is_some());
    let to_do = checklist(&core)
        .iter()
        .filter(|row| row.status == ServiceStatus::Todo)
        .count();
    assert_eq!(view.to_do as usize, to_do, "the to-do rows");

    uplink::retire(&ctx, RetireChoice::Deleted).unwrap();
    let view = finish(&core);
    assert_eq!(view.retired, Some(RetireChoice::Deleted));
    assert!(view
        .delete_page
        .starts_with("https://myaccount.google.com/"));
    assert_eq!(
        ctx.journey_status().unwrap(),
        uplink::JourneyStatus::Finished
    );
}

#[test]
fn still_to_do_counts_only_to_do_rows_including_added_names() {
    let (_dir, core) = proton();
    let ctx = core.context(UPLINK).unwrap();
    let marks = ["done", "skipped", "delete-account", "unsubscribe"];
    for (n, row) in checklist(&core).iter().enumerate() {
        uplink::set_status(&ctx, &row.organization, marks[n % marks.len()]).unwrap();
    }
    assert_eq!(finish(&core).to_do, 0, "retire-none-to-do");
    uplink::add_service(&ctx, "Corner Bakery").unwrap();
    assert_eq!(finish(&core).to_do, 1, "retire-added-name-to-do");
    uplink::set_backup(&ctx, BackupState::Done).unwrap();
    uplink::retire(&ctx, RetireChoice::Dormant).unwrap();
}

#[test]
fn delete_knows_when_forwarding_is_on_and_move_is_not_checked() {
    // GM-23.10, GM-23.11
    let (_dir, core) = proton();
    let ctx = core.context(UPLINK).unwrap();
    let view = finish(&core);
    assert!(!view.forwarding_on);
    assert!(!view.move_checked, "nothing copied, so nothing checked");
    uplink::forward_step(&ctx, uplink::ForwardStep::OnKeepingCopy).unwrap();
    assert!(finish(&core).forwarding_on);
    uplink::forward_step(&ctx, uplink::ForwardStep::Off).unwrap();
    assert!(!finish(&core).forwarding_on);
}
