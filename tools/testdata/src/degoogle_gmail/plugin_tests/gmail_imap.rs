//! Gmail over IMAP (GM-26) against a Gmail-shaped GreenMail mailbox: the
//! sign-in, the read that stands in for an archive, the scan, the copy into
//! the new mailbox, an archive beside it for contacts, and a disconnect. Each
//! test has its own Gmail and new-mailbox users. When Podman is missing they
//! say so and pass.

use std::collections::BTreeSet;

use dealphabet_core::Core;
use dealphabet_degoogle_gmail::{self as gmail, FolderState};

use crate::degoogle_gmail::gmail_mailbox;
use crate::greenmail::{self, Greenmail, PASSWORD};

const GMAIL: &str = "degoogle-gmail";

struct Setup {
    _dir: tempfile::TempDir,
    core: Core,
    gmail_user: String,
    new_user: String,
}

/// Fastmail picked with a new address, both servers approved, and the Gmail
/// mailbox seeded. Nothing is brought in yet.
fn setup() -> Option<(&'static Greenmail, Setup)> {
    let Some(server) = greenmail::shared() else {
        eprintln!("skipped: Podman is not installed, so there is no GreenMail");
        return None;
    };
    let gmail_user = greenmail::next_user();
    let new_user = greenmail::next_user();
    gmail_mailbox::seed(server.port, &gmail_user).expect("the Gmail mailbox is seeded");
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    crate::scenarios::fresh(&core).unwrap();
    core.install(GMAIL, &[]).unwrap();
    let ctx = core.context(GMAIL).unwrap();
    gmail::start_journey(&ctx).unwrap();
    gmail::pick_provider(&ctx, "fastmail").unwrap();
    gmail::use_address(&ctx, &new_user).unwrap();
    core.approve_host(GMAIL, gmail::GMAIL_IMAP_HOST_ID, "127.0.0.1", server.port)
        .unwrap();
    core.approve_host(GMAIL, gmail::COPY_HOST_ID, "127.0.0.1", server.port)
        .unwrap();
    Some((
        server,
        Setup {
            _dir: dir,
            core,
            gmail_user,
            new_user,
        },
    ))
}

/// Sign in to Gmail and run the read, as the app does after Allow and connect.
fn connect(s: &Setup) {
    let ctx = s.core.context(GMAIL).unwrap();
    let signed_in = gmail::gmail_imap_connect(&ctx, &s.gmail_user, PASSWORD).unwrap();
    assert_eq!(signed_in.problem, None);
    gmail::gmail_imap_read(&ctx, &mut || false).unwrap();
}

fn prepare(core: &Core) -> gmail::PrepareStatus {
    gmail::prepare_status(&core.context(GMAIL).unwrap(), None, None).unwrap()
}

fn moving(core: &Core) -> gmail::MoveState {
    gmail::move_state(&core.context(GMAIL).unwrap(), &[]).unwrap()
}

fn folder_count(state: &gmail::MoveState, name: &str) -> u64 {
    state
        .folders
        .iter()
        .find(|f| f.name == name)
        .map(|f| f.count)
        .unwrap_or(0)
}

#[test]
fn a_wrong_app_password_is_refused_and_not_kept() {
    let Some((_, s)) = setup() else { return };
    let ctx = s.core.context(GMAIL).unwrap();
    let refused = gmail::gmail_imap_connect(&ctx, &s.gmail_user, "not-it").unwrap();
    assert!(refused.problem.unwrap().contains("did not accept"));
    assert!(refused.steps.is_empty());
    let view = gmail::gmail_imap_view(&ctx).unwrap();
    assert!(!view.connected);
    assert!(!prepare(&s.core).mail_from_gmail);
}

#[test]
fn the_read_counts_gmail_like_an_archive_and_changes_nothing() {
    let Some((_, s)) = setup() else { return };
    connect(&s);
    let ctx = s.core.context(GMAIL).unwrap();

    let status = prepare(&s.core);
    assert!(status.mail_from_gmail);
    assert!(status.gmail.connected);
    let summary = status.summary.expect("the read saved a summary");
    assert_eq!(summary.messages, gmail_mailbox::mailbox().len() as u64);
    assert_eq!(summary.contacts, 0);
    assert!(summary.missing.contains(&"contacts".to_owned()));

    let state = moving(&s.core);
    assert!(state.ready && state.mail_from_gmail && !state.archive);
    assert_eq!(folder_count(&state, "Inbox"), 2);
    assert_eq!(folder_count(&state, "Sent"), 1);
    assert_eq!(folder_count(&state, "Receipts"), 2);
    assert_eq!(folder_count(&state, "Archived"), 1);
    assert_eq!(folder_count(&state, "Spam"), 1);

    // Gmail is the same after the read: every folder holds what it held.
    gmail::gmail_imap_recount(&ctx).unwrap();
    let counted = gmail::gmail_imap_view(&ctx).unwrap().folders;
    for (folder, n) in gmail_mailbox::folder_counts() {
        let shown = match folder {
            "INBOX" => "Inbox",
            "[Gmail]/All Mail" => "All Mail",
            "[Gmail]/Sent Mail" => "Sent Mail",
            "[Gmail]/Spam" => "Spam",
            other => other,
        };
        let got = counted.iter().find(|f| f.name == shown).map(|f| f.count);
        assert_eq!(got, Some(n), "{folder}");
    }
}

#[test]
fn the_scan_reads_gmail_over_imap() {
    let Some((_, s)) = setup() else { return };
    connect(&s);
    let ctx = s.core.context(GMAIL).unwrap();
    gmail::read_scan(&ctx, &mut || false).unwrap();
    let scan = gmail::scan_status(&ctx, None).unwrap();
    assert_eq!(scan.phase, gmail::ScanPhase::Done);
    let names: Vec<String> = scan
        .services
        .iter()
        .map(|f| f.organization.clone())
        .collect();
    assert!(
        names.iter().any(|n| n.contains("quill-mark")),
        "found {names:?}"
    );
    let quill = scan
        .services
        .iter()
        .find(|f| f.organization.contains("quill-mark"))
        .unwrap();
    assert_eq!(quill.count, 2, "a message in two folders is counted once");
}

#[test]
fn the_copy_reads_gmail_and_writes_the_new_mailbox() {
    let Some((_, s)) = setup() else { return };
    connect(&s);
    let ctx = s.core.context(GMAIL).unwrap();
    let names: Vec<String> = moving(&s.core)
        .folders
        .into_iter()
        .map(|f| f.name)
        .collect();
    let refused = gmail::copy_connect(&ctx, &s.new_user, PASSWORD, &names).unwrap();
    assert_eq!(refused, None);
    let included: BTreeSet<String> = moving(&s.core)
        .folders
        .into_iter()
        .filter(|f| f.included)
        .map(|f| f.name)
        .collect();
    assert!(!included.contains("Spam"), "Spam is left out by default");
    gmail::copy_begin(&ctx, &included).unwrap();
    gmail::run_copy_job(&ctx, &mut || false).unwrap();
    gmail::copy_count(&ctx).unwrap();
    let copy = moving(&s.core).copy.expect("Fastmail is copied over IMAP");
    for folder in copy.folders.iter().filter(|f| f.included) {
        assert_eq!(folder.state, FolderState::Copied, "{}", folder.name);
        assert_eq!(folder.counted, Some(folder.count), "{}", folder.name);
    }
    // A second run adds nothing.
    gmail::copy_begin(&ctx, &included).unwrap();
    gmail::run_copy_job(&ctx, &mut || false).unwrap();
    gmail::copy_count(&ctx).unwrap();
    let copy = moving(&s.core).copy.unwrap();
    assert!(copy.checked);
}

#[test]
fn an_archive_beside_gmail_adds_only_contacts_and_calendars() {
    let Some((_, s)) = setup() else { return };
    connect(&s);
    let ctx = s.core.context(GMAIL).unwrap();
    let path = s.core.data_dir().join("Takeout.zip");
    let built = crate::degoogle_gmail::takeout::build(
        crate::degoogle_gmail::takeout::Profile::Tiny,
        crate::DEFAULT_SEED,
    );
    crate::degoogle_gmail::takeout::write_zip(&built, &path).unwrap();
    s.core.note_file(GMAIL, gmail::FILE_KEY, &path).unwrap();
    gmail::clear_takeout(&ctx).unwrap();
    gmail::read_takeout(&ctx, &mut || false).unwrap();

    let status = prepare(&s.core);
    assert!(status.mail_from_gmail, "Gmail is still the mail source");
    let summary = status.summary.unwrap();
    assert_eq!(summary.messages, gmail_mailbox::mailbox().len() as u64);
    assert!(summary.contacts > 0);
    assert!(!summary.missing.contains(&"contacts".to_owned()));
    assert_eq!(status.extras, Some(gmail::ReadPhase::Ready));
    let state = moving(&s.core);
    assert!(state.archive);
    assert_eq!(
        folder_count(&state, "Receipts"),
        2,
        "the folders are still Gmail's"
    );
}

#[test]
fn disconnecting_keeps_what_was_read_until_an_archive_replaces_it() {
    let Some((_, s)) = setup() else { return };
    connect(&s);
    let ctx = s.core.context(GMAIL).unwrap();
    gmail::gmail_imap_disconnect(&ctx).unwrap();
    let status = prepare(&s.core);
    assert!(!status.gmail.connected);
    assert!(status.mail_from_gmail);
    assert_eq!(
        status.summary.unwrap().messages,
        gmail_mailbox::mailbox().len() as u64
    );

    let path = s.core.data_dir().join("Takeout.zip");
    let built = crate::degoogle_gmail::takeout::build(
        crate::degoogle_gmail::takeout::Profile::Tiny,
        crate::DEFAULT_SEED,
    );
    crate::degoogle_gmail::takeout::write_zip(&built, &path).unwrap();
    s.core.note_file(GMAIL, gmail::FILE_KEY, &path).unwrap();
    gmail::clear_takeout(&ctx).unwrap();
    gmail::read_takeout(&ctx, &mut || false).unwrap();
    let status = prepare(&s.core);
    assert!(
        !status.mail_from_gmail,
        "the archive is the mail source now"
    );
    assert_ne!(
        status.summary.unwrap().messages,
        gmail_mailbox::mailbox().len() as u64
    );
}
