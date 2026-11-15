//! The stored edge fixtures of `retire/choice.md` (GM-23), each stored as its
//! steps over a state.

use serde_json::json;

fn steps(fixture: &str, state: &str, data: &str, steps: &[&str], expect: &str) -> Vec<u8> {
    let mut text = serde_json::to_string_pretty(&json!({
        "fixture": fixture, "state": state, "data": data, "steps": steps, "expect": expect,
    }))
    .unwrap_or_default();
    text.push('\n');
    text.into_bytes()
}

/// Every stored or dated row: fixture, state, data, steps or axes, expect.
const STEPS: [(&str, &str, &str, &[&str], &str); 2] = [
    ("rm-step-back", "gmail-retire-delete-warned", "DS-GM-37", &["At the warning: Cancel at Confirm; choose dormant instead"], "Cancel: not finished, still on Retire. Dormant: finished dormant. Neither logs the delete link"),
    ("rm-after-confirm", "gmail-retire-delete-warned", "DS-GM-37; for the last value the link stand-in reports nothing could open", &["After Confirm: pressed twice fast; hard quit before Google's page opens, then restart; the link stand-in opens nothing"], "One delete record and one finish, at most one link logged; never deleted; after a restart: finished, deletion was started, and the app cannot see whether Google finished; after a failed open, Open Google's delete page shows again (R-GM-91)"),
];

/// Every stored file of `retire/`, by name, with DS-GM-37's, and DS-GM-39's manifests.
pub(crate) fn fixture_files() -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    for (fixture, state, data, how, expect) in STEPS {
        out.push((
            format!("{fixture}.json"),
            steps(fixture, state, data, how, expect),
        ));
    }
    out.push((
        "d37-manifest.json".into(),
        super::d37_manifest_json().into_bytes(),
    ));
    out.push((
        "d39-manifest.json".into(),
        crate::uplink::new_provider::manifest_json().into_bytes(),
    ));
    out
}
