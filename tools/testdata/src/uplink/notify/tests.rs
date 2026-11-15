use freeorbit_core::Core;
use freeorbit_uplink as gmail;
use gmail::TellOutcome;

use super::states::{self, emails_of};
use super::*;
use crate::scenarios::build;
use crate::uplink::new_provider::{Script, MARA};
use crate::DEFAULT_SEED;

const UPLINK: &str = freeorbit_uplink::ID;

fn tell(core: &Core) -> gmail::Tell {
    gmail::tell_state(&core.context(UPLINK).unwrap(), &[]).unwrap()
}

fn outcome(tell: &gmail::Tell, name: &str) -> Option<TellOutcome> {
    tell.people
        .iter()
        .find(|p| p.name == name)
        .and_then(|p| p.outcome)
}

#[test]
fn the_cards_carry_their_canaries_and_mix_versions() {
    let text = cards();
    assert_eq!(text.matches("BEGIN:VCARD").count(), 12);
    assert_eq!(text.matches("VERSION:4.0").count(), 3);
    for n in 1..=12 {
        assert_eq!(
            text.matches(&format!("{} ", canary(n))).count(),
            1,
            "R-GM-144: C{n}"
        );
    }
    assert!(
        text.contains("TYPE=INTERNET,pref:zoe.nunez@example.org")
            && text.contains("PREF=1:anna@example.net"),
        "R-GM-138"
    );
    let small = files(Profile::Small, DEFAULT_SEED);
    let contacts = small
        .iter()
        .find(|(n, _)| n == assess::people::CONTACTS)
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&contacts.1)
            .matches("BEGIN:VCARD")
            .count(),
        72
    );
    assert_eq!(
        manifest_json(Profile::Tiny, DEFAULT_SEED),
        manifest_json(Profile::Tiny, DEFAULT_SEED),
        "R-GM-38"
    );
    assert!(!manifest_json(Profile::Tiny, DEFAULT_SEED).contains("CANARY"));
}

#[test]
fn ready_lists_d36s_contacts_with_nothing_selected() {
    // GM-19.1, GM-19.5, GM-19.7, R-GM-144, GM-20.3, R-GM-50
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    states::ready(&core, Script::Ok).unwrap();
    let tell = tell(&core);
    let mut gaps = Vec::new();
    assert!(gmail::tell_to_send(&tell).is_empty(), "nothing selected");
    for card in &CARDS {
        let listed = tell
            .people
            .iter()
            .filter(|p| p.name == card.name || (card.number == 12 && p.name.contains("Brandt")))
            .count();
        match card.number {
            8 if listed > 0 => gaps.push("C8, a case-only twin of C1, is listed twice".to_owned()),
            11 if listed > 0 => gaps.push("Mara's own card C11 is listed".to_owned()),
            8 | 11 => {}
            _ if listed != 1 => gaps.push(format!("C{} is listed {listed} times", card.number)),
            _ => {}
        }
    }
    let moonbeam = tell.people.iter().find(|p| p.name == "Moonbeam");
    assert!(
        moonbeam.is_some_and(|p| p.email.is_none()),
        "C6: listed, not selectable"
    );
    for (n, want) in [
        (2, "zoe.nunez@example.org"),
        (3, "anna@example.net"),
        (4, "hanako@example.com"),
    ] {
        let got = emails_of(&core, &[n]).unwrap().remove(0);
        if got != want {
            gaps.push(format!("C{n} is told at {got}, not {want}"));
        }
    }
    let text = format!("{tell:?}");
    assert!(!text.contains("CANARY-CONTACT"), "R-GM-144");
    gaps.sort();
    assert!(gaps.is_empty(), "{gaps:?}");
    // The list says why it is shorter than the archive (GM-19.5).
    let note = tell.count_note.as_deref().unwrap_or_default();
    assert!(
        note.contains("1 twin card is listed once") && note.contains("your own card is left out"),
        "{note}"
    );
    assert!(
        tell.body.contains("mara.lindqvist@gmail.test") && tell.body.contains(MARA),
        "the template"
    );
}

#[test]
fn the_picked_states_send_each_person_once_from_the_new_address() {
    // GM-30.3, R-GM-144, GM-20.2, GM-20.4, GM-20.7, R-GM-62, R-GM-216
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    let d39 = states::picked(&core, Script::SmtpMixed).unwrap().unwrap();
    assert_eq!(gmail::tell_to_send(&tell(&core)).len(), 5, "5 recipients");
    assert!(
        d39.log().iter().all(|l| l.protocol != "SMTP"),
        "R-GM-140: no connection before Confirm"
    );
    gmail::run_tell_job(&core.context(UPLINK).unwrap(), &mut || false).unwrap();
    let after = tell(&core);
    for (n, want) in [
        (1, TellOutcome::Sent),
        (3, TellOutcome::Sent),
        (7, TellOutcome::Sent),
        (2, TellOutcome::Failed),
        (4, TellOutcome::Failed),
    ] {
        assert_eq!(outcome(&after, CARDS[n - 1].name), Some(want), "C{n}");
    }
    // The server's reply text never reaches the screen: the app says it in
    // its own words (R-GM-216).
    let c2 = after
        .people
        .iter()
        .find(|p| p.name == CARDS[1].name)
        .unwrap();
    assert_eq!(c2.message, "The server said the address does not exist.");
    let shown = format!("{after:?}");
    assert!(
        !shown.contains("<b>") && !shown.contains("javascript:"),
        "R-GM-216"
    );
    let data: Vec<String> = d39
        .log()
        .into_iter()
        .filter(|l| l.command == "DATA")
        .map(|l| l.detail)
        .collect();
    assert_eq!(data.len(), 3);
    for message in &data {
        assert!(message.contains(&format!("from {MARA}")), "R-GM-143");
        assert!(!message.contains("CANARY-CONTACT"), "R-GM-144");
        let others = data.iter().filter(|d| *d != message).count();
        assert_eq!(others, 2, "one message each (R-GM-139)");
    }
    let before = d39.log().len();
    gmail::run_tell_job(&core.context(UPLINK).unwrap(), &mut || false).unwrap();
    let retried: Vec<String> = d39.log()[before..]
        .iter()
        .filter(|l| l.command == "RCPT")
        .map(|l| l.detail.clone())
        .collect();
    assert_eq!(
        retried.len(),
        2,
        "R-GM-142: Retry sends to C2 and C4 only: {retried:?}"
    );
    let after = tell(&core);
    assert_eq!(
        outcome(&after, CARDS[3].name),
        Some(TellOutcome::Sent),
        "C4 sent on retry"
    );
    assert_eq!(
        outcome(&after, CARDS[1].name),
        Some(TellOutcome::Failed),
        "C2 fails again"
    );

    for (state, sent) in [
        ("gmail-notify-all-sent", 5),
        ("gmail-notify-some-failed", 3),
    ] {
        let (dir, core) = build(state);
        drop(core);
        let core = crate::open(dir.path()).unwrap();
        let held = tell(&core)
            .people
            .iter()
            .filter(|p| p.outcome == Some(TellOutcome::Sent))
            .count();
        assert_eq!(held, sent, "R-GM-142: {state} after a restart");
    }
}

/// The `smtp-reply` input classes of formats.md that end a send early
/// (GM-20, R-GM-25, R-GM-142, R-GM-215): each row is the DS-GM-39 script that plays the
/// class against `gmail-notify-picked`'s 5, how many stay sent, and how many
/// are offered for Retry. The send needs the SMTP stand-in, so the rows run
/// here, not in the plugin. Refused for good and Refused for now are
/// `smtp-mixed`'s C2 and C4, in `twelve_two_failed_sends_ten_and_retries_only_c2_and_c4`.
#[test]
fn each_smtp_reply_class_that_ends_a_send_keeps_what_was_sent() {
    let rows = [
        ("Session lost mid-send", Script::SmtpDrop, 2, 3),
        ("Sign-in refused", Script::SmtpAuthRefused, 0, 5),
    ];
    for (class, script, sent, offered) in rows {
        let dir = tempfile::tempdir().unwrap();
        let core = crate::open(dir.path()).unwrap();
        let _d39 = states::sent(&core, script).unwrap();
        let after = tell(&core);
        let count = |want: &[TellOutcome]| {
            after
                .people
                .iter()
                .filter(|p| p.outcome.is_some_and(|o| want.contains(&o)))
                .count()
        };
        assert_eq!(
            count(&[TellOutcome::Sent, TellOutcome::Told]),
            sent,
            "{class}: sent"
        );
        assert_eq!(
            gmail::tell_to_send(&after).len(),
            offered,
            "{class}: offered for Retry"
        );
        assert!(
            !format!("{after:?}").contains(crate::uplink::new_provider::PASSWORD),
            "{class}: R-GM-25"
        );
    }
}

#[test]
fn the_other_notify_states_hold_what_they_say() {
    // GM-19.1
    let (_dir, core) = build("gmail-notify-told-none");
    let held = tell(&core);
    assert!(
        held.nobody && held.people.iter().all(|p| p.outcome.is_none()),
        "R-GM-140"
    );

    let (_dir, core) = build("gmail-notify-by-hand");
    let held = tell(&core);
    assert!(!held.can_send, "Proton: copy by hand");
    for n in [1, 2] {
        assert_eq!(
            outcome(&held, CARDS[n - 1].name),
            Some(TellOutcome::Told),
            "C{n}"
        );
    }
    assert_eq!(gmail::tell_to_send(&held).len(), 3);

    let (_dir, core) = build("gmail-notify-copy-skipped");
    let state = gmail::move_state(&core.context(UPLINK).unwrap(), &[]).unwrap();
    assert!(state.check[1].skipped);
    assert!(!tell(&core).people.is_empty(), "read from the archive");

    let (_dir, core) = build("gmail-notify-typical");
    let held = tell(&core);
    let with_email = held.people.iter().filter(|p| p.email.is_some()).count();
    assert_eq!(
        gmail::tell_to_send(&held).len(),
        with_email,
        "every contact with an email"
    );
}

#[test]
fn twelve_two_failed_sends_ten_and_retries_only_c2_and_c4() {
    // GM-20.4
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    let d39 = states::twelve_picked(&core, Script::SmtpMixed)
        .unwrap()
        .unwrap();
    let picked = tell(&core);
    assert_eq!(picked.people.iter().filter(|p| p.picked).count(), 12);
    assert_eq!(gmail::tell_to_send(&picked).len(), 12);
    assert!(
        d39.log().iter().all(|l| l.protocol != "SMTP"),
        "nothing sent before Confirm"
    );
    gmail::run_tell_job(&core.context(UPLINK).unwrap(), &mut || false).unwrap();
    let after = tell(&core);
    let count = |want| {
        after
            .people
            .iter()
            .filter(|p| p.outcome == Some(want))
            .count()
    };
    assert_eq!(
        (count(TellOutcome::Sent), count(TellOutcome::Failed)),
        (10, 2)
    );
    for n in [2, 4] {
        let told_at = CARDS[n - 1].told_at;
        let person = after.people.iter().find(|p| p.email.as_deref() == told_at);
        assert_eq!(
            person.and_then(|p| p.outcome),
            Some(TellOutcome::Failed),
            "C{n}"
        );
    }
    let connected = gmail::move_state(&core.context(UPLINK).unwrap(), &[])
        .unwrap()
        .copy
        .is_some_and(|c| c.connected);
    assert!(connected, "R-GM-132: DS-GM-39's sign-in still stored");
    let before = d39.log().len();
    gmail::run_tell_job(&core.context(UPLINK).unwrap(), &mut || false).unwrap();
    let retried = d39.log()[before..]
        .iter()
        .filter(|l| l.command == "RCPT")
        .count();
    assert_eq!(
        retried, 2,
        "R-GM-141, R-GM-142: the 10 are never sent again"
    );

    let (_dir, core) = build("gmail-notify-twelve-two-failed");
    let held = tell(&core);
    assert_eq!(
        held.people
            .iter()
            .filter(|p| p.outcome == Some(TellOutcome::Sent))
            .count(),
        10
    );
}

#[test]
fn twelve_ai_is_twelve_picked_with_ai_on_and_no_draft() {
    let (_dir, core) = build("gmail-notify-twelve-ai");
    assert!(core.app_state().unwrap().assistant_on);
    let tell = tell(&core);
    assert_eq!(tell.people.iter().filter(|p| p.picked).count(), 12);
    assert_eq!(tell.subject, SUBJECT, "as picked, no draft");
    assert_eq!(tell.body, BODY);
}
