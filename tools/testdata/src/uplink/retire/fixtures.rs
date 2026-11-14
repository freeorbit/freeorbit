//! The stored edge fixtures of `retire/reads.md` and `retire/choice.md`
//! (GM-21, GM-23), each stored as its steps: its data is a DS-GM-39 script, a
//! clock, or a state. The watch's input classes, `inbox-read` and
//! `straggler-mail`, are restated in the tests and never stored;
//! `inbox-flood` is made when a run asks for it.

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
const STEPS: [(&str, &str, &str, &[&str], &str); 6] = [
    ("straggle-drop-mid", "gmail-watch-ready", "DS-GM-39 inbox-drop on the first read, then ok", &["Open Monitor", "Check now"], "No proposal doubled; after Check now, the full set (R-GM-147, R-GM-157)"),
    ("straggle-repeat", "gmail-watch-proposals, or gmail-watch-decided after N2 is accepted", "N2's second mail on a controlled clock; pairwise, the 8 pairs of the two axes", &["When N2's second mail lands: at the next timed read; after N2 is accepted", "The read: timed; Check now; Check now during a timed read; Check now twice fast"], "At most one N2 proposal; none once N2 is accepted (R-GM-147, R-GM-156)"),
    ("straggle-clock", "gmail-watch-ready, or gmail-finished-kept-dormant", "A controlled clock; every combination of the three axes", &["Clock: 14:59 then 15:00 after launch; closed 2 hours, then launched", "Day: plain; across Sydney's 2027-04-04 03:00 to 02:00 change", "From: gmail-watch-ready; gmail-finished-kept-dormant"], "A read at launch and one per 15 elapsed minutes; none at 14:59 or while closed; none skipped or doubled at the change (R-GM-156)"),
    ("rm-step-back", "gmail-retire-delete-warned", "DS-GM-38", &["At the warning: Cancel at Confirm; choose dormant instead"], "Cancel: not finished, still on Retire. Dormant: finished dormant. Neither logs the delete link (R-GM-149)"),
    ("rm-after-confirm", "gmail-retire-delete-warned", "DS-GM-38; for the last value the link stand-in reports nothing could open", &["After Confirm: pressed twice fast; hard quit before Google's page opens, then restart; the link stand-in opens nothing"], "One delete record and one finish, at most one link logged; never deleted; after a restart: finished, deletion was started, and the app cannot see whether Google finished; after a failed open, Open Google's delete page shows again (R-GM-149, R-GM-150, R-GM-91)"),
    ("rm-warn-marks", "gmail-retire-backed-up, with the row's marks stored as R-GM-132 allows", "DS-GM-38; pairwise over the three axes", &["Backup: done; skipped", "Forwarding mark: on; off", "Move: checked; waiting on an import", "Choose delete"], "The full warning every time; a forwarding line only when on; a Move line only when Move is not checked; an acknowledged count difference counts as checked"),
];

/// Every stored file of `retire/`, by name, with DS-GM-37's, DS-GM-38's, and DS-GM-39's manifests.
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
        "d38-manifest.json".into(),
        super::d38_manifest_json().into_bytes(),
    ));
    out.push((
        "d39-manifest.json".into(),
        crate::uplink::new_provider::manifest_json().into_bytes(),
    ));
    out
}
