//! The IMAP copy (GM-07, GM-10) into GreenMail. One container serves every
//! test in the run, and each test signs in as its own mailbox user. When
//! Podman is missing they say so and pass.

use std::collections::BTreeSet;

use dealphabet_core::Core;
use dealphabet_degoogle_gmail::{self as gmail, FolderState};
use dealphabet_plugin_api::JobRun;

use crate::greenmail::{self, DropProxy, Greenmail, PASSWORD};

const GMAIL: &str = "degoogle-gmail";

/// The shared GreenMail and a mailbox user for this test.
fn greenmail() -> Option<(&'static Greenmail, String)> {
    let Some(server) = greenmail::shared() else {
        eprintln!("skipped: Podman is not installed, so there is no GreenMail");
        return None;
    };
    Some((server, greenmail::next_user()))
}

/// The tiny archive read, Fastmail picked, the new address kept, and the
/// server approved at `port`.
fn ready(port: u16, user: &str) -> (tempfile::TempDir, Core) {
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    crate::scenarios::fresh(&core).unwrap();
    core.install(GMAIL, &[]).unwrap();
    let ctx = core.context(GMAIL).unwrap();
    gmail::start_journey(&ctx).unwrap();
    let path = core.data_dir().join("Takeout.zip");
    let built = crate::degoogle_gmail::takeout::build(
        crate::degoogle_gmail::takeout::Profile::Tiny,
        crate::DEFAULT_SEED,
    );
    crate::degoogle_gmail::takeout::write_zip(&built, &path).unwrap();
    core.note_file(GMAIL, gmail::FILE_KEY, &path).unwrap();
    gmail::read_takeout(&ctx, &mut || false).unwrap();
    gmail::pick_provider(&ctx, "fastmail").unwrap();
    gmail::use_address(&ctx, user).unwrap();
    core.approve_host(GMAIL, gmail::COPY_HOST_ID, "127.0.0.1", port)
        .unwrap();
    (dir, core)
}

fn state(core: &Core) -> gmail::MoveState {
    let jobs = core.jobs().unwrap();
    gmail::move_state(&core.context(GMAIL).unwrap(), &jobs).unwrap()
}

fn copy(core: &Core) -> gmail::CopyView {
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
    gmail::copy_begin(&core.context(GMAIL).unwrap(), &included).unwrap();
}

fn run(core: &Core, pause: &mut dyn FnMut() -> bool) -> JobRun {
    gmail::run_copy_job(&core.context(GMAIL).unwrap(), pause).unwrap()
}

#[test]
fn a_wrong_password_is_refused_and_not_kept() {
    let Some((server, user)) = greenmail() else {
        return;
    };
    let (_dir, core) = ready(server.port, &user);
    let ctx = core.context(GMAIL).unwrap();
    let refused = gmail::copy_connect(&ctx, &user, "not-it", &folder_names(&core)).unwrap();
    assert!(refused.unwrap().contains("did not accept"));
    assert!(!copy(&core).connected);
    assert_eq!(
        gmail::copy_connect(&ctx, &user, PASSWORD, &folder_names(&core)).unwrap(),
        None
    );
    let view = copy(&core);
    assert!(view.connected);
    let inbox = view.folders.iter().find(|f| f.name == "Inbox").unwrap();
    assert_eq!(inbox.destination.as_deref(), Some("INBOX"));
    assert!(!inbox.new_folder);
    let family = view.folders.iter().find(|f| f.name == "Family").unwrap();
    assert!(family.new_folder);
}

#[test]
fn every_ticked_folder_is_copied_and_counted_and_a_retry_adds_nothing() {
    let Some((server, user)) = greenmail() else {
        return;
    };
    let (_dir, core) = ready(server.port, &user);
    let ctx = core.context(GMAIL).unwrap();
    gmail::copy_connect(&ctx, &user, PASSWORD, &folder_names(&core)).unwrap();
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
    assert_eq!(gmail::copy_count(&ctx).unwrap(), None);
    let counted = copy(&core);
    for folder in counted.folders.iter().filter(|f| f.included) {
        assert_eq!(folder.counted, Some(folder.count), "{}", folder.name);
    }
    assert!(counted.checked);

    // A second run of every folder adds no duplicates.
    gmail::copy_connect(&ctx, &user, PASSWORD, &folder_names(&core)).unwrap();
    start(&core);
    run(&core, &mut || false);
    gmail::copy_count(&ctx).unwrap();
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
    let Some((server, user)) = greenmail() else {
        return;
    };
    let proxy = DropProxy::start(server.port, 4_000).unwrap();
    let (_dir, core) = ready(proxy.port, &user);
    let ctx = core.context(GMAIL).unwrap();
    gmail::copy_connect(&ctx, &user, PASSWORD, &folder_names(&core)).unwrap();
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
    assert_eq!(state(&core).mail.state, gmail::ItemState::Failed);

    proxy.stop_dropping();
    start(&core);
    assert_eq!(run(&core, &mut || false), JobRun::Finished);
    gmail::copy_count(&ctx).unwrap();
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
    let Some((server, user)) = greenmail() else {
        return;
    };
    let (_dir, core) = ready(server.port, &user);
    let ctx = core.context(GMAIL).unwrap();
    gmail::copy_connect(&ctx, &user, PASSWORD, &folder_names(&core)).unwrap();
    start(&core);
    std::fs::remove_file(core.data_dir().join("Takeout.zip")).unwrap();
    assert!(gmail::run_copy_job(&ctx, &mut || false).is_err());
    let folders = copy(&core).folders;
    assert!(folders.iter().all(|f| f.state != FolderState::Copying));
    assert!(folders
        .iter()
        .filter(|f| f.state == FolderState::Failed)
        .all(|f| !f.message.is_empty()));
}

#[test]
fn a_paused_copy_resumes_where_it_stopped() {
    let Some((server, user)) = greenmail() else {
        return;
    };
    let (_dir, core) = ready(server.port, &user);
    let ctx = core.context(GMAIL).unwrap();
    gmail::copy_connect(&ctx, &user, PASSWORD, &folder_names(&core)).unwrap();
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
    gmail::copy_count(&ctx).unwrap();
    assert!(copy(&core).checked);
}

#[test]
fn a_new_archive_forgets_the_copy_but_keeps_the_sign_in() {
    let Some((server, user)) = greenmail() else {
        return;
    };
    let (_dir, core) = ready(server.port, &user);
    let ctx = core.context(GMAIL).unwrap();
    gmail::copy_connect(&ctx, &user, PASSWORD, &folder_names(&core)).unwrap();
    start(&core);
    run(&core, &mut || false);
    gmail::clear_takeout(&ctx).unwrap();
    gmail::read_takeout(&ctx, &mut || false).unwrap();
    let view = copy(&core);
    assert!(view.connected);
    assert!(view.folders.iter().all(|f| f.state != FolderState::Copied));
    gmail::copy_disconnect(&ctx).unwrap();
    assert!(!copy(&core).connected);
}
