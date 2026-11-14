use std::collections::BTreeSet;

use freeorbit_core::Core;
use freeorbit_uplink as gmail;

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
    assert_eq!(before, 1, "R-GM-145: one Date before 2026-10-28");
    let (now, later) = inbox_later(MARA);
    assert_eq!((now.len(), later.len()), (12, 1));
    for raw in now.iter().chain(&later) {
        let text = String::from_utf8_lossy(raw);
        assert!(
            text.contains("DLPH-D37-CANARY-BODY-") && text.contains("DLPH-D37-CANARY-ADDRESS-"),
            "R-GM-21"
        );
    }
    assert_eq!(flood(MARA).len(), 5_000);
    assert_eq!(d37_manifest_json(), d37_manifest_json(), "R-GM-38");
}

#[test]
fn proposals_name_n2_n3_and_n6_only() {
    // C-GM-204, C-GM-205, C-GM-209, C-GM-212, R-GM-62
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    let d39 = states::proposals(&core).unwrap().unwrap();
    assert_eq!(
        pending(&core),
        BTreeSet::from([N2.to_owned(), N3.to_owned(), N6.to_owned()]),
        "R-GM-146"
    );
    let log = d39.log();
    assert!(
        log.iter().all(|l| !l.refused && l.protocol == "IMAP"),
        "R-GM-133: DS-GM-39 logs reads only"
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
        "R-GM-104: {}",
        tidewater.name
    );

    // N3 stays dismissed after its third mail and a restart (R-GM-147).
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
    // C-GM-189, C-GM-191, C-GM-195, C-GM-199, C-GM-208, C-GM-211
    let (_dir, core) = build("gmail-watch-decided");
    let ctx = core.context(UPLINK).unwrap();
    let finish = gmail::finish_view(&ctx, &[]).unwrap();
    assert_eq!(
        finish.to_do, 8,
        "R-GM-151: S1, S3, S4, S8, S9, S11, S12, and N2"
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
    assert_eq!(watch.mode, gmail::WatchMode::Takeout, "R-GM-130");

    let (_dir, core) = build("gmail-watch-newer-takeout");
    let got = pending(&core);
    assert_eq!(
        got,
        BTreeSet::from([N2.to_owned(), N3.to_owned(), N6.to_owned()]),
        "R-GM-148"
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
        assert_eq!(finish.backup, backup, "R-GM-150: {state}");
        assert_eq!(finish.retired, retired, "{state}");
        assert_eq!(finish.to_do, to_do, "R-GM-151: {state}");
        assert!(!finish.watch.stopped, "R-GM-147: watching on in {state}");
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
    assert_eq!(
        finish.watch.mode,
        gmail::WatchMode::Takeout,
        "gmail-finished-dormant-proton"
    );
}

/// Run the watch from `gmail-watch-ready` against a DS-GM-39 whose INBOX is `mail`.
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

/// The `inbox-read` input classes of `retire/watch.md` (GM-21, R-GM-157): the
/// watch's IMAP read of DS-GM-39, each from `gmail-watch-ready`. What the read's
/// messages propose is `straggler-mail`, tested in the plugin's watch.
#[test]
fn each_inbox_read_class_proposes_as_its_expect() {
    let empty = proposals_from(Vec::new(), |_| {});
    assert!(empty.is_empty(), "Empty: no proposal");

    let flooded = proposals_from(flood(MARA), |_| {});
    assert_eq!(flooded.len(), FLOOD_NEW, "Huge: exactly the manifest's 40");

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
        "Sign-in refused: no proposal, watching stays on"
    );
    assert!(
        refusing.log().iter().any(|l| l.command == "LOGIN"),
        "{:?} {:?}",
        watch.problem,
        refusing.log()
    );
    assert_eq!(watch.problem, Some(gmail::WatchProblem::Refused));
}

/// `straggle-drop-mid` (R-GM-147, R-GM-157): the first read drops, Check now reads it all.
#[test]
fn straggle_drop_mid_gives_the_full_set_after_check_now() {
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    let d39 = states::ready(&core, Script::InboxDrop).unwrap().unwrap();
    let ctx = core.context(UPLINK).unwrap();
    gmail::run_watch_job(&ctx, &mut || false).unwrap();
    gmail::run_watch_job(&ctx, &mut || false).unwrap();
    assert_eq!(pending(&core).len(), 3, "the full set, none doubled");
    assert!(d39.log().iter().any(|l| l.command == "DROP"));
}

/// `straggle-repeat`, its after-accept value (R-GM-147): N2's next mail after
/// N2 is accepted is no new proposal.
#[test]
fn straggle_repeat_after_accept_makes_no_new_proposal() {
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    states::decided(&core).unwrap();
    let mut again = mail()
        .into_iter()
        .find(|m| m.n == 2)
        .expect("DS-GM-37 has N2");
    again.k = 3;
    again.subject = "Another receipt from Dropbox".into();
    let mut config = Config::new(MARA, PASSWORD, Imap::ReadOnly);
    config.inbox = vec![again.raw(MARA)];
    let d39 = MailboxStandIn::start(config).unwrap();
    connect_new_mailbox(&core, &d39, MARA).unwrap();
    gmail::run_watch_job(&core.context(UPLINK).unwrap(), &mut || false).unwrap();
    assert!(!pending(&core).contains(N2), "R-GM-147");
}

#[test]
fn the_two_new_states_keep_n2_and_n6_to_review_and_count_neither() {
    // C-GM-207
    for state in ["gmail-retire-start-two-new", "gmail-retire-dormant-chosen"] {
        let (_dir, core) = build(state);
        assert_eq!(
            pending(&core),
            BTreeSet::from([N2.to_owned(), N6.to_owned()]),
            "R-GM-147: {state}"
        );
        let rows = gmail::scan_status(&core.context(UPLINK).unwrap(), None)
            .unwrap()
            .services;
        assert_eq!(
            rows.len(),
            12,
            "R-GM-151: nothing added until accepted in {state}"
        );
        assert_eq!(core.journey_place().unwrap().unwrap().item, "retire");
    }
    let (_dir, core) = build("gmail-finished-delete-started");
    assert!(pending(&core).is_empty(), "nothing new to review");
}
