//! The stored edge fixtures of `retire/watch-faults.md` and
//! `retire/choice.md` (GM-21, GM-23). A `straggle-` fixture whose data is
//! an INBOX is stored as that INBOX, one mbox in `DLPH-D37-` (R-146); one
//! that is a D39 script, a clock, or a state is stored as its steps, and so
//! is each `rm-` fixture, whose data is its state. `inbox-flood` is made
//! when a run asks for it, never stored.

use serde_json::json;

use super::{mail, Mail};
use crate::uplink::new_provider::MARA;
use crate::uplink::takeout::zip_bytes;
use crate::DEFAULT_SEED;

/// A fixture's own forwarded message: its number from 50, so it sits apart
/// from N1 to N9.
fn own(n: u32, from: &str, subject: &str) -> Mail {
    let mut mail = Mail::new(n, 1, from, subject, 10, 11);
    mail.headers.clear();
    mail
}

/// Each INBOX fixture's messages, in arrival order.
pub fn inbox(fixture: &str) -> Vec<Mail> {
    let n2 = || mail().into_iter().find(|m| m.n == 2).expect("D37 has N2");
    match fixture {
        "straggle-dup-forward" => {
            let mut from_sub = n2();
            from_sub.from = "Dropbox <no-reply@mail.dropbox.com>".into();
            from_sub.k = 2;
            vec![n2(), n2(), from_sub]
        }
        "straggle-encoded-kind" => vec![
            own(
                50,
                "=?ISO-2022-JP?B?GyRCJUYlOSVIGyhC?= <billing@encoded-kind.test>",
                "=?UTF-8?B?WW91ciByZWNlaXB0?=",
            ),
            {
                let mut q = own(
                    50,
                    "=?ISO-2022-JP?B?GyRCJUYlOSVIGyhC?= <billing@encoded-kind.test>",
                    "=?UTF-8?Q?Your_receipt_no=2E_2?=",
                );
                q.k = 2;
                q
            },
        ],
        "straggle-non-english-kind" => vec![
            own(51, "Quittung Laden <info@quittung-laden.test>", "Quittung"),
            own(52, "Boutique Recu <info@boutique-recu.test>", "Reçu"),
        ],
        "straggle-list-header" => vec![own(53, "Listonly News <news@listonly.test>", "Hello")
            .with("List-Id: \"Listonly\" <news.listonly.test>")
            .with("List-Unsubscribe: <https://listonly.invalid/unsub/DLPH-D37-53>")],
        "straggle-bad-dates" => {
            let mut none = own(54, "Baddates <billing@baddates.test>", "Your receipt");
            none.date = None;
            let mut garbled = own(54, "Baddates <billing@baddates.test>", "Your receipt");
            garbled.k = 2;
            garbled.date = Some("not a date".into());
            let mut late = own(54, "Baddates <billing@baddates.test>", "Your receipt");
            late.k = 3;
            late.date = Some("Wed, 01 Jan 2031 09:00:00 +1100".into());
            vec![none, garbled, late]
        }
        "straggle-google-own" => vec![
            own(
                55,
                "Google <no-reply@accounts.google.com>",
                "Security alert",
            ),
            own(
                56,
                "Google Calendar <calendar-notification@google.com>",
                "Invitation: Dentist",
            ),
        ],
        "straggle-forged-forward" => {
            let mut forged = own(
                57,
                "Forged Forward <billing@forged-forward.test>",
                "Your receipt",
            );
            forged.forwarded = false;
            forged.headers.push(
                "X-Forwarded-For: mara.lindqvist@gmail.test mara.lindqvist@newmail.example.net"
                    .into(),
            );
            vec![forged]
        }
        "straggle-after-accept" => {
            let mut again = n2();
            again.k = 3;
            again.subject = "Another receipt from Dropbox".into();
            vec![again]
        }
        _ => Vec::new(),
    }
}

/// The INBOX fixtures, each stored as one mbox.
pub const INBOXES: [&str; 9] = [
    "straggle-empty-inbox",
    "straggle-dup-forward",
    "straggle-encoded-kind",
    "straggle-non-english-kind",
    "straggle-list-header",
    "straggle-bad-dates",
    "straggle-google-own",
    "straggle-forged-forward",
    "straggle-after-accept",
];

/// Messages as one mbox, each as it reaches Mara's new mailbox.
pub fn as_mbox(messages: &[Mail]) -> Vec<u8> {
    let mut out = Vec::new();
    for m in messages {
        out.extend_from_slice(b"From DLPH-D37@newmail.example.net Tue Nov 10 09:00:00 2026\n");
        out.extend(
            String::from_utf8_lossy(&m.raw(MARA))
                .replace("\r\n", "\n")
                .into_bytes(),
        );
        out.push(b'\n');
    }
    out
}

fn steps(fixture: &str, state: &str, data: &str, steps: &[&str], expect: &str) -> Vec<u8> {
    let mut text = serde_json::to_string_pretty(&json!({
        "fixture": fixture, "state": state, "data": data, "steps": steps, "expect": expect,
    }))
    .unwrap_or_default();
    text.push('\n');
    text.into_bytes()
}

/// Every stored or dated row that is steps: fixture, state, data, steps, expect.
const STEPS: [(&str, &str, &str, &[&str], &str); 23] = [
    ("straggle-flood", "gmail-watch-ready", "D39 inbox-flood, made at run time", &["Open Monitor"], "Exactly the manifest's 40 proposed, each once (R-146, R-157)"),
    ("straggle-drop-mid", "gmail-watch-ready", "D39 inbox-drop on the first read, then ok", &["Open Monitor", "Check now"], "No proposal doubled; after Check now, the full set (R-147, R-157)"),
    ("straggle-auth-refused", "gmail-watch-ready", "D39 imap-auth-refused", &["Open Monitor"], "Says the Inbox could not be read; no proposal; watching stays on (R-25, R-157)"),
    ("straggle-name-match", "gmail-watch-ready", "D37's INBOX; S12 renamed '  SPOTIFY ' and a name 'Park' added", &["Rename S12", "Add Park", "Open Monitor"], "N4 skipped; N3 proposed, since a name must match whole (R-146)"),
    ("straggle-across-reads", "gmail-watch-ready", "N2's two mails 15 minutes apart, on a controlled clock", &["Open Monitor", "Advance 15 minutes"], "One proposal (R-147, R-156)"),
    ("straggle-clock", "gmail-watch-ready", "A controlled clock", &["Launch", "Advance to 14:59 after launch", "Advance to 15:00", "Close 2 hours", "Launch again"], "Reads at launch and 15:00; none at 14:59 or while closed (R-156)"),
    ("straggle-dst", "gmail-finished-kept-dormant", "A controlled clock across Sydney's 2027-04-04 03:00 to 02:00 change", &["Advance across the change"], "One read per 15 elapsed minutes; none skipped or doubled (R-156)"),
    ("straggle-check-race", "gmail-watch-proposals", "D39 inbox-later", &["Press Check now during a timed read", "Press Check now twice fast"], "No proposal doubled (R-147)"),
    ("straggle-takeout-same", "gmail-watch-unreadable", "Prepare's own archive brought in again", &["Bring in the Prepare archive"], "No proposal; the first archive byte-equal (R-148)"),
    ("rm-cancel", "gmail-retire-delete-warned", "D38", &["Cancel at Confirm"], "Not finished; no link logged (R-149)"),
    ("rm-double-confirm", "gmail-retire-delete-warned", "D38", &["Press Confirm twice fast"], "One link logged, one finish (R-149)"),
    ("rm-back-to-dormant", "gmail-retire-delete-warned", "D38", &["Choose dormant instead"], "Finished dormant; no delete link logged (R-149)"),
    ("rm-quit-mid", "gmail-retire-delete-warned", "D38", &["Confirm", "Hard quit before continuing", "Restart"], "Finished; says deletion was started, and that the app cannot see whether Google finished (R-150)"),
    ("rm-link-fails", "gmail-retire-delete-warned", "D38; the link stand-in reports nothing could open", &["Confirm", "Continue"], "Finished, saying deletion was started, with Open Google's delete page again; never deleted (R-91)"),
    ("rm-count-zero", "gmail-retire-nothing-left", "D38 none-left", &["Open Retire"], "Says none are to do; the link still works (R-151)"),
    ("rm-count-one", "gmail-retire-start", "D38 one-left: only S11 to do", &["Mark all but S11 done", "Open Retire"], "Says 1, singular (R-151)"),
    ("rm-count-many", "gmail-retire-start", "D38 typical: D23 typical with 120 to do", &["Open Retire"], "Says 120 (R-151)"),
    ("rm-skipped-backup", "gmail-retire-backup-skipped", "D38", &["Choose delete"], "The full warning still shows"),
    ("rm-forward-on", "gmail-retire-backed-up", "D38, forwarding marked on", &["Choose delete"], "Warns that forwarding stops with the mailbox"),
    ("rm-move-waiting", "gmail-overview-import-waiting", "Move waits on an import", &["Open Retire", "Choose delete"], "Warns that Move is not checked yet"),
    ("rm-reopen", "gmail-finished-kept-dormant", "D38", &["Open Retire"], "No way to reopen; the finished view only; Gmail untouched (R-149)"),
    ("rm-proton", "gmail-finished-dormant-proton", "D38 proton", &["Restart"], "Finished; watching shows the newer-Takeout line (R-130)"),
    ("straggle-takeout-bad", "gmail-watch-unreadable", "straggle-takeout-bad/truncated.zip, then straggle-takeout-bad/not-takeout.zip", &["Bring in truncated.zip", "Bring in not-takeout.zip"], "Fails with a reason; no proposal; the first archive byte-equal (R-94, R-148)"),
];

/// `straggle-takeout-bad`'s two archives: the newer Takeout cut at 60%,
/// and a zip with no `Takeout/` folder.
pub fn takeout_bad() -> Result<Vec<(String, Vec<u8>)>, String> {
    let full = zip_bytes(&super::newer_takeout(DEFAULT_SEED), DEFAULT_SEED)?;
    let truncated = full[..full.len() * 3 / 5].to_vec();
    let not = zip_bytes(
        &[(
            "Photos/DLPH-D37-not-takeout.txt".into(),
            b"DLPH-D37-not-takeout".to_vec(),
        )],
        DEFAULT_SEED,
    )?;
    Ok(vec![
        ("truncated.zip".into(), truncated),
        ("not-takeout.zip".into(), not),
    ])
}

/// Every stored file of `retire/`, by name, with D37's, D38's, and D39's manifests.
pub(crate) fn fixture_files() -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut out = Vec::new();
    for name in INBOXES {
        out.push((format!("{name}.mbox"), as_mbox(&inbox(name))));
    }
    for (fixture, state, data, how, expect) in STEPS {
        out.push((
            format!("{fixture}.json"),
            steps(fixture, state, data, how, expect),
        ));
    }
    for (name, bytes) in takeout_bad()? {
        out.push((format!("straggle-takeout-bad/{name}"), bytes));
    }
    out.push((
        "d37-manifest.json".into(),
        super::d37_manifest_json().into_bytes(),
    ));
    out.push((
        "d38-manifest.json".into(),
        super::d38_manifest_json().into_bytes(),
    ));
    out.push((
        "d39-manifest.json".into(),
        crate::uplink::new_provider::manifest_json().into_bytes(),
    ));
    Ok(out)
}
