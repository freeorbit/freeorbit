//! The stored edge fixtures of `notify/send-faults.md` (GM-20): each is a
//! state and a D39 script, so the file holds the steps and what to expect.

use serde_json::json;

/// Each stored or dated row: fixture, state, D39 script, steps, and expect.
const ROWS: [(&str, &str, &str, &[&str], &str); 5] = [
    (
        "tell-huge-list",
        "gmail-notify-typical",
        "smtp-cap",
        &["Confirm and send"],
        "Each recipient logged once; no 452 left as a failure (R-141, R-142)",
    ),
    (
        "tell-drop-mid",
        "gmail-notify-picked",
        "smtp-drop",
        &["Confirm and send"],
        "2 stay sent; 3 offered for Retry (R-142)",
    ),
    (
        "tell-quit-mid",
        "gmail-notify-picked",
        "ok",
        &["Confirm and send", "Hard quit after 2 accepted", "Restart"],
        "Those 2 never sent again; the rest offered (R-142)",
    ),
    (
        "tell-auth-refused",
        "gmail-notify-picked",
        "smtp-auth-refused",
        &["Confirm and send"],
        "Nothing sent or recorded as told; says why, with no password in it (R-25)",
    ),
    (
        "tell-date-edge",
        "gmail-notify-picked",
        "ok",
        &[
            "Open the app at 2026-11-13T13:30:00Z, 00:30 on 14 November in Sydney",
            "Confirm and send",
        ],
        "The Date header is valid RFC 5322 with offset +1100 (R-49)",
    ),
];

/// Every stored file of `notify/`, by name, with D36's manifests.
pub(crate) fn fixture_files() -> Vec<(String, Vec<u8>)> {
    let mut out: Vec<(String, Vec<u8>)> = ROWS
        .iter()
        .map(|(fixture, state, script, steps, expect)| {
            let mut text = serde_json::to_string_pretty(&json!({
                "fixture": fixture,
                "state": state,
                "d39": script,
                "steps": steps,
                "expect": expect,
            }))
            .unwrap_or_default();
            text.push('\n');
            (format!("{fixture}.json"), text.into_bytes())
        })
        .collect();
    out.push((
        "d36-tiny-manifest.json".into(),
        super::manifest_json(super::Profile::Tiny, crate::DEFAULT_SEED).into_bytes(),
    ));
    out
}
