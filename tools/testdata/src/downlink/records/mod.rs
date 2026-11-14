//! DS-DR-30, export, and DS-DR-31, remove, from `records/` (DR-16, DR-17), with the
//! `d30-` and `d31-` fixtures. An export fixture is read back with an
//! RFC 4180 parser and compared field by field with its manifest (R-DR-80).

pub(crate) mod states;

use serde_json::{json, Value};

use super::manifest::{fx, Dataset, Fx};
use super::shared::sh_names;

pub(crate) use states::all;

fn d30() -> Value {
    json!({
        "every_kept_field": "downlink-gb-closed-set: references, the check dates, the extension and refusal notes (R-DR-55)",
        "long_letters": { "state": "downlink-rec-long-letters", "chars": 36_000, "cell_limit": 32_767 },
        "hand_kept": "downlink-ch-hand-kept: an empty due date and its letter as sent",
        "names": sh_names(),
        "markers": "DLCANARY-D30-1 and up, in notes and letter edits",
    })
}

fn d31() -> Value {
    json!({
        "company": "Quillon Bank",
        "canaries": states::D31_CANARIES.iter().map(|(n, field)| json!({ "canary": format!("DLCANARY-D31-{n}"), "field": field })).collect::<Vec<_>>(),
        "stays_after_one_request": ["DLCANARY-D31-1", "DLCANARY-D31-2", "DLCANARY-D31-3"],
        "skip_list_after_company": ["quillon.test"],
    })
}

pub const DATASETS: [Dataset; 2] = [
    Dataset {
        id: "DS-DR-30",
        title: "Export",
        covers: &["DR-16"],
        starts_from: &[
            "downlink-gb-closed-set",
            "downlink-rec-long-letters",
            "downlink-ch-hand-kept",
            "downlink-large-mix",
        ],
        data: d30,
    },
    Dataset {
        id: "DS-DR-31",
        title: "Remove",
        covers: &["DR-17"],
        starts_from: &[
            "downlink-rec-remove-canaries",
            "downlink-gb-closed-set",
            "downlink-gb-in-flight",
        ],
        data: d31,
    },
];

/// The `d30-` and `d31-` fixtures.
pub fn fixtures() -> Vec<Fx> {
    let canaries = "downlink-rec-remove-canaries";
    vec![
        fx("d30-cut-off", "DS-DR-30", "stored", "downlink-large-mix", "export", "The failure is said; no export text outside the chosen path; the part-written file is removed")
            .stories(&["DR-16"]).rules(&["R-DR-79", "R-DR-138"]).values(json!({ "fail_after_bytes": 1024, "export": "all" })),
        fx("d31-interrupt", "DS-DR-31", "stored", canaries, "remove", "Cancel: nothing removed, every canary there. Stopped: all of what was named is gone, with the company's skip-list entry, or nothing is; never half")
            .stories(&["DR-17"]).rules(&["R-DR-35", "R-DR-81", "R-DR-91"])
            .values(json!({
                "when": [{ "answer": "cancel" }, { "steps": ["Confirm", "Stop the app before the end", "Restart"] }],
                "what": ["one of Quillon Bank's requests", "Quillon Bank"],
            })),
        fx("d31-what-stays", "DS-DR-31", "stored", "downlink-gb-closed-set", "remove", "The check leaves the overview. TEST-REF-QB-01 stays on Quillon Bank and is in its next letter")
            .stories(&["DR-10", "DR-15", "DR-17"]).rules(&["R-DR-35"])
            .values(json!({ "removes": [
                { "state": "downlink-gb-closed-set", "target": "Netflix's closed erasure", "check": "2026-05-14" },
                { "state": "downlink-gb-in-flight", "target": "the request where TEST-REF-QB-01 was noted", "reference": "TEST-REF-QB-01" },
            ] })),
    ]
}

#[cfg(test)]
mod tests;
