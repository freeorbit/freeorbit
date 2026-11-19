//! The IMAP copy (GM-07, GM-10) of DS-GM-35 `tiny` into the provider stand-in,
//! in process. Each test starts its own.

use std::collections::BTreeSet;

use freeorbit_core::Core;
use freeorbit_plugin_api::JobRun;
use freeorbit_uplink::{self as uplink, FolderState};

use crate::greenmail::DropProxy;
use crate::new_provider::{MARA, PASSWORD};
use crate::prepared::provider_stand_in;
use crate::stand_in::mailbox::MailboxStandIn;

const UPLINK: &str = freeorbit_uplink::ID;

/// A provider stand-in of this test's own, and the mailbox user it plays.
fn provider() -> (MailboxStandIn, String) {
    (provider_stand_in(MARA).unwrap(), MARA.to_owned())
}

/// DS-GM-35 `tiny` (DS-GM-27 tiny with four user labels) read, Fastmail set up at
/// `user`, and the server approved at `port`.
fn ready(port: u16, user: &str) -> (tempfile::TempDir, Core) {
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    let files = crate::forwarding::files(crate::forwarding::Profile::Tiny, crate::DEFAULT_SEED);
    crate::prepared::read_zip(&core, "Takeout.zip", &files).unwrap();
    crate::prepared::set_up(&core, "fastmail", user).unwrap();
    // `Receipts ✓` copies too: its name goes in modified UTF-7 (38j2).
    core.approve_host(UPLINK, uplink::COPY_HOST_ID, "127.0.0.1", port)
        .unwrap();
    (dir, core)
}

fn state(core: &Core) -> uplink::MoveState {
    let jobs = core.jobs().unwrap();
    uplink::move_state(&core.context(UPLINK).unwrap(), &jobs).unwrap()
}

fn copy(core: &Core) -> uplink::CopyView {
    state(core).copy.expect("Fastmail is copied over IMAP")
}

fn folder_names(core: &Core) -> Vec<String> {
    state(core).folders.into_iter().map(|f| f.name).collect()
}

fn start(core: &Core) {
    let included: BTreeSet<String> = state(core)
        .folders
        .into_iter()
        .filter(|f| f.included)
        .map(|f| f.name)
        .collect();
    uplink::copy_begin(&core.context(UPLINK).unwrap(), &included).unwrap();
}

fn run(core: &Core, pause: &mut dyn FnMut() -> bool) -> JobRun {
    uplink::run_copy_job(&core.context(UPLINK).unwrap(), pause).unwrap()
}

#[test]
fn a_wrong_password_is_refused_and_not_kept() {
    let (server, user) = provider();
    let (_dir, core) = ready(server.imap_port, &user);
    let ctx = core.context(UPLINK).unwrap();
    let refused = uplink::copy_connect(&ctx, &user, "not-it", &folder_names(&core)).unwrap();
    assert!(refused.unwrap().contains("did not accept"));
    assert!(!copy(&core).connected);
    assert_eq!(
        uplink::copy_connect(&ctx, &user, PASSWORD, &folder_names(&core)).unwrap(),
        None
    );
    let view = copy(&core);
    assert!(view.connected);
    let inbox = view.folders.iter().find(|f| f.name == "Inbox").unwrap();
    assert_eq!(inbox.destination.as_deref(), Some("INBOX"));
    assert!(!inbox.new_folder);
    let bank = view
        .folders
        .iter()
        .find(|f| f.name == "Money/Bank")
        .unwrap();
    assert!(bank.new_folder);
}

/// A sign-in before the archive's folders were known leaves them with no
/// row; Start copying gives each ticked one its destination and copies it,
/// so none is passed over without a word (37n).
#[test]
fn folders_found_after_the_sign_in_are_still_copied() {
    let (server, user) = provider();
    let (_dir, core) = ready(server.imap_port, &user);
    let ctx = core.context(UPLINK).unwrap();
    uplink::copy_connect(&ctx, &user, PASSWORD, &[]).unwrap();
    start(&core);
    assert_eq!(run(&core, &mut || false), JobRun::Finished);
    let view = copy(&core);
    let ticked: Vec<_> = view.folders.iter().filter(|f| f.included).collect();
    assert!(!ticked.is_empty());
    for folder in ticked {
        assert_eq!(
            folder.state,
            FolderState::Copied,
            "{}: {}",
            folder.name,
            folder.message
        );
        assert_eq!(folder.copied, folder.count, "{}", folder.name);
        assert!(
            folder.destination.as_deref().is_some_and(|d| !d.is_empty()),
            "{}",
            folder.name
        );
    }
}

#[test]
fn every_ticked_folder_is_copied_and_counted_and_a_retry_adds_nothing() {
    let (server, user) = provider();
    let (_dir, core) = ready(server.imap_port, &user);
    let ctx = core.context(UPLINK).unwrap();
    uplink::copy_connect(&ctx, &user, PASSWORD, &folder_names(&core)).unwrap();
    start(&core);
    assert_eq!(run(&core, &mut || false), JobRun::Finished);
    let view = copy(&core);
    for folder in view.folders.iter().filter(|f| f.included) {
        assert_eq!(
            folder.state,
            FolderState::Copied,
            "{}: {}",
            folder.name,
            folder.message
        );
        assert_eq!(folder.copied, folder.count, "{}", folder.name);
    }
    // A label's name goes on the wire in modified UTF-7 (RFC 3501 5.1.3), so
    // the server files `Receipts ✓` where the count looks for it.
    let created: Vec<String> = server
        .log()
        .into_iter()
        .filter(|entry| entry.command == "CREATE")
        .map(|entry| entry.detail)
        .collect();
    assert!(
        created.iter().any(|name| name.contains("Receipts &JxM-")),
        "{created:?}"
    );
    assert!(
        !created.iter().any(|name| name.contains('✓')),
        "{created:?}"
    );
    assert!(!server.folder("Receipts &JxM-").is_empty());
    assert_eq!(uplink::copy_count(&ctx).unwrap(), None);
    let counted = copy(&core);
    for folder in counted.folders.iter().filter(|f| f.included) {
        assert_eq!(folder.counted, Some(folder.count), "{}", folder.name);
    }
    assert!(counted.checked);

    // A second run of every folder adds no duplicates.
    uplink::copy_connect(&ctx, &user, PASSWORD, &folder_names(&core)).unwrap();
    start(&core);
    run(&core, &mut || false);
    uplink::copy_count(&ctx).unwrap();
    for folder in copy(&core).folders.iter().filter(|f| f.included) {
        assert_eq!(
            folder.counted,
            Some(folder.count),
            "{} after a retry",
            folder.name
        );
    }
}

#[test]
fn a_dropped_connection_fails_the_folders_and_a_retry_finishes_without_duplicates() {
    let (server, user) = provider();
    let proxy = DropProxy::start(server.imap_port, 4_000).unwrap();
    let (_dir, core) = ready(proxy.port, &user);
    let ctx = core.context(UPLINK).unwrap();
    uplink::copy_connect(&ctx, &user, PASSWORD, &folder_names(&core)).unwrap();
    start(&core);
    run(&core, &mut || false);
    let failed = copy(&core);
    let failures: Vec<_> = failed
        .folders
        .iter()
        .filter(|f| f.state == FolderState::Failed)
        .collect();
    assert!(!failures.is_empty());
    assert!(failures
        .iter()
        .all(|f| f.message.starts_with("The connection dropped.")));
    assert_eq!(state(&core).mail.state, uplink::ItemState::Failed);

    proxy.stop_dropping();
    start(&core);
    assert_eq!(run(&core, &mut || false), JobRun::Finished);
    uplink::copy_count(&ctx).unwrap();
    for folder in copy(&core).folders.iter().filter(|f| f.included) {
        assert_eq!(
            folder.state,
            FolderState::Copied,
            "{}: {}",
            folder.name,
            folder.message
        );
        assert_eq!(folder.counted, Some(folder.count), "{}", folder.name);
    }
}

#[test]
fn a_copy_that_loses_its_archive_leaves_no_folder_copying() {
    let (server, user) = provider();
    let (_dir, core) = ready(server.imap_port, &user);
    let ctx = core.context(UPLINK).unwrap();
    uplink::copy_connect(&ctx, &user, PASSWORD, &folder_names(&core)).unwrap();
    start(&core);
    std::fs::remove_file(core.data_dir().join("Takeout.zip")).unwrap();
    assert!(uplink::run_copy_job(&ctx, &mut || false).is_err());
    let folders = copy(&core).folders;
    assert!(folders.iter().all(|f| f.state != FolderState::Copying));
    assert!(folders
        .iter()
        .filter(|f| f.state == FolderState::Failed)
        .all(|f| !f.message.is_empty()));
}

#[test]
fn a_paused_copy_resumes_where_it_stopped() {
    let (server, user) = provider();
    let (_dir, core) = ready(server.imap_port, &user);
    let ctx = core.context(UPLINK).unwrap();
    uplink::copy_connect(&ctx, &user, PASSWORD, &folder_names(&core)).unwrap();
    start(&core);
    let mut calls = 0;
    assert_eq!(
        run(&core, &mut || {
            calls += 1;
            calls == 12
        }),
        JobRun::Paused
    );
    assert_eq!(run(&core, &mut || false), JobRun::Finished);
    uplink::copy_count(&ctx).unwrap();
    assert!(copy(&core).checked);
}

#[test]
fn a_new_archive_forgets_the_copy_but_keeps_the_sign_in() {
    let (server, user) = provider();
    let (_dir, core) = ready(server.imap_port, &user);
    let ctx = core.context(UPLINK).unwrap();
    uplink::copy_connect(&ctx, &user, PASSWORD, &folder_names(&core)).unwrap();
    start(&core);
    run(&core, &mut || false);
    uplink::clear_takeout(&ctx).unwrap();
    uplink::read_takeout(&ctx, &mut || false).unwrap();
    let view = copy(&core);
    assert!(view.connected);
    assert!(view.folders.iter().all(|f| f.state != FolderState::Copied));
    uplink::copy_disconnect(&ctx).unwrap();
    assert!(!copy(&core).connected);
}
