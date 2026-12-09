//! DS-DR-28, reminders, complaints, and closing, from `follow-up/` (DR-12 to
//! DR-15), with the `d28-` fixtures. DR-12, DR-14,
//! and DR-15 are low risk: checks only, no fixtures.

pub(crate) mod states;

use serde_json::{json, Value};

use super::manifest::{fx, Dataset, Fx};

pub(crate) use states::all;

fn reminders_and_complaints() -> Value {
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

fn close_and_check_again() -> Value {
    json!({
        "netflix_check": "2026-05-14",
        "tamarind_check": "2026-08-03",
        "ostrava": "given up 2026-03-01 while sent",
        "fjordlys_default_check": "2026-11-14",
        "check_from_late_august": { "2026-08-29": "2027-02-28", "2026-08-30": "2027-02-28", "2026-08-31": "2027-02-28", "2027-08-31": "2028-02-29" },
        "markers": "DLCANARY-D28-101 to -120 in generated close notes; named states take -121 and up",
    })
}

pub const DATASETS: [Dataset; 1] = [Dataset {
    id: "DS-DR-28",
    title: "Reminders, complaints, and closing",
    covers: &["DR-12", "DR-13", "DR-14", "DR-15"],
    starts_from: &[
        "downlink-gb-in-flight",
        "downlink-fu-reminded-day14",
        "downlink-fu-complaint-sent",
        "downlink-wait-de-by-sent",
        "downlink-wait-no-sent",
        "downlink-ch-hand-kept",
        "downlink-gb-closed-set",
        "downlink-fu-erasure-answered",
        "downlink-fu-closed-full-note",
        "downlink-fu-de-by-part-reminded",
        "downlink-fu-pl-late",
    ],
    data: dataset_data,
}];

/// DS-DR-28's data, one part for each flow the area's states serve.
fn dataset_data() -> Value {
    json!({
        "reminders_and_complaints": reminders_and_complaints(),
        "close_and_check_again": close_and_check_again(),
    })
}

/// The `d28-` fixtures.
pub fn fixtures() -> Vec<Fx> {
    let flight = "downlink-gb-in-flight";
    let complained = "downlink-fu-complaint-sent";
    vec![
        fx("d28-move", "DS-DR-28", "typed", flight, "change where I live", "Before: the new place's regulator, or for CH a blank regulator named before sending; the complaint cites UK GDPR. After: the kept complaint is byte for byte the same")
            .stories(&["DR-02", "DR-13"]).rules(&["R-DR-34"])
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
