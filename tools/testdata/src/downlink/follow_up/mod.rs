//! D28 reminders and complaints, and D29 close and check again, from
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
        id: "D28",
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
        id: "D29",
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
        fx("d28-reminders", "D28", "stored", flight, "start complaint", "The attach list names each reminder held, and none when there is none")
            .stories(&["DR-13"]).rules(&["R-77"])
            .values(json!({ "company": "Bright Kettle", "reminders": [[], ["2026-04-20"], ["2026-04-20", "2026-04-27", "2026-05-04"]] })),
        fx("d28-history", "D28", "stored", flight, "start complaint", "Every date in history order, undos as the request shows them")
            .stories(&["DR-13"]).rules(&["R-74", "R-76"]).values(json!({ "company": "Moss & Pike", "events": history })),
        fx("d28-kept-copy", "D28", "stored", complained, "change where I live", "The kept complaint is the same byte for byte")
            .stories(&["DR-13"]).rules(&["R-34"]).values(json!({ "company": "Hollin & Daughters", "move": ["DE", "DE-BY"] })),
        fx("d28-moved", "D28", "typed", flight, "start complaint", "Sent to the DE-BY regulator row; the request still shows UK GDPR. The complaint cites UK GDPR, the law it was sent under")
            .stories(&["DR-02", "DR-13"]).rules(&["R-25"]).values(json!({ "company": "Bright Kettle", "move": ["DE", "DE-BY"] })),
        fx("d28-reg-shape", "D28", "stored", flight, "start complaint", "Only the way the row has is shown")
            .stories(&["DR-13"]).rules(&["R-25", "R-33"])
            .values(json!({ "rows": [
                { "country": "GB", "name": "Test Regulator, page only", "complaint_page": "https://regulator.invalid/complain" },
                { "country": "GB", "name": "Test Regulator, post only", "address": "Test Regulator, 1 Test Square, Leeds ZZ99 2TR" },
            ] })),
        fx("d28-reg-ref", "D28", "typed", complained, "note reference", "Kept whole, shown as plain text")
            .stories(&["DR-13"]).rules(&["R-58"])
            .values(json!({ "reference": format!("TEST-REG-<b>{}</b>\u{202e}", "9".repeat(483)) })),
    ]
}

#[cfg(test)]
mod tests;
