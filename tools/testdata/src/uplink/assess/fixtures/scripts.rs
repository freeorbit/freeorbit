//! The stored stand-in scripts and steps of `assess/`: the `imapgate-`
//! scripts for D28's stand-in, D28's folders, and the steps of the fixtures
//! whose data is D27 itself.

use serde_json::json;

use super::pretty;
use crate::uplink::assess::imap::{folder_counts, FOLDERS, PASSWORD, USER};
use crate::uplink::assess::Profile;
use crate::DEFAULT_SEED;

/// The stored steps of `arc-cancel-late` and `arc-pick-again`, whose data is
/// D27 itself.
pub(super) fn procedures() -> Vec<(&'static str, Vec<u8>)> {
    vec![
        (
            "arc-cancel-late.json",
            pretty(&json!({
                "fixture": "arc-cancel-late",
                "state": "gmail-prepare-started",
                "archive": "D27 large, 3 parts: generate uplink d27-large --format zip",
                "steps": ["Pick part 001", "Read", "Cancel when the read is 90% through part 003"],
                "expect": "No checklist, scan rows, or copied mail; every part hashes the same, with the same modified time (R-94)",
            })),
        ),
        (
            "arc-pick-again.json",
            pretty(&json!({
                "fixture": "arc-pick-again",
                "state": "gmail-assess-picked",
                "archive": "D27 small, as gmail-assess-picked holds it",
                "steps": ["Read", "Pick the same part 001 again and read", "Stop with forget", "Pick it again and read"],
                "expect": "One summary each time, equal to D27 small's manifest; no count doubled (R-96)",
            })),
        ),
        (
            "arc-read-only.json",
            pretty(&json!({
                "fixture": "arc-read-only",
                "state": "gmail-prepare-started",
                "archive": "D27 small, copied into a folder made read-only (mode 0555) at run time",
                "steps": ["Pick part 001", "Read"],
                "expect": "Reads; nothing asks to write beside it; the part hashes the same (R-94)",
            })),
        ),
    ]
}

/// The stand-in scripts of `assess/imap.md`. GreenMail plays the plain
/// port and folder names today; the rest wait for a scripted IMAP stand-in.
pub(super) fn imapgate() -> Vec<(&'static str, Vec<u8>)> {
    let base = |id: &str,
                state: &str,
                profile: &str,
                behaviour: serde_json::Value,
                expect: &str,
                greenmail: &str| {
        pretty(&json!({
            "fixture": id,
            "state": state,
            "dataset": format!("D28 {profile}"),
            "user": USER,
            "password": PASSWORD,
            "stand_in": behaviour,
            "expect": expect,
            "greenmail_today": greenmail,
        }))
    };
    vec![
        (
            "imapgate-bad-cert.json",
            base(
                "imapgate-bad-cert",
                "gmail-imap-offered",
                "small",
                json!({ "tls": "implicit TLS on 993 with a self-signed certificate for imap.gmail.com that no store trusts" }),
                "No connection; the stand-in log shows no LOGIN or AUTHENTICATE (R-98)",
                "not played: GreenMail here serves plain IMAP only",
            ),
        ),
        (
            "imapgate-plaintext.json",
            base(
                "imapgate-plaintext",
                "gmail-imap-offered",
                "small",
                json!({ "tls": "none: plain IMAP on 143 with no STARTTLS, named imap.gmail.com" }),
                "No connection; the stand-in log shows no LOGIN or AUTHENTICATE (R-98)",
                "played by GreenMail's plain port, but only when the app takes it as imap.gmail.com and not as a loopback server",
            ),
        ),
        (
            "imapgate-drop.json",
            base(
                "imapgate-drop",
                "gmail-imap-connected",
                "large",
                json!({ "at": "40% of the scan's header fetches", "send": "* BYE [UNAVAILABLE] DLPH-D28-FIX-DROP", "then": "close the connection" }),
                "Rows so far kept; after reconnecting, counts equal the D28 large manifest (R-97)",
                "close to it: crate::greenmail::DropProxy drops after a byte count, without the BYE",
            ),
        ),
        (
            "imapgate-uidvalidity.json",
            base(
                "imapgate-uidvalidity",
                "gmail-imap-connected",
                "small",
                json!({ "after": "the scan is paused", "change": "INBOX's UIDVALIDITY goes from 1 to 2; UIDs renumber from 1" }),
                "INBOX is read again; no count doubled (R-97)",
                "not played",
            ),
        ),
        (
            "imapgate-utf7.json",
            base(
                "imapgate-utf7",
                "gmail-imap-offered",
                "small",
                json!({
                    "folders": [
                        "INBOX",
                        "[Google Mail]/All Mail",
                        "[Google Mail]/Spam",
                        "[Google Mail]/Bin",
                        "Re&AOc-us",
                        "Re&AOc-us/2026",
                        "&ZeVnLIqe-",
                        "Gr&APw-&AN8-e/Familie"
                    ],
                    "special_use": { "[Google Mail]/All Mail": "\\All", "[Google Mail]/Spam": "\\Junk", "[Google Mail]/Bin": "\\Trash" },
                    "decoded": ["Reçus", "Reçus/2026", "日本語", "Grüße/Familie"]
                }),
                "Names decoded; special folders found by flags, not names (R-52)",
                "the names can be made in GreenMail; its LIST gives no special-use flags",
            ),
        ),
        (
            "imapgate-unavailable.json",
            base(
                "imapgate-unavailable",
                "gmail-imap-connected",
                "small",
                json!({ "on": "the scan's first FETCH", "send": "a1 NO [UNAVAILABLE] [ALERT] <b>Try later</b><script>DLPH-D28-FIX-ALERT</script>" }),
                "A plain-text message; nothing lost of what was scanned (R-53)",
                "not played",
            ),
        ),
    ]
}

/// The D28 folders and counts the stand-in serves, for a run to compare.
pub(super) fn d28_folders() -> Vec<u8> {
    let counts = |profile| {
        folder_counts(profile, DEFAULT_SEED)
            .into_iter()
            .map(|(folder, n)| json!({ "folder": folder, "messages": n }))
            .collect::<Vec<_>>()
    };
    pretty(&json!({
        "dataset": "D28",
        "user": USER,
        "folders": FOLDERS,
        "tiny": counts(Profile::Tiny),
        "small": counts(Profile::Small),
    }))
}
