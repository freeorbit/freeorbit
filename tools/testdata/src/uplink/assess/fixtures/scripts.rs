//! The stored stand-in script and steps of `assess/`: `imapgate-resume`
//! for DS-GM-28's stand-in, DS-GM-28's folders, and the steps of the fixtures whose
//! data is DS-GM-27 itself.

use serde_json::json;

use super::pretty;
use crate::uplink::assess::imap::{folder_counts, FOLDERS, PASSWORD, USER};
use crate::uplink::assess::Profile;
use crate::DEFAULT_SEED;

/// The stored steps of `arc-stop` and `arc-pick-again`, whose data is DS-GM-27
/// itself. Each axis value is one run.
pub(super) fn procedures() -> Vec<(&'static str, Vec<u8>)> {
    vec![
        (
            "arc-stop.json",
            pretty(&json!({
                "fixture": "arc-stop",
                "state": "gmail-prepare-started",
                "axes": {
                    "how the read ends early": [
                        "Cancel at 90% of the last part",
                        "The last part damaged after the others are read",
                        "App closed at 50%, then started again",
                    ],
                    "profile": [
                        "DS-GM-27 small",
                        "DS-GM-27 large in 3 parts: generate uplink d27-large --format zip",
                    ],
                },
                "steps": ["Pick part 001", "Read", "End the read early, as the axis says"],
                "expect": "No checklist, scan rows, or copied mail; every part hashes the same, with the same modified time; after the restart it opens paused, with Resume and no archive name (R-GM-94)",
            })),
        ),
        (
            "arc-pick-again.json",
            pretty(&json!({
                "fixture": "arc-pick-again",
                "state": "gmail-assess-summary, or gmail-assess-parts-missing for the third value",
                "axes": {
                    "the second pick": [
                        "The same archive again",
                        "The same archive after Forget",
                        "After 003 is placed beside, from gmail-assess-parts-missing",
                    ],
                },
                "steps": ["Pick part 001 again, as the axis says", "Read"],
                "expect": "One summary; no count doubled; with 003 added, the summary equals the manifest (R-GM-96)",
            })),
        ),
    ]
}

/// The stand-in script of `imapgate-resume` (R-GM-181): each break, paired
/// with one folder's UIDVALIDITY kept or changed. GreenMail plays only the
/// disconnect today; the rest wait for a scripted IMAP stand-in.
pub(super) fn imapgate() -> Vec<(&'static str, Vec<u8>)> {
    let breaks = [
        (
            "BYE",
            json!({ "send": "* BYE [UNAVAILABLE] DLPH-D28-FIX-DROP", "then": "close the connection" }),
        ),
        (
            "NO [UNAVAILABLE]",
            json!({ "send": "a1 NO [UNAVAILABLE] [ALERT] Try later DLPH-D28-FIX-UNAVAILABLE" }),
        ),
        ("pause and resume", json!({ "press": "Pause, then Resume" })),
        (
            "disconnect, then reconnect with the password",
            json!({ "close": "the connection", "then": "sign in again with the password" }),
        ),
    ];
    // Pairwise over two axes is every pair of their values: 4 breaks by 2.
    let runs: Vec<_> = breaks
        .iter()
        .flat_map(|(name, play)| {
            [
                "same",
                "INBOX's goes from 1 to 2 between sessions; UIDs renumber from 1",
            ]
            .map(|uidvalidity| json!({ "break": name, "stand_in": play, "uidvalidity": uidvalidity }))
        })
        .collect();
    vec![(
        "imapgate-resume.json",
        pretty(&json!({
            "fixture": "imapgate-resume",
            "state": "gmail-imap-connected",
            "dataset": "DS-GM-28 large",
            "user": USER,
            "password": PASSWORD,
            "at": "40% of the scan's header fetches",
            "runs": runs,
            "expect": "Rows so far kept; after reconnecting, counts equal the manifest; a changed folder is read again, and no count is doubled (R-GM-97)",
            "greenmail_today": "close to the disconnect: crate::greenmail::DropProxy drops after a byte count, without the BYE; the rest are not played",
        })),
    )]
}

/// The DS-GM-28 folders and counts the stand-in serves, for a run to compare.
pub(super) fn d28_folders() -> Vec<u8> {
    let counts = |profile| {
        folder_counts(profile, DEFAULT_SEED)
            .into_iter()
            .map(|(folder, n)| json!({ "folder": folder, "messages": n }))
            .collect::<Vec<_>>()
    };
    pretty(&json!({
        "dataset": "DS-GM-28",
        "user": USER,
        "folders": FOLDERS,
        "tiny": counts(Profile::Tiny),
        "small": counts(Profile::Small),
    }))
}
