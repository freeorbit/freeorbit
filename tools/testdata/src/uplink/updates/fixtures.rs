//! The stored edge fixtures of `updates/service.md` and `updates/export.md`
//! (GM-16, GM-27, GM-33). Typed fixtures need no file.

use std::path::Path;

use serde_json::json;

use super::{CORNER, SPOTIFY_ROW};
use crate::uplink::checklist_mailbox::{self as d23, optout, Profile, SPOTIFY};
use crate::uplink::takeout::{write_file, zip_bytes};
use crate::DEFAULT_SEED;

/// `tabtext-markup`: S3 with section text that holds HTML, a script,
/// Markdown, and U+202E. It replaces S3's v1 file.
pub const TABTEXT_MARKUP: &str = r##"# Fixture tabtext-markup. D23 catalog v1's S3 with markup in its text. Shown as plain text; nothing runs.

id = "revenue-office"
name = "Revenue Office"
category = "government"
domains = ["revenue-office.test", "revenue-portal.test"]
addresses = ["dlph-d23-unused-3@revenue-office.test"]

checked = "2026-02-17"
suggested = "change-email"

[[source]]
label = "Change your contact details"
address = "https://help.revenue-office.invalid/DLPH-D23-SOURCE-5/contact"

[[section]]
heading = "<h1>Before</h1> **you** start"
text = "<b>Bold</b> <script>alert('DLPH-D23-FIX-SCRIPT')</script> <img src=x onerror=alert(1)> DLPH-D23-FIX-MARKUP-1"

[[section]]
heading = "Steps"
steps = ["# Not a heading", "**Sign in** to [the portal](https://evil.invalid/DLPH-D23-FIX-MARKUP-2)", "Save \u202Etxt.exe\u202C the new address. DLPH-D23-FIX-MARKUP-3"]

[[section.link]]
label = "<a href='https://evil.invalid'>My details</a> DLPH-D23-FIX-MARKUP-4"
address = "https://help.revenue-office.invalid/details"
"##;

fn pretty(value: &serde_json::Value) -> Vec<u8> {
    let mut text = serde_json::to_string_pretty(value).unwrap_or_default();
    text.push('\n');
    text.into_bytes()
}

/// `outfile-typical`: every service of D23 `typical` the export must hold once.
fn outfile_typical() -> Vec<u8> {
    let rows: Vec<_> = d23::services(Profile::Typical)
        .iter()
        .map(|service| json!({ "name": service.name, "category": service.category }))
        .collect();
    pretty(&json!({
        "fixture": "outfile-typical",
        "state": "gmail-updates-typical",
        "expect": "Markdown and CSV each hold every service once",
        "services": rows.len(),
        "rows": rows,
    }))
}

/// `handover-no-domains`: tick only S12, which has no domains.
fn handover_no_domains() -> Vec<u8> {
    pretty(&json!({
        "fixture": "handover-no-domains",
        "state": "gmail-updates-downlink-on",
        "tick": [SPOTIFY_ROW],
        "expect_offered": [{ "key": SPOTIFY_ROW, "name": SPOTIFY, "domains": [] }],
        "expect_downlink_lists": [{ "name": SPOTIFY, "domains": [] }],
    }))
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

/// Write the stored D23 fixtures into `dir`.
pub fn write_fixtures(dir: &Path) -> Result<(), String> {
    for (name, built) in optout::variants(DEFAULT_SEED)? {
        write_file(&dir.join(name), &zip_bytes(&built.files, DEFAULT_SEED)?)?;
    }
    write_file(
        &dir.join("tabtext-markup/revenue-office.toml"),
        TABTEXT_MARKUP.as_bytes(),
    )?;
    write_file(&dir.join("outfile-typical.json"), &outfile_typical())?;
    write_file(
        &dir.join("handover-no-domains.json"),
        &handover_no_domains(),
    )?;
    write_file(
        &dir.join("handover-downlink-off.json"),
        &handover_downlink_off(),
    )?;
    Ok(())
}

/// The files `write_fixtures` writes, for the drift test.
#[cfg(test)]
pub const FILES: &[&str] = &[
    "optout-schemes.zip",
    "optout-http-only.zip",
    "optout-mailto-newest.zip",
    "optout-folded-encoded.zip",
    "optout-huge-header.zip",
    "optout-other-host.zip",
    "optout-dst-dates.zip",
    "optout-canary-trail.zip",
    "seen-idn-pair.zip",
    "seen-many-senders.zip",
    "tabtext-markup/revenue-office.toml",
    "outfile-typical.json",
    "handover-no-domains.json",
    "handover-downlink-off.json",
];
