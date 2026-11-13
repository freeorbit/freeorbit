use std::collections::BTreeSet;

use freeorbit_core::Core;
use freeorbit_uplink as gmail;

use super::fixtures::{inbox, INBOXES};
use super::states::{self, N2, N3, N6};
use super::*;
use crate::scenarios::build;
use crate::stand_in::mailbox::{Config, Imap, MailboxStandIn};
use crate::uplink::new_provider::{Script, MARA, PASSWORD};
use crate::uplink::prepared::connect_new_mailbox;

const UPLINK: &str = freeorbit_uplink::ID;

fn pending(core: &Core) -> BTreeSet<String> {
    gmail::finish_view(&core.context(UPLINK).unwrap(), &[])
        .unwrap()
        .watch
        .pending
        .into_iter()
        .map(|p| p.organization)
        .collect()
}

#[test]
fn d37_has_thirteen_messages_dated_after_the_stamp_but_one() {
    let all = mail();
    assert_eq!(all.len(), 13);
    let before = all
        .iter()
        .filter(|m| {
            m.date.as_deref().is_some_and(|d| {
                d.contains("Oct")
                    && !d.starts_with("29")
                    && !d.starts_with("30")
                    && !d.starts_with("31")
            })
        })
        .count();
    assert_eq!(before, 1, "R-145: one Date before 2026-10-28");
    let (now, later) = inbox_later(MARA);
    assert_eq!((now.len(), later.len()), (12, 1));
    for raw in now.iter().chain(&later) {
        let text = String::from_utf8_lossy(raw);
        assert!(
            text.contains("DLPH-D37-CANARY-BODY-") && text.contains("DLPH-D37-CANARY-ADDRESS-"),
            "R-21"
        );
    }
    assert_eq!(flood(MARA).len(), 5_000);
    assert_eq!(d37_manifest_json(), d37_manifest_json(), "R-38");
}

/// Where the app today differs from `retire/watch.md` and `watch-faults.md`.
/// The test fails when one is fixed, so the list only shrinks.
const WATCH_GAPS: &[&str] = &["straggle-google-own: proposes {\"google.com\"}"];

#[test]
fn proposals_name_n2_n3_and_n6_only() {
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    let d39 = states::proposals(&core).unwrap().unwrap();
    assert_eq!(
        pending(&core),
        BTreeSet::from([N2.to_owned(), N3.to_owned(), N6.to_owned()]),
        "R-146"
    );
    let log = d39.log();
    assert!(
        log.iter().all(|l| !l.refused && l.protocol == "IMAP"),
        "R-133: D39 logs reads only"
    );
    assert!(log
        .iter()
        .filter(|l| l.command.contains("FETCH"))
        .all(|l| l.detail.ends_with("headers")));
    let view = gmail::finish_view(&core.context(UPLINK).unwrap(), &[]).unwrap();
    let tidewater = view
        .watch
        .pending
        .iter()
        .find(|p| p.organization == N6)
        .unwrap();
    assert!(
        !tidewater.name.to_lowercase().contains("sendgrid"),
        "R-104: {}",
        tidewater.name
    );

    // N3 stays dismissed after its third mail and a restart (R-147).
    let ctx = core.context(UPLINK).unwrap();
    gmail::watch_decide(&ctx, N3, false).unwrap();
    d39.release_later();
    gmail::run_watch_job(&ctx, &mut || false).unwrap();
    drop(ctx);
    drop(core);
    let core = crate::open(dir.path()).unwrap();
    assert!(!pending(&core).contains(N3));
}

#[test]
fn the_watch_and_retire_states_hold_what_they_say() {
    let (_dir, core) = build("gmail-watch-decided");
    let ctx = core.context(UPLINK).unwrap();
    let finish = gmail::finish_view(&ctx, &[]).unwrap();
    assert_eq!(
        finish.to_do, 8,
        "R-151: S1, S3, S4, S8, S9, S11, S12, and N2"
    );
    let rows = gmail::scan_status(&ctx, None).unwrap().services;
    assert!(rows
        .iter()
        .any(|r| r.organization == N6 && r.status == gmail::ServiceStatus::Done));
    assert!(rows
        .iter()
        .any(|r| r.organization == N2 && r.status == gmail::ServiceStatus::Todo));

    let (_dir, core) = build("gmail-watch-unreadable");
    let watch = gmail::finish_view(&core.context(UPLINK).unwrap(), &[])
        .unwrap()
        .watch;
    assert_eq!(watch.mode, gmail::WatchMode::Takeout, "R-130");

    let (_dir, core) = build("gmail-watch-newer-takeout");
    let got = pending(&core);
    assert_eq!(
        got,
        BTreeSet::from([N2.to_owned(), N3.to_owned(), N6.to_owned()]),
        "R-148"
    );

    let (_dir, core) = build("gmail-watch-stopped");
    assert!(
        gmail::finish_view(&core.context(UPLINK).unwrap(), &[])
            .unwrap()
            .watch
            .stopped
    );

    for (state, backup, retired, to_do) in [
        (
            "gmail-retire-start",
            gmail::BackupState::NotStarted,
            None,
            8,
        ),
        ("gmail-retire-backed-up", gmail::BackupState::Done, None, 8),
        (
            "gmail-retire-delete-warned",
            gmail::BackupState::Done,
            None,
            8,
        ),
        (
            "gmail-retire-backup-skipped",
            gmail::BackupState::Skipped,
            None,
            8,
        ),
        (
            "gmail-retire-nothing-left",
            gmail::BackupState::Done,
            None,
            0,
        ),
        (
            "gmail-finished-kept-dormant",
            gmail::BackupState::Done,
            Some(gmail::RetireChoice::Dormant),
            8,
        ),
        (
            "gmail-finished-delete-started",
            gmail::BackupState::Done,
            Some(gmail::RetireChoice::Deleted),
            8,
        ),
        (
            "gmail-retire-start-two-new",
            gmail::BackupState::NotStarted,
            None,
            7,
        ),
        (
            "gmail-retire-dormant-chosen",
            gmail::BackupState::Done,
            None,
            7,
        ),
    ] {
        let (dir, core) = build(state);
        drop(core);
        let core = crate::open(dir.path()).unwrap();
        let ctx = core.context(UPLINK).unwrap();
        let finish = gmail::finish_view(&ctx, &[]).unwrap();
        assert_eq!(finish.backup, backup, "R-150: {state}");
        assert_eq!(finish.retired, retired, "{state}");
        assert_eq!(finish.to_do, to_do, "R-151: {state}");
        assert!(!finish.watch.stopped, "R-147: watching on in {state}");
        let forward = gmail::move_state(&ctx, &[]).unwrap().forward;
        assert!(forward.turned_on, "forwarding still on in {state}");
        let finished = ctx.journey_status().unwrap() == gmail::JourneyStatus::Finished;
        assert_eq!(finished, retired.is_some(), "{state}");
    }

    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    states::dormant_proton(&core).unwrap();
    let finish = gmail::finish_view(&core.context(UPLINK).unwrap(), &[]).unwrap();
    assert_eq!(finish.retired, Some(gmail::RetireChoice::Dormant));
    assert_eq!(finish.watch.mode, gmail::WatchMode::Takeout, "rm-proton");
}

/// Run the watch from `gmail-watch-ready` against a D39 whose INBOX is `mail`.
fn proposals_from(mail: Vec<Vec<u8>>, setup: impl Fn(&Core)) -> BTreeSet<String> {
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    states::ready(&core, Script::Ok).unwrap();
    setup(&core);
    let mut config = Config::new(MARA, PASSWORD, Imap::ReadOnly);
    config.inbox = mail;
    let d39 = MailboxStandIn::start(config).unwrap();
    connect_new_mailbox(&core, &d39, MARA).unwrap();
    gmail::run_watch_job(&core.context(UPLINK).unwrap(), &mut || false).unwrap();
    pending(&core)
}

/// The stored INBOX fixtures of `watch-faults.md`, each from `gmail-watch-ready`.
#[test]
fn each_stored_inbox_proposes_as_its_row_says() {
    let mut gaps = Vec::new();
    for fixture in INBOXES.iter().filter(|f| **f != "straggle-after-accept") {
        let raw: Vec<Vec<u8>> = inbox(fixture).iter().map(|m| m.raw(MARA)).collect();
        let got = proposals_from(raw, |_| {});
        let want: BTreeSet<String> = match *fixture {
            "straggle-dup-forward" => [N2.to_owned()].into(),
            "straggle-encoded-kind" => ["encoded-kind.test".to_owned()].into(),
            "straggle-list-header" => ["listonly.test".to_owned()].into(),
            "straggle-bad-dates" => ["baddates.test".to_owned()].into(),
            "straggle-forged-forward" => ["forged-forward.test".to_owned()].into(),
            _ => BTreeSet::new(),
        };
        if got != want {
            gaps.push(format!("{fixture}: proposes {got:?}"));
        }
    }
    gaps.sort();
    assert_eq!(gaps, WATCH_GAPS);
}

/// straggle-flood, straggle-drop-mid, and straggle-auth-refused, each a D39 script.
#[test]
fn the_d39_watch_scripts_read_as_their_rows_say() {
    let flooded = proposals_from(flood(MARA), |_| {});
    assert_eq!(
        flooded.len(),
        FLOOD_NEW,
        "straggle-flood: exactly 40 proposed"
    );

    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    let d39 = states::ready(&core, Script::InboxDrop).unwrap().unwrap();
    let ctx = core.context(UPLINK).unwrap();
    gmail::run_watch_job(&ctx, &mut || false).unwrap();
    gmail::run_watch_job(&ctx, &mut || false).unwrap();
    assert_eq!(
        pending(&core).len(),
        3,
        "straggle-drop-mid: the full set after Check now, none doubled"
    );
    assert!(d39.log().iter().any(|l| l.command == "DROP"));

    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    // The sign-in Move kept, then every LOGIN turned down.
    let refusing = states::ready(&core, Script::Ok).unwrap().unwrap();
    refusing.refuse_logins();
    gmail::run_watch_job(&core.context(UPLINK).unwrap(), &mut || false).unwrap();
    let watch = gmail::finish_view(&core.context(UPLINK).unwrap(), &[])
        .unwrap()
        .watch;
    assert!(
        pending(&core).is_empty() && !watch.stopped,
        "straggle-auth-refused"
    );
    assert!(
        refusing.log().iter().any(|l| l.command == "LOGIN"),
        "{:?} {:?}",
        watch.problem,
        refusing.log()
    );
    assert_eq!(watch.problem, Some(gmail::WatchProblem::Refused));
}

#[test]
fn straggle_after_accept_makes_no_new_proposal() {
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    states::decided(&core).unwrap();
    let mut config = Config::new(MARA, PASSWORD, Imap::ReadOnly);
    config.inbox = inbox("straggle-after-accept")
        .iter()
        .map(|m| m.raw(MARA))
        .collect();
    let d39 = MailboxStandIn::start(config).unwrap();
    connect_new_mailbox(&core, &d39, MARA).unwrap();
    gmail::run_watch_job(&core.context(UPLINK).unwrap(), &mut || false).unwrap();
    assert!(!pending(&core).contains(N2), "R-147");
}

#[test]
fn the_two_new_states_keep_n2_and_n6_to_review_and_count_neither() {
    for state in ["gmail-retire-start-two-new", "gmail-retire-dormant-chosen"] {
        let (_dir, core) = build(state);
        assert_eq!(
            pending(&core),
            BTreeSet::from([N2.to_owned(), N6.to_owned()]),
            "R-147: {state}"
        );
        let rows = gmail::scan_status(&core.context(UPLINK).unwrap(), None)
            .unwrap()
            .services;
        assert_eq!(
            rows.len(),
            12,
            "R-151: nothing added until accepted in {state}"
        );
        assert_eq!(core.journey_place().unwrap().unwrap().item, "retire");
    }
    let (_dir, core) = build("gmail-finished-delete-started");
    assert!(pending(&core).is_empty(), "nothing new to review");
}
