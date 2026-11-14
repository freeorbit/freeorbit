//! The stored edge fixtures of `notify/send.md` (GM-20): each is a
//! state and a DS-GM-39 script, so the file holds the steps and what to expect.

use serde_json::json;

/// Each stored row of `notify/send.md`: fixture, state, DS-GM-39 script, steps,
/// and expect. The typed rows have no file, and the one-input cases are the
/// `notify-message`, `send-clock`, `vcard`, and `smtp-reply` input classes.
const ROWS: [(&str, &str, &str, &[&str], &str); 2] = [
    (
        "tell-many",
        "gmail-notify-typical",
        "smtp-cap",
        &["Confirm and send"],
        "Each recipient logged once; no 452 left as a failure (R-GM-141, R-GM-142)",
    ),
    (
        "tell-quit-mid",
        "gmail-notify-picked",
        "ok",
        &["Confirm and send", "Hard quit after 2 accepted", "Restart"],
        "Those 2 are never sent again; the rest are offered (R-GM-142)",
    ),
];

/// Every stored file of `notify/`, by name, with DS-GM-36's manifests.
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
