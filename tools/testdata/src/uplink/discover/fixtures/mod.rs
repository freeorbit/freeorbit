//! The stored edge fixture of `discover/scan.md` (GM-13): `sweep-kill-resume`,
//! the steps on `gmail-discover-paused` over DS-GM-29 `large`, which is not
//! committed (`generate uplink d29-large`). The scan's input classes,
//! `mbox`, `message`, and `scan-message`, are restated in the plugin's
//! tests at their rule's owner and never stored.

use std::path::Path;

use serde_json::json;

use crate::uplink::takeout::write_file;

/// `sweep-kill-resume`: a hard quit at each of three points around the
/// organization with 20,000 messages.
fn kill_resume() -> Vec<u8> {
    let mut text = serde_json::to_string_pretty(&json!({
        "fixture": "sweep-kill-resume",
        "state": "gmail-discover-paused",
        "dataset": "DS-GM-29 large",
        "axes": {
            "quit point": [
                "Before the organization with 20,000 messages",
                "Inside it",
                "After it",
            ],
        },
        "steps": ["Resume the scan", "Quit the app hard at the quit point", "Start it again", "Resume"],
        "expect": "Rows found before the quit are kept; after restart and resume each count equals DS-GM-29 large's manifest, the big one in one row, none doubled (R-GM-38, R-GM-102)",
    }))
    .unwrap_or_default();
    text.push('\n');
    text.into_bytes()
}

/// Write the stored DS-GM-29 fixture into `dir`.
pub fn write_fixtures(dir: &Path) -> Result<(), String> {
    write_file(&dir.join("sweep-kill-resume.json"), &kill_resume())
}

/// The files `write_fixtures` writes, for the drift test.
#[cfg(test)]
pub const FILES: &[&str] = &["sweep-kill-resume.json"];
