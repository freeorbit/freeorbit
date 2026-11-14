//! DS-DR-28 reminders and complaints, and DS-DR-29 close and check again, from
//! `follow-up/` (DR-12 to DR-15), with the `d28-` fixtures. DR-12, DR-14,
//! and DR-15 are low risk: checks only, no fixtures.

pub(crate) mod states;

use serde_json::{json, Value};

use super::manifest::{fx, Dataset, Fx};

pub(crate) use states::all;

fn d28() -> Value {
    json!({
        "reminders": [
            { "company": "Bright Kettle", "why": "late", "first_sent": "2026-03-10", "first_due": "2026-04-10" },
            { "company": "Quillon Bank", "why": "answered in part", "missing": [
                "Who they shared it with", "How long they keep it",
                "Where it came from, if not from you", "Your rights, and how to complain",
            ] },
        ],
        "complaints": ["Bright Kettle", "Hollin & Daughters", "Quillon Bank"],
        "regulators": { "p-uk": "GB", "p-eu": "DE-BY", "p-eea": "NO", "p-out": null },
        "regulator_reference": "TEST-REG-0001",
        "day_14": { "Bright Kettle": "2026-04-30", "Quillon Bank": "2026-05-01" },
        "markers": "DLCANARY-D28-1 and up, in reminder and complaint edits",
    })
}

fn d29() -> Value {
    json!({
        "netflix_check": "2026-05-14",
        "tamarind_check": "2026-08-03",
        "ostrava": "given up 2026-03-01 while sent",
        "fjordlys_default_check": "2026-11-14",
        "check_from_late_august": { "2026-08-29": "2027-02-28", "2026-08-30": "2027-02-28", "2026-08-31": "2027-02-28", "2027-08-31": "2028-02-29" },
        "markers": "DLCANARY-D29-1 to -20 in generated close notes; named states take -21 and up",
    })
}

pub const DATASETS: [Dataset; 2] = [
    Dataset {
        id: "DS-DR-28",
        title: "Reminders and complaints",
        covers: &["DR-12", "DR-13"],
        starts_from: &[
            "downlink-gb-in-flight",
            "downlink-fu-reminded-day14",
            "downlink-fu-complaint-sent",
            "downlink-wait-de-by-sent",
            "downlink-wait-no-sent",
            "downlink-ch-hand-kept",
        ],
        data: d28,
    },
    Dataset {
        id: "DS-DR-29",
        title: "Close and check again",
        covers: &["DR-14", "DR-15"],
        starts_from: &[
            "downlink-gb-closed-set",
            "downlink-fu-erasure-answered",
            "downlink-fu-closed-full-note",
        ],
        data: d29,
    },
];

/// The `d28-` fixtures.
pub fn fixtures() -> Vec<Fx> {
    let flight = "downlink-gb-in-flight";
    let complained = "downlink-fu-complaint-sent";
    let history: Vec<Value> = (1..=40)
        .map(|n| {
            let kind = if n % 10 == 0 { "undo" } else { "acknowledged" };
            json!({ "n": n, "kind": kind, "on": format!("2026-04-{:02}", 10 + n / 2), "note": format!("DLCANARY-D28-{}", 10 + n) })
        })
        .collect();
    vec![
        fx("d28-attach", "DS-DR-28", "stored", flight, "start complaint", "The attach list names the request and each reminder as held, and the reply as mine; every date by value, in history order; undos shown as the request shows them")
            .stories(&["DR-13"]).rules(&["R-DR-74", "R-DR-76", "R-DR-77"])
            .values(json!({
                "company": "Bright Kettle", "pairwise": true,
                "reminders": [[], ["2026-04-20"], ["2026-04-20", "2026-04-27", "2026-05-04"]],
                "reply": ["none", "in part", "refused"],
                "history": [history[..3].to_vec(), history],
            })),
        fx("d28-move", "DS-DR-28", "typed", flight, "change where I live", "Before: the new place's regulator, or for CH a blank regulator named before sending; the complaint cites UK GDPR. After: the kept complaint is byte for byte the same")
            .stories(&["DR-02", "DR-13"]).rules(&["R-DR-25", "R-DR-34", "R-DR-148"])
            .values(json!({
                "moves": [["DE", "DE-BY"], ["CH", null]],
                "when": [
                    { "at": "before starting the complaint", "state": flight, "company": "Bright Kettle" },
                    { "at": "after marking it sent", "state": complained, "company": "Hollin & Daughters" },
                ],
            })),
    ]
}

#[cfg(test)]
mod tests;
