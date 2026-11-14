//! DS-DR-17, first open, and DS-DR-18, the overview mix, from `overview/` (DR-01).
//! DR-01 is low risk, so the area has checks and no edge-case fixtures.
//! The window requests W1 to W9 sit on weekdays, so no weekend moves them (R-DR-61).

pub(crate) mod states;

use serde_json::{json, Value};

use super::manifest::Dataset;

pub(crate) use states::all;

/// W1 to W9 of `overview/data.md`: key, company, status, sent, due.
pub const WINDOW: [(&str, &str, &str, &str, &str); 9] = [
    ("W1", "Larkspur Rail", "sent", "2026-04-13", "2026-05-13"),
    ("W2", "Quillon Bank", "sent", "2026-04-14", "2026-05-14"),
    ("W3", "Fjordlys", "acknowledged", "2026-04-21", "2026-05-21"),
    (
        "W4",
        "Bu\u{308}cherstube",
        "sent",
        "2026-04-22",
        "2026-05-22",
    ),
    (
        "W5",
        "Tamarind Outfitters",
        "refused",
        "2026-04-01",
        "2026-05-01",
    ),
    (
        "W6",
        "Bright Kettle",
        "answered-in-full",
        "2026-04-01",
        "2026-05-01",
    ),
    ("W7", "Netflix", "closed-done", "2026-04-01", "2026-05-01"),
    (
        "W8",
        "Ostrava Lamps",
        "waiting-on-id",
        "2026-04-06",
        "2026-05-06",
    ),
    ("W9", "Moss & Pike", "not-sent", "", ""),
];

fn window() -> Value {
    json!({
        "window": WINDOW.iter().map(|(key, company, status, sent, due)| json!({
            "key": key, "company": company, "status": status, "sent": sent, "due": due,
        })).collect::<Vec<_>>(),
        "blocks": { "follow_up": ["W1", "W5", "W6"], "wait": ["W2", "W3", "W4", "W8"], "ask": ["W9"], "none": ["W7"] },
        "due_within_seven_days": ["W2", "W3"],
        "late": ["W1"],
        "second_open_of_went_late": "2026-05-21",
        "ties_late_order": ["Fjordlys", "Larkspur Rail", "Quillon Bank"],
        "ladder_suggestions": [
            "Larkspur Rail", "Quillon Bank's erasure check", "Bright Kettle",
            "Hollin & Daughters", "pick another company",
        ],
        "assistant_calls": 0,
    })
}

fn first_open() -> Value {
    json!({ "run": ["p-uk sets GB", "p-uk picks Bright Kettle"], "list": "companies-v1.toml" })
}

pub const DATASETS: [Dataset; 2] = [
    Dataset {
        id: "DS-DR-17",
        title: "First open",
        covers: &["DR-01", "DR-02"],
        starts_from: &["downlink-fresh"],
        data: first_open,
    },
    Dataset {
        id: "DS-DR-18",
        title: "Overview mix",
        covers: &["DR-01"],
        starts_from: &[
            "downlink-overview-window",
            "downlink-overview-ladder",
            "downlink-overview-ties",
            "downlink-overview-went-late",
            "downlink-ch-hand-kept",
            "downlink-small-mix",
            "downlink-medium-mix",
            "downlink-large-mix",
        ],
        data: window,
    },
];

#[cfg(test)]
mod tests;
