use std::collections::BTreeSet;

use freeorbit_core::Core;
use freeorbit_uplink as uplink;

use super::states::{self, N2, N3, N6};
use super::*;
use crate::new_provider::MARA;
use crate::testkit::build;

const UPLINK: &str = freeorbit_uplink::ID;

fn pending(core: &Core) -> BTreeSet<String> {
    uplink::finish_view(&core.context(UPLINK).unwrap(), &[])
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
    assert_eq!(before, 1, "one Date before 2026-10-28");
    let (now, later) = inbox_later(MARA);
    assert_eq!((now.len(), later.len()), (12, 1));
    for raw in now.iter().chain(&later) {
        let text = String::from_utf8_lossy(raw);
        assert!(
            text.contains("DLPH-D37-CANARY-BODY-") && text.contains("DLPH-D37-CANARY-ADDRESS-"),
            "R-GM-21"
        );
    }
    assert!(d37_manifest_json().contains("\"retire\""));
}

#[test]
fn proposals_name_n2_n3_and_n6_only() {
    // GM-21.10, GM-21.5, R-GM-133
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    let d39 = states::proposals(&core).unwrap().unwrap();
    assert_eq!(
        pending(&core),
        BTreeSet::from([N2.to_owned(), N3.to_owned(), N6.to_owned()]),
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
    let view = uplink::finish_view(&core.context(UPLINK).unwrap(), &[]).unwrap();
    let tidewater = view
        .watch
        .pending
        .iter()
        .find(|p| p.organization == N6)
        .unwrap();
    assert!(
        !tidewater.name.to_lowercase().contains("sendgrid"),
        "{}",
        tidewater.name
    );

    // N3 stays dismissed after its third mail and a restart.
    let ctx = core.context(UPLINK).unwrap();
    uplink::watch_decide(&ctx, N3, false).unwrap();
    d39.release_later();
    uplink::run_watch_job(&ctx, &mut || false).unwrap();
    drop(ctx);
    drop(core);
    let core = crate::open(dir.path()).unwrap();
    assert!(!pending(&core).contains(N3));
}

#[test]
fn the_watch_and_retire_states_hold_what_they_say() {
    // GM-23.4, GM-23.1, GM-23.5, GM-21.2, GM-21.4, GM-21.7
    let (_dir, core) = build("gmail-watch-decided");
    let ctx = core.context(UPLINK).unwrap();
    let finish = uplink::finish_view(&ctx, &[]).unwrap();
    assert_eq!(finish.to_do, 8, "S1, S3, S4, S8, S9, S11, S12, and N2");
    let rows = uplink::scan_status(&ctx, None).unwrap().services;
    assert!(rows
        .iter()
        .any(|r| r.organization == N6 && r.status == uplink::ServiceStatus::Done));
    assert!(rows
        .iter()
        .any(|r| r.organization == N2 && r.status == uplink::ServiceStatus::Todo));

    let (_dir, core) = build("gmail-watch-unreadable");
    let watch = uplink::finish_view(&core.context(UPLINK).unwrap(), &[])
        .unwrap()
        .watch;
    assert_eq!(watch.mode, uplink::WatchMode::Takeout);

    let (_dir, core) = build("gmail-watch-newer-takeout");
    let got = pending(&core);
    assert_eq!(
        got,
        BTreeSet::from([N2.to_owned(), N3.to_owned(), N6.to_owned()]),
        "R-GM-148"
    );

    let (_dir, core) = build("gmail-watch-stopped");
    assert!(
        uplink::finish_view(&core.context(UPLINK).unwrap(), &[])
            .unwrap()
            .watch
            .stopped
    );

    for (state, backup, retired, to_do) in [
        (
            "gmail-retire-start",
            uplink::BackupState::NotStarted,
            None,
            8,
        ),
        ("gmail-retire-backed-up", uplink::BackupState::Done, None, 8),
        (
            "gmail-retire-delete-warned",
            uplink::BackupState::Done,
            None,
            8,
        ),
        (
            "gmail-retire-backup-skipped",
            uplink::BackupState::Skipped,
            None,
            8,
        ),
        (
            "gmail-retire-nothing-left",
            uplink::BackupState::Done,
            None,
            0,
        ),
        (
            "gmail-finished-kept-dormant",
            uplink::BackupState::Done,
            Some(uplink::RetireChoice::Dormant),
            8,
        ),
        (
            "gmail-finished-delete-started",
            uplink::BackupState::Done,
            Some(uplink::RetireChoice::Deleted),
            8,
        ),
        (
            "gmail-retire-start-two-new",
            uplink::BackupState::NotStarted,
            None,
            7,
        ),
        (
            "gmail-retire-dormant-chosen",
            uplink::BackupState::Done,
            None,
            7,
        ),
    ] {
        let (dir, core) = build(state);
        drop(core);
        let core = crate::open(dir.path()).unwrap();
        let ctx = core.context(UPLINK).unwrap();
        let finish = uplink::finish_view(&ctx, &[]).unwrap();
        assert_eq!(finish.backup, backup, "{state}");
        assert_eq!(finish.retired, retired, "{state}");
        assert_eq!(finish.to_do, to_do, "{state}");
        assert!(!finish.watch.stopped, "watching on in {state}");
        let forward = uplink::move_state(&ctx, &[]).unwrap().forward;
        assert!(forward.turned_on, "forwarding still on in {state}");
        let finished = ctx.journey_status().unwrap() == uplink::JourneyStatus::Finished;
        assert_eq!(finished, retired.is_some(), "{state}");
    }

    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    states::dormant_proton(&core).unwrap();
    let finish = uplink::finish_view(&core.context(UPLINK).unwrap(), &[]).unwrap();
    assert_eq!(finish.retired, Some(uplink::RetireChoice::Dormant));
    assert_eq!(
        finish.watch.mode,
        uplink::WatchMode::Takeout,
        "gmail-finished-dormant-proton"
    );
}

#[test]
fn the_two_new_states_keep_n2_and_n6_to_review_and_count_neither() {
    // GM-21.3
    for state in ["gmail-retire-start-two-new", "gmail-retire-dormant-chosen"] {
        let (_dir, core) = build(state);
        assert_eq!(
            pending(&core),
            BTreeSet::from([N2.to_owned(), N6.to_owned()]),
            "{state}"
        );
        let rows = uplink::scan_status(&core.context(UPLINK).unwrap(), None)
            .unwrap()
            .services;
        assert_eq!(rows.len(), 12, "nothing added until accepted in {state}");
        assert_eq!(core.journey_place().unwrap().unwrap().item, "retire");
    }
    let (_dir, core) = build("gmail-finished-delete-started");
    assert!(pending(&core).is_empty(), "nothing new to review");
}
