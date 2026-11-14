//! The stored edge fixtures of `updates/service.md` and `updates/export.md`
//! (GM-16, GM-33). Typed fixtures, such as `outfile-stopped`, need no file;
//! the input classes are restated in the tests and never stored.

use std::path::Path;

use serde_json::json;

use super::CORNER;
use crate::uplink::checklist_mailbox::optout;
use crate::uplink::takeout::{write_file, zip_bytes};
use crate::DEFAULT_SEED;

fn pretty(value: &serde_json::Value) -> Vec<u8> {
    let mut text = serde_json::to_string_pretty(value).unwrap_or_default();
    text.push('\n');
    text.into_bytes()
}

/// `handover-downlink-off`: Downlink turned off between opening and confirming.
fn handover_downlink_off() -> Vec<u8> {
    pretty(&json!({
        "fixture": "handover-downlink-off",
        "state": "gmail-updates-downlink-on",
        "steps": [
            "Open Send to Downlink and tick every offered service but Corner Shop",
            "Turn Downlink off",
            "Confirm the send",
        ],
        "left_unticked": [CORNER],
        "expect_downlink_lists": [],
    }))
}

/// Write the stored DS-GM-23 fixtures into `dir`.
pub fn write_fixtures(dir: &Path) -> Result<(), String> {
    let built = optout::newest_pick(DEFAULT_SEED);
    write_file(
        &dir.join("optout-newest-pick.zip"),
        &zip_bytes(&built.files, DEFAULT_SEED)?,
    )?;
    write_file(
        &dir.join("handover-downlink-off.json"),
        &handover_downlink_off(),
    )?;
    Ok(())
}

/// The files `write_fixtures` writes, for the drift test.
#[cfg(test)]
pub const FILES: &[&str] = &["optout-newest-pick.zip", "handover-downlink-off.json"];
