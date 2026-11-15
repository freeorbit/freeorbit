//! The stored steps of `assess/`: DS-GM-28's folders, and the steps of the fixtures whose
//! data is DS-GM-27 itself.

use serde_json::json;

use super::pretty;
use crate::uplink::assess::imap::{folder_counts, FOLDERS, USER};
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
