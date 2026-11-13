//! D30, export, and D31, remove, from `records/` (DR-16, DR-17), with the
//! `d30-` and `d31-` fixtures. An export fixture is read back with an
//! RFC 4180 parser and compared field by field with its manifest (R-80).

pub(crate) mod states;

use serde_json::{json, Value};

use super::hand_over::SKIP_HAND;
use super::manifest::{fx, Dataset, Fx};
use super::shared::sh_names;

pub(crate) use states::all;

fn d30() -> Value {
    json!({
        "every_kept_field": "downlink-gb-closed-set: references, the check dates, the extension and refusal notes (R-55)",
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
        id: "D30",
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
        id: "D31",
        title: "Remove",
        covers: &["DR-17"],
        starts_from: &["downlink-rec-remove-canaries"],
        data: d31,
    },
];

/// The `d30-` and `d31-` fixtures.
pub fn fixtures() -> Vec<Fx> {
    let closed = "downlink-gb-closed-set";
    let canaries = "downlink-rec-remove-canaries";
    vec![
        fx("d30-long-cell", "D30", "stored", "downlink-rec-long-letters", "export", "The cell is kept whole and reads back equal")
            .stories(&["DR-16"]).rules(&["R-40", "R-80"]).values(json!({ "company": "Bright Kettle", "letters_chars": 36_000 })),
        fx("d30-formula", "D30", "stored", closed, "export", "No cell runs as a formula; each such cell starts with ' and reads back as ' plus the text")
            .stories(&["DR-16"]).rules(&["R-39"])
            .values(json!({ "starts": ["=", "+", "-", "@", "\t", "\r"], "names": ["=Moss & Pike", "+Pike", "-Pike", "@Pike", "\tPike", "\rPike"], "notes": ["=SUM(A1) DLCANARY-D30-4", "+44 DLCANARY-D30-5", "-1 DLCANARY-D30-6", "@me DLCANARY-D30-7", "\ttab DLCANARY-D30-8", "\rcr DLCANARY-D30-9"] })),
        fx("d30-quoting", "D30", "stored", closed, "export", "Quoted, and read back byte for byte")
            .stories(&["DR-16"]).rules(&["R-38", "R-80"])
            .values(json!({ "letters": ["a, b and c DLCANARY-D30-10", "she said \"no\" DLCANARY-D30-11", "line\r\nbreak", "lone\rcr", "lone\nlf"] })),
        fx("d30-hand-kept", "D30", "stored", "downlink-ch-hand-kept", "export", "The row has an empty due date and its letter as sent")
            .stories(&["DR-02", "DR-16"]).rules(&["R-55"]).values(json!({ "company": "Moss & Pike", "due": "" })),
        fx("d30-large", "D30", "stored", "downlink-large-mix", "export", "Reads back equal to the manifest")
            .stories(&["DR-16"]).rules(&["R-24", "R-80"]).values(json!({ "manifest": "generate downlink large", "rows": 1200 })),
        fx("d30-cancel", "D30", "stored", closed, "export", "No file, a plain message, nothing left in temp")
            .stories(&["DR-16"]).rules(&["R-79"]).values(json!({ "dialog": ["cancel", "/proc/freeorbit-unwritable/export.csv"] })),
        fx("d30-cut-off", "D30", "unit", "", "export", "The failure is said; no export text outside the chosen path")
            .stories(&["DR-16"]).rules(&["R-79"]).values(json!({ "fail_after_bytes": 1024 })),
        fx("d31-cancel", "D31", "stored", canaries, "remove", "Nothing removed; every canary there")
            .stories(&["DR-17"]).rules(&["R-81"]).values(json!({ "target": "Quillon Bank", "answer": "cancel" })),
        fx("d31-cut-off", "D31", "stored", canaries, "remove", "After a restart, either all of it is gone and its domains are on the skip list, or nothing is removed; never half")
            .stories(&["DR-17"]).rules(&["R-35"]).values(json!({ "target": "Quillon Bank", "steps": ["Confirm", "Stop the app before the end", "Restart"] })),
        fx("d31-check", "D31", "stored", closed, "remove", "The check leaves the overview")
            .stories(&["DR-15", "DR-17"]).rules(&["R-35"]).values(json!({ "target": "Netflix's closed erasure", "check": "2026-05-14" })),
        fx("d31-reference", "D31", "stored", "downlink-gb-in-flight", "remove", "TEST-REF-QB-01 stays on Quillon Bank and is in its next letter")
            .stories(&["DR-10", "DR-17"]).rules(&["R-35"]).values(json!({ "target": "Quillon Bank's access request", "reference": "TEST-REF-QB-01" })),
        fx("d31-scan", "D31", "stored", canaries, "scan", "No removed canary in storage, logs, temp, or a new export")
            .stories(&["DR-17"]).rules(&["R-08"]).values(json!({ "canaries": (1..=12).map(|n| format!("DLCANARY-D31-{n}")).collect::<Vec<_>>() })),
        fx("d31-skip-hand", "D31", "stored", canaries, "remove", "Both registered domains on the skip list, and no other trace")
            .stories(&["DR-04", "DR-17"]).rules(&["R-91"])
            .values(json!({ "company": { "name": SKIP_HAND.0, "email": SKIP_HAND.1, "form": SKIP_HAND.2 }, "skip_list": ["pikeforms.test", "pike-requests.test"] })),
    ]
}

#[cfg(test)]
mod tests;
