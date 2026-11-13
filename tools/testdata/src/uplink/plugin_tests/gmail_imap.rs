//! Gmail over IMAP (GM-26) against D28's stand-in mailbox, `tiny`: the
//! sign-in, the read that stands in for an archive, the scan, the copy into
//! the new mailbox, an archive beside it for contacts, and a disconnect. Each
//! test has its own Gmail and new-mailbox users on the shared GreenMail, so
//! the password is the shared one, not D28's (R-98 is the `gmail-imap-`
//! states'). When Podman is missing they say so and pass.

use std::collections::{BTreeMap, BTreeSet};

use freeorbit_core::Core;
use freeorbit_uplink::{self as gmail, FolderState};

use crate::greenmail::{self, Greenmail, PASSWORD};
use crate::uplink::assess::{self, imap, Form, Profile};
use crate::DEFAULT_SEED;

const UPLINK: &str = freeorbit_uplink::ID;

/// D27 `tiny`'s counts, which D28 `tiny` gives too (R-97).
fn tiny() -> assess::Counts {
    assess::counts(&assess::build(Profile::Tiny, DEFAULT_SEED))
}

/// D28's folder counts under the names the app shows.
fn served() -> BTreeMap<String, u64> {
    imap::folder_counts(Profile::Tiny, DEFAULT_SEED)
        .into_iter()
        .map(|(folder, n)| {
            let name = match folder {
                "INBOX" => "Inbox",
                other => other.trim_start_matches("[Gmail]/"),
            };
            (name.to_owned(), n)
        })
        .collect()
}

/// Write the D27 `profile` archive in the app home, pick it, and read it.
fn read_archive(core: &Core, profile: Profile) {
    let folder = core.data_dir().join(format!("d27-{}", profile.name()));
    let parts =
        assess::write_parts(&assess::build(profile, DEFAULT_SEED), Form::Zip, &folder).unwrap();
    core.note_file(UPLINK, gmail::FILE_KEY, &parts[0]).unwrap();
    let ctx = core.context(UPLINK).unwrap();
    gmail::clear_takeout(&ctx).unwrap();
    gmail::read_takeout(&ctx, &mut || false).unwrap();
}

/// The scan rows of D27 `tiny` read as an archive, for R-97.
fn archive_rows() -> BTreeMap<String, u64> {
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    crate::scenarios::fresh(&core).unwrap();
    core.install(UPLINK, &[]).unwrap();
    core.context(UPLINK).unwrap().start_journey().unwrap();
    read_archive(&core, Profile::Tiny);
    let ctx = core.context(UPLINK).unwrap();
    gmail::read_scan(&ctx, &mut || false).unwrap();
    rows(&core)
}

fn rows(core: &Core) -> BTreeMap<String, u64> {
    gmail::scan_status(&core.context(UPLINK).unwrap(), None)
        .unwrap()
        .services
        .into_iter()
        .map(|row| (row.organization, row.count))
        .collect()
}

struct Setup {
    _dir: tempfile::TempDir,
    core: Core,
    gmail_user: String,
    new_user: String,
}

/// Fastmail picked with a new address, both servers approved, and D28 `tiny`
/// seeded. Nothing is brought in yet.
fn setup() -> Option<(&'static Greenmail, Setup)> {
    let Some(server) = greenmail::shared() else {
        eprintln!("skipped: Podman is not installed, so there is no GreenMail");
        return None;
    };
    let gmail_user = greenmail::next_user();
    let new_user = greenmail::next_user();
    greenmail::fill(
        server.port,
        &gmail_user,
        PASSWORD,
        &imap::FOLDERS,
        &imap::mailbox(Profile::Tiny, DEFAULT_SEED),
    )
    .expect("D28 tiny is seeded");
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    crate::scenarios::fresh(&core).unwrap();
    core.install(UPLINK, &[]).unwrap();
    let ctx = core.context(UPLINK).unwrap();
    ctx.start_journey().unwrap();
    gmail::pick_provider(&ctx, "fastmail").unwrap();
    gmail::use_address(&ctx, &new_user).unwrap();
    core.approve_host(UPLINK, gmail::GMAIL_IMAP_HOST_ID, "127.0.0.1", server.port)
        .unwrap();
    core.approve_host(UPLINK, gmail::COPY_HOST_ID, "127.0.0.1", server.port)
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
    let ctx = s.core.context(UPLINK).unwrap();
    let signed_in = gmail::gmail_imap_connect(&ctx, &s.gmail_user, PASSWORD).unwrap();
    assert_eq!(signed_in.problem, None);
    gmail::gmail_imap_read(&ctx, &mut || false).unwrap();
}

fn prepare(core: &Core) -> gmail::PrepareStatus {
    gmail::prepare_status(&core.context(UPLINK).unwrap(), None, None).unwrap()
}

fn moving(core: &Core) -> gmail::MoveState {
    gmail::move_state(&core.context(UPLINK).unwrap(), &[]).unwrap()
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
    let ctx = s.core.context(UPLINK).unwrap();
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
    let ctx = s.core.context(UPLINK).unwrap();

    let status = prepare(&s.core);
    assert!(status.mail_from_gmail);
    assert!(status.gmail.connected);
    let summary = status.summary.expect("the read saved a summary");
    assert_eq!(summary.messages, tiny().messages, "R-97");
    assert_eq!(summary.service_estimate, tiny().service_estimate, "R-97");
    assert_eq!(summary.contacts, 0);
    assert!(summary.missing.contains(&"contacts".to_owned()));

    let state = moving(&s.core);
    assert!(state.ready && state.mail_from_gmail && !state.archive);
    assert_eq!(folder_count(&state, "Inbox"), served()["Inbox"]);

    // Gmail is the same after the read: every folder holds what it held.
    gmail::gmail_imap_recount(&ctx).unwrap();
    let counted: BTreeMap<String, u64> = gmail::gmail_imap_view(&ctx)
        .unwrap()
        .folders
        .into_iter()
        .map(|f| (f.name, f.count))
        .collect();
    for (folder, n) in served() {
        assert_eq!(counted.get(&folder), Some(&n), "{folder} in {counted:?}");
    }
}

#[test]
fn the_scan_reads_gmail_over_imap_as_the_archive_scans() {
    let Some((_, s)) = setup() else { return };
    connect(&s);
    let ctx = s.core.context(UPLINK).unwrap();
    gmail::read_scan(&ctx, &mut || false).unwrap();
    let scan = gmail::scan_status(&ctx, None).unwrap();
    assert_eq!(scan.phase, gmail::ScanPhase::Done);
    // Inbox mail is in All Mail too, so this also shows one message in two
    // folders is counted once.
    assert_eq!(rows(&s.core), archive_rows(), "R-97: the same scan rows");
}

#[test]
fn the_copy_reads_gmail_and_writes_the_new_mailbox() {
    let Some((_, s)) = setup() else { return };
    connect(&s);
    let ctx = s.core.context(UPLINK).unwrap();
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
    if served().contains_key("Spam") {
        assert!(!included.contains("Spam"), "Spam is left out by default");
    }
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
    read_archive(&s.core, Profile::Tiny);

    let status = prepare(&s.core);
    assert!(status.mail_from_gmail, "Gmail is still the mail source");
    let summary = status.summary.unwrap();
    assert_eq!(summary.messages, tiny().messages);
    assert!(summary.contacts > 0);
    assert!(!summary.missing.contains(&"contacts".to_owned()));
    assert_eq!(status.extras, Some(gmail::ReadPhase::Ready));
    let state = moving(&s.core);
    assert!(state.archive);
    assert_eq!(
        folder_count(&state, "Inbox"),
        served()["Inbox"],
        "the folders are still Gmail's"
    );
}

#[test]
fn disconnecting_keeps_what_was_read_until_an_archive_replaces_it() {
    let Some((_, s)) = setup() else { return };
    connect(&s);
    let ctx = s.core.context(UPLINK).unwrap();
    gmail::gmail_imap_disconnect(&ctx).unwrap();
    let status = prepare(&s.core);
    assert!(!status.gmail.connected);
    assert!(status.mail_from_gmail);
    assert_eq!(status.summary.unwrap().messages, tiny().messages);

    // D27 `ines` has 7 messages, so the replaced summary is told apart.
    read_archive(&s.core, Profile::Ines);
    let status = prepare(&s.core);
    assert!(
        !status.mail_from_gmail,
        "the archive is the mail source now"
    );
    assert_ne!(status.summary.unwrap().messages, tiny().messages);
}
