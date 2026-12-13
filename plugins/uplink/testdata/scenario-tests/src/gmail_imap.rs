//! Gmail over IMAP (GM-26) against DS-GM-28's stand-in mailbox, `tiny`: the
//! sign-in, the read that stands in for an archive, the scan, the copy into
//! the new mailbox, an archive beside it for contacts, and a disconnect. Each
//! test starts its own in-process stand-ins: DS-GM-28's Gmail, read-only, and the
//! new mailbox, writable.

use std::collections::{BTreeMap, BTreeSet};

use freeorbit_core::Core;
use freeorbit_uplink::{self as uplink, FolderState};

use freeorbit_testdata_base::stand_in::mailbox::MailboxStandIn;
use freeorbit_testdata_base::DEFAULT_SEED;
use freeorbit_testdata_uplink::assess::{self, imap, Form, Profile};
use freeorbit_testdata_uplink::new_provider::{MARA, PASSWORD as NEW_PASSWORD};
use freeorbit_testdata_uplink::prepared::provider_stand_in;

const UPLINK: &str = freeorbit_uplink::ID;

/// DS-GM-27 `tiny`'s counts, which DS-GM-28 `tiny` gives too.
fn tiny() -> assess::Counts {
    assess::counts(&assess::build(Profile::Tiny, DEFAULT_SEED))
}

/// DS-GM-28's folder counts under the names the app shows.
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

/// Write the DS-GM-27 `profile` archive in the app home, pick it, and read it.
fn read_archive(core: &Core, profile: Profile) {
    let folder = core.data_dir().join(format!("d27-{}", profile.name()));
    let parts =
        assess::write_parts(&assess::build(profile, DEFAULT_SEED), Form::Zip, &folder).unwrap();
    freeorbit_testdata_uplink::assess::files::choose(core, &parts).unwrap();
    let ctx = core.context(UPLINK).unwrap();
    uplink::clear_takeout(&ctx).unwrap();
    uplink::read_takeout(&ctx, &mut || false).unwrap();
}

/// The scan rows of DS-GM-27 `tiny` read as an archive.
fn archive_rows() -> BTreeMap<String, u64> {
    let dir = tempfile::tempdir().unwrap();
    let core = freeorbit_testdata_uplink::testkit::open(dir.path()).unwrap();
    freeorbit_testdata_uplink::testkit::fresh(&core).unwrap();
    core.install(UPLINK, &[]).unwrap();
    core.context(UPLINK).unwrap().start_journey().unwrap();
    read_archive(&core, Profile::Tiny);
    let ctx = core.context(UPLINK).unwrap();
    freeorbit_testdata_uplink::read_scan(&ctx, &mut || false).unwrap();
    rows(&core)
}

fn rows(core: &Core) -> BTreeMap<String, u64> {
    uplink::scan_status(&core.context(UPLINK).unwrap(), None)
        .unwrap()
        .services
        .into_iter()
        .map(|row| (row.organization, row.count))
        .collect()
}

struct Setup {
    _dir: tempfile::TempDir,
    core: Core,
    _gmail: MailboxStandIn,
    _new: MailboxStandIn,
}

/// Fastmail picked with a new address, both servers approved, and DS-GM-28 `tiny`
/// served. Nothing is brought in yet.
fn setup() -> Setup {
    let gmail_side = MailboxStandIn::start(imap::stand_in_config(
        imap::USER,
        imap::PASSWORD,
        Profile::Tiny,
    ))
    .unwrap();
    let new_side = provider_stand_in(MARA).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let core = freeorbit_testdata_uplink::testkit::open(dir.path()).unwrap();
    freeorbit_testdata_uplink::testkit::fresh(&core).unwrap();
    core.install(UPLINK, &[]).unwrap();
    let ctx = core.context(UPLINK).unwrap();
    ctx.start_journey().unwrap();
    uplink::pick_provider(&ctx, "fastmail").unwrap();
    uplink::use_address(&ctx, MARA).unwrap();
    core.approve_host(
        UPLINK,
        uplink::GMAIL_IMAP_HOST_ID,
        "127.0.0.1",
        gmail_side.imap_port,
    )
    .unwrap();
    core.approve_host(
        UPLINK,
        uplink::COPY_HOST_ID,
        "127.0.0.1",
        new_side.imap_port,
    )
    .unwrap();
    Setup {
        _dir: dir,
        core,
        _gmail: gmail_side,
        _new: new_side,
    }
}

/// Sign in to Gmail and run the read, as the app does after Allow and connect.
fn connect(s: &Setup) {
    let ctx = s.core.context(UPLINK).unwrap();
    let signed_in = uplink::gmail_imap_connect(&ctx, imap::USER, imap::PASSWORD).unwrap();
    assert_eq!(signed_in.problem, None);
    uplink::gmail_imap_read(&ctx, &mut || false).unwrap();
}

fn prepare(core: &Core) -> uplink::PrepareStatus {
    uplink::prepare_status(&core.context(UPLINK).unwrap(), None, None).unwrap()
}

fn moving(core: &Core) -> uplink::MoveState {
    uplink::move_state(&core.context(UPLINK).unwrap(), &[]).unwrap()
}

fn folder_count(state: &uplink::MoveState, name: &str) -> u64 {
    state
        .folders
        .iter()
        .find(|f| f.name == name)
        .map(|f| f.count)
        .unwrap_or(0)
}

#[test]
fn a_wrong_app_password_is_refused_and_not_kept() {
    let s = setup();
    let ctx = s.core.context(UPLINK).unwrap();
    let refused = uplink::gmail_imap_connect(&ctx, imap::USER, imap::WRONG_PASSWORD).unwrap();
    assert!(refused.problem.unwrap().contains("did not accept"));
    assert!(refused.steps.is_empty());
    let view = uplink::gmail_imap_view(&ctx).unwrap();
    assert!(!view.connected);
    assert!(!prepare(&s.core).mail_from_gmail);
}

/// An app password typed in groups signs in, and one of white space alone is
/// refused before connecting (GM-26.9, GM-26.10).
// GM-26.9, GM-26.10
#[test]
fn a_grouped_app_password_signs_in_and_a_blank_one_is_refused_first() {
    let s = setup();
    let ctx = s.core.context(UPLINK).unwrap();
    let blank = uplink::gmail_imap_connect(&ctx, imap::USER, " \u{a0}\t\n").unwrap();
    assert_eq!(
        blank.problem.as_deref(),
        Some("Type the app password. Spaces alone are not one.")
    );
    assert!(!uplink::gmail_imap_view(&ctx).unwrap().connected);
    let (head, tail) = imap::PASSWORD.split_at(8);
    let grouped = format!(" {head} \u{a0}{tail}\t");
    let signed_in = uplink::gmail_imap_connect(&ctx, imap::USER, &grouped).unwrap();
    assert_eq!(signed_in.problem, None);
    assert!(uplink::gmail_imap_view(&ctx).unwrap().connected);
}

#[test]
fn the_read_counts_gmail_like_an_archive_and_changes_nothing() {
    // GM-26.4, GM-13.7, GM-19.6
    let s = setup();
    connect(&s);
    let ctx = s.core.context(UPLINK).unwrap();

    let status = prepare(&s.core);
    assert!(status.mail_from_gmail);
    assert!(status.gmail.connected);
    let summary = status.summary.expect("the read saved a summary");
    assert_eq!(summary.messages, tiny().messages);
    assert_eq!(summary.service_estimate, tiny().service_estimate);
    assert_eq!(summary.contacts, 0);
    assert!(summary.missing.contains(&"contacts".to_owned()));
    // Tell says contacts come with a Takeout archive (GM-19.6).
    let tell = uplink::tell_state(&ctx, &[]).unwrap();
    assert!(tell.contacts_need_archive && tell.people.is_empty());
    assert!(!tell.needs_reread);

    let state = moving(&s.core);
    assert!(state.ready && state.mail_from_gmail && !state.archive);
    assert_eq!(folder_count(&state, "Inbox"), served()["Inbox"]);

    // Gmail is the same after the read: every folder holds what it held.
    uplink::gmail_imap_recount(&ctx).unwrap();
    let counted: BTreeMap<String, u64> = uplink::gmail_imap_view(&ctx)
        .unwrap()
        .folders
        .into_iter()
        .map(|f| (f.name, f.count))
        .collect();
    for (folder, n) in served() {
        assert_eq!(counted.get(&folder), Some(&n), "{folder} in {counted:?}");
    }
    assert!(s._gmail.log().iter().all(|l| !l.refused), "no write tried");
}

#[test]
fn the_scan_reads_gmail_over_imap_as_the_archive_scans() {
    // GM-26.4
    let s = setup();
    connect(&s);
    let ctx = s.core.context(UPLINK).unwrap();
    freeorbit_testdata_uplink::read_scan(&ctx, &mut || false).unwrap();
    let scan = uplink::scan_status(&ctx, None).unwrap();
    assert_eq!(scan.phase, uplink::ScanPhase::Done);
    // Inbox mail is in All Mail too, so this also shows one message in two
    // folders is counted once.
    assert_eq!(rows(&s.core), archive_rows(), "the same scan rows");
}

#[test]
fn the_copy_reads_gmail_and_writes_the_new_mailbox() {
    // R-GM-61, GM-07.4
    let s = setup();
    connect(&s);
    let ctx = s.core.context(UPLINK).unwrap();
    let refused = uplink::copy_connect(&ctx, MARA, NEW_PASSWORD).unwrap();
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
    uplink::copy_begin(&ctx, &included).unwrap();
    uplink::run_copy_job(&ctx, &mut || false).unwrap();
    uplink::copy_count(&ctx).unwrap();
    let copy = moving(&s.core).copy.expect("Fastmail is copied over IMAP");
    for folder in copy.folders.iter().filter(|f| f.included) {
        assert_eq!(folder.state, FolderState::Copied, "{}", folder.name);
        assert_eq!(folder.counted, Some(folder.count), "{}", folder.name);
    }
    // A second run adds nothing.
    uplink::copy_begin(&ctx, &included).unwrap();
    uplink::run_copy_job(&ctx, &mut || false).unwrap();
    uplink::copy_count(&ctx).unwrap();
    let copy = moving(&s.core).copy.unwrap();
    assert!(copy.checked);
    // The copy deletes nothing in Gmail: no write is sent, and every folder
    // still holds what it held (GM-07.4).
    const WRITES: [&str; 8] = [
        "STORE", "EXPUNGE", "DELETE", "MOVE", "APPEND", "CREATE", "RENAME", "COPY",
    ];
    let log = s._gmail.log();
    assert!(
        log.iter().any(|l| l.command.eq_ignore_ascii_case("FETCH")),
        "the copy read Gmail"
    );
    let writes: Vec<_> = log
        .iter()
        .filter(|l| l.refused || WRITES.iter().any(|w| l.command.eq_ignore_ascii_case(w)))
        .collect();
    assert!(writes.is_empty(), "{writes:?}");
    uplink::gmail_imap_recount(&ctx).unwrap();
    let counted: BTreeMap<String, u64> = uplink::gmail_imap_view(&ctx)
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
fn an_archive_beside_gmail_adds_only_contacts_and_calendars() {
    // GM-01.12, GM-19.6
    let s = setup();
    connect(&s);
    read_archive(&s.core, Profile::Tiny);

    let status = prepare(&s.core);
    assert!(status.mail_from_gmail, "Gmail is still the mail source");
    let summary = status.summary.unwrap();
    assert_eq!(summary.messages, tiny().messages);
    assert!(summary.contacts > 0);
    assert!(!summary.missing.contains(&"contacts".to_owned()));
    assert_eq!(status.extras, Some(uplink::ReadPhase::Ready));
    let tell = uplink::tell_state(&s.core.context(UPLINK).unwrap(), &[]).unwrap();
    assert!(!tell.contacts_need_archive && !tell.people.is_empty());
    let state = moving(&s.core);
    assert!(state.archive);
    assert_eq!(
        folder_count(&state, "Inbox"),
        served()["Inbox"],
        "the folders are still Gmail's"
    );
}

// GM-26.7
#[test]
fn disconnecting_keeps_what_was_read_until_an_archive_replaces_it() {
    let s = setup();
    connect(&s);
    let ctx = s.core.context(UPLINK).unwrap();
    uplink::gmail_imap_disconnect(&ctx).unwrap();
    let status = prepare(&s.core);
    assert!(!status.gmail.connected);
    assert!(status.mail_from_gmail);
    assert_eq!(status.summary.unwrap().messages, tiny().messages);

    // DS-GM-27 `ines` has 7 messages, so the replaced summary is told apart.
    read_archive(&s.core, Profile::Ines);
    let status = prepare(&s.core);
    assert!(
        !status.mail_from_gmail,
        "the archive is the mail source now"
    );
    assert_ne!(status.summary.unwrap().messages, tiny().messages);
}

/// How many messages the logged FETCHes read whole header blocks for, not
/// Message-ID fields alone.
fn full_headers_fetched(log: &[freeorbit_testdata_base::stand_in::mailbox::Logged]) -> u32 {
    log.iter()
        .filter(|l| l.command.eq_ignore_ascii_case("FETCH"))
        .filter_map(|l| l.detail.strip_suffix(" headers"))
        .filter(|rest| !rest.ends_with(" field"))
        .filter_map(|rest| rest.rsplit_once(' ').map(|(_, set)| set.to_owned()))
        .map(|set| {
            let (from, to) = set.split_once(':').unwrap_or((&set, &set));
            to.parse::<u32>().unwrap() - from.parse::<u32>().unwrap() + 1
        })
        .sum()
}

/// PERF-038: a scan resumed partway reads only the Message-IDs of what it
/// had done, then whole header blocks from there, and ends with the rows a
/// scan in one go gives.
#[test]
fn a_resumed_scan_skims_what_it_did_and_ends_with_the_same_rows() {
    let s = setup();
    connect(&s);
    let ctx = s.core.context(UPLINK).unwrap();
    let mut calls = 0;
    freeorbit_testdata_uplink::read_scan(&ctx, &mut || {
        calls += 1;
        calls == 9
    })
    .unwrap();
    assert_ne!(
        uplink::scan_status(&ctx, None).unwrap().phase,
        uplink::ScanPhase::Done
    );
    let before = s._gmail.log().len();
    freeorbit_testdata_uplink::read_scan(&ctx, &mut || false).unwrap();
    assert_eq!(
        uplink::scan_status(&ctx, None).unwrap().phase,
        uplink::ScanPhase::Done
    );
    assert_eq!(rows(&s.core), archive_rows(), "the same scan rows");
    let resumed = &s._gmail.log()[before..];
    assert!(
        resumed.iter().any(|l| l.detail.ends_with(" field headers")),
        "the done part is skimmed: {resumed:?}"
    );
    let all: u64 = served().values().sum();
    assert!(
        u64::from(full_headers_fetched(resumed)) < all,
        "whole blocks only from where the scan stopped: {resumed:?}"
    );
}

/// PERF-039: the copy fetches bodies several to a round trip, not one each.
#[test]
fn the_copy_fetches_bodies_several_at_a_time() {
    let s = setup();
    connect(&s);
    let ctx = s.core.context(UPLINK).unwrap();
    assert_eq!(
        uplink::copy_connect(&ctx, MARA, NEW_PASSWORD).unwrap(),
        None
    );
    let included: BTreeSet<String> = moving(&s.core)
        .folders
        .into_iter()
        .filter(|f| f.included)
        .map(|f| f.name)
        .collect();
    uplink::copy_begin(&ctx, &included).unwrap();
    uplink::run_copy_job(&ctx, &mut || false).unwrap();
    let log = s._gmail.log();
    let body_fetches: Vec<_> = log.iter().filter(|l| l.detail.ends_with(" body")).collect();
    let bodies: usize = body_fetches
        .iter()
        .map(|l| l.detail.rsplit(' ').nth(1).unwrap().split(',').count())
        .sum();
    assert!(bodies > body_fetches.len(), "{body_fetches:?}");
    assert_eq!(bodies as u64, tiny().messages, "each body read once");
}

/// PERF-040: what a destination folder holds is read a page at a time, and a
/// pause between pages stops the copy before Gmail is read.
#[test]
fn a_pause_stops_reading_a_large_destination_between_pages() {
    use freeorbit_testdata_base::stand_in::mailbox::{Config, Imap};
    let s = setup();
    connect(&s);
    // The new mailbox's Inbox already holds 520 of DS-GM-28 tiny's
    // messages, repeated, so it takes two pages.
    let raws: Vec<Vec<u8>> = imap::mailbox(assess::Profile::Tiny, DEFAULT_SEED)
        .into_iter()
        .map(|(_, _, raw)| raw.replace("\r\n", "\n").replace('\n', "\r\n").into_bytes())
        .collect();
    let mut config = Config::new(MARA, NEW_PASSWORD, Imap::Writable(None));
    config.inbox = raws.iter().cycle().take(520).cloned().collect();
    let full = MailboxStandIn::start(config).unwrap();
    s.core
        .approve_host(UPLINK, uplink::COPY_HOST_ID, "127.0.0.1", full.imap_port)
        .unwrap();
    let ctx = s.core.context(UPLINK).unwrap();
    assert_eq!(
        uplink::copy_connect(&ctx, MARA, NEW_PASSWORD).unwrap(),
        None
    );
    uplink::copy_begin(&ctx, &BTreeSet::from(["Inbox".to_owned()])).unwrap();
    let gmail_before = s._gmail.log().len();
    let mut calls = 0;
    let paused = uplink::run_copy_job(&ctx, &mut || {
        calls += 1;
        calls == 2
    })
    .unwrap();
    assert_eq!(paused, freeorbit_plugin_api::JobRun::Paused);
    let pages: Vec<String> = full
        .log()
        .into_iter()
        .filter(|l| l.command.eq_ignore_ascii_case("FETCH"))
        .map(|l| l.detail)
        .collect();
    assert_eq!(pages, vec!["INBOX 1:500 field headers".to_owned()]);
    assert_eq!(s._gmail.log().len(), gmail_before, "Gmail is not read");

    assert_eq!(
        uplink::run_copy_job(&ctx, &mut || false).unwrap(),
        freeorbit_plugin_api::JobRun::Finished
    );
    assert!(full
        .log()
        .iter()
        .any(|l| l.detail == "INBOX 501:520 field headers"));
}

/// How many messages the FETCHes in a stretch of the stand-in's log read,
/// a UID check counting one.
fn fetches(log: &[freeorbit_testdata_base::stand_in::mailbox::Logged]) -> u32 {
    log.iter()
        .filter(|l| l.command.eq_ignore_ascii_case("FETCH"))
        .filter_map(|l| l.detail.strip_suffix(" headers"))
        .map(|rest| rest.strip_suffix(" field").unwrap_or(rest))
        .filter_map(|rest| rest.rsplit_once(' ').map(|(_, set)| set.to_owned()))
        .map(|set| {
            let (from, to) = set.split_once(':').unwrap_or((&set, &set));
            to.parse::<u32>().unwrap() - from.parse::<u32>().unwrap() + 1
        })
        .sum()
}

/// PERF-038: a Gmail read paused partway keeps what it read and where, and
/// the next read goes on past it, fetching fewer messages than a read from
/// the start, and ends with what a read in one go gives.
#[test]
fn a_paused_gmail_read_goes_on_from_its_place() {
    let whole = setup();
    let from_start = whole._gmail.log().len();
    connect(&whole);
    let whole_fetches = fetches(&whole._gmail.log()[from_start..]);

    let s = setup();
    let ctx = s.core.context(UPLINK).unwrap();
    let signed_in = uplink::gmail_imap_connect(&ctx, imap::USER, imap::PASSWORD).unwrap();
    assert_eq!(signed_in.problem, None);
    let mut calls = 0;
    let first = uplink::gmail_imap_read(&ctx, &mut || {
        calls += 1;
        calls == 2
    })
    .unwrap();
    assert_eq!(first, freeorbit_plugin_api::JobRun::Paused);
    assert!(
        prepare(&s.core).summary.is_none(),
        "no summary while paused"
    );
    let before = s._gmail.log().len();
    let second = uplink::gmail_imap_read(&ctx, &mut || false).unwrap();
    assert_eq!(second, freeorbit_plugin_api::JobRun::Finished);
    let resumed = fetches(&s._gmail.log()[before..]);
    assert!(
        resumed < whole_fetches,
        "{resumed} messages fetched after the pause, {whole_fetches} from the start"
    );

    let summary = prepare(&s.core).summary.expect("the read finished");
    let one_go = prepare(&whole.core).summary.unwrap();
    assert_eq!(summary, one_go, "the same summary as a read in one go");
    assert_eq!(moving(&s.core).folders, moving(&whole.core).folders);
}

/// ERR-083: signing in again over a paused read starts the read over: none
/// of the read before is kept, and the summary is what one read gives.
#[test]
fn signing_in_again_starts_a_paused_read_over() {
    let whole = setup();
    let from_start = whole._gmail.log().len();
    connect(&whole);
    let whole_fetches = fetches(&whole._gmail.log()[from_start..]);

    let s = setup();
    let ctx = s.core.context(UPLINK).unwrap();
    uplink::gmail_imap_connect(&ctx, imap::USER, imap::PASSWORD).unwrap();
    let mut calls = 0;
    let first = uplink::gmail_imap_read(&ctx, &mut || {
        calls += 1;
        calls == 2
    })
    .unwrap();
    assert_eq!(first, freeorbit_plugin_api::JobRun::Paused);
    let signed_in = uplink::gmail_imap_connect(&ctx, imap::USER, imap::PASSWORD).unwrap();
    assert_eq!(signed_in.problem, None);
    let before = s._gmail.log().len();
    uplink::gmail_imap_read(&ctx, &mut || false).unwrap();
    let again = fetches(&s._gmail.log()[before..]);
    assert_eq!(again, whole_fetches, "the read started over");
    assert_eq!(
        prepare(&s.core).summary.unwrap(),
        prepare(&whole.core).summary.unwrap()
    );
}
