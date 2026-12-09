//! DS-DR-25, waiting for a reply: due dates, what happened, and proof of who I
//! am, from `wait/` (DR-09 to DR-11), with the `d25-` fixtures. Its manifest
//! holds both readings of each edge day's due date and the one the shipped row
//! picks, and the due date after proof.

pub(crate) mod states;

use serde_json::{json, Value};

use freeorbit_downlink as downlink;

use super::manifest::{fx, Dataset, Fx};
use super::shared::day;

pub(crate) use states::all;

/// UK bank holidays in England and Wales, as GOV.UK publishes them.
pub const UK_HOLIDAYS: [&str; 10] = [
    "2025-12-25",
    "2025-12-26",
    "2026-01-01",
    "2026-04-03",
    "2026-04-06",
    "2026-05-04",
    "2026-05-25",
    "2026-08-31",
    "2026-12-25",
    "2026-12-28",
];

/// The edge sends of DS-DR-25, each with the today it is read on.
pub const EDGE_SENDS: [(&str, &str); 8] = [
    ("2026-01-31", "2026-05-14"),
    ("2026-08-31", "2026-09-01"),
    ("2025-12-31", "2026-05-14"),
    ("2028-02-29", "2028-03-01"),
    ("2026-03-29", "2026-05-14"),
    ("2026-10-25", "2026-10-26"),
    ("2026-04-25", "2026-05-14"),
    ("2026-04-30", "2026-05-14"),
];

/// The next working day in England on or after `date`.
fn working_day(mut date: downlink::Date) -> downlink::Date {
    while date.weekday() >= 5 || UK_HOLIDAYS.contains(&date.to_string().as_str()) {
        date = date.add_days(1);
    }
    date
}

/// Both readings of a due date, and the one each shipped row picks.
pub fn readings(sent: &str) -> Value {
    let laws = downlink::shipped_laws();
    let sent_day = day(sent);
    let picked = |country: &str| {
        laws.law_for(country)
            .map(|law| downlink::due_date(sent_day, law.rule.months).to_string())
    };
    let calendar = sent_day.add_months(1);
    json!({
        "sent": sent,
        "calendar_month": calendar.to_string(),
        "next_working_day": working_day(calendar).to_string(),
        "shipped": { "GB": picked("GB"), "DE": picked("DE"), "NO": picked("NO") },
    })
}

fn due_dates() -> Value {
    json!({
        "edge_days": EDGE_SENDS.iter().map(|(sent, today)| {
            let mut row = readings(sent);
            row["today"] = json!(today);
            row
        }).collect::<Vec<_>>(),
        "same_day_three_rows": readings("2026-04-20"),
        "post": { "company": "Hollin & Daughters", "sent": "2026-04-01", "arrived": "2026-04-06", "due": "2026-05-06" },
    })
}

fn what_happened() -> Value {
    json!({
        "quillon_bank": { "answered_in_part": "2026-04-28", "ticked": [0, 1], "of": 6, "reference": "TEST-REF-QB-01" },
        "moss_and_pike": { "answered_in_part_then_undone": "2026-05-02" },
        "hollin_and_daughters": { "refused": "2026-04-30", "reason": "SYNTHETIC: they say they must keep everything" },
        "markers": "DLCANARY-D25-101 to -120, one per event note, in date order; named states take -121 and up",
    })
}

fn proof_of_who_i_am() -> Value {
    let proof = day("2026-05-04");
    let due = downlink::shipped_laws()
        .law_for("GB")
        .map(|law| downlink::due_date(proof, law.rule.months).to_string());
    json!({
        "id_asked": "2026-04-27", "proof_sent": "2026-05-04", "due_after_proof": due,
        "markers": (201..=209).map(|n| format!("DLCANARY-D25-{n}")).collect::<Vec<_>>(),
        "dropped_file": "DLCANARY-D25-209.png",
        "never": "no ID number and no image of an ID (R-DR-03)",
    })
}

pub const DATASETS: [Dataset; 1] = [Dataset {
    id: "DS-DR-25",
    title: "Waiting for a reply",
    covers: &["DR-09", "DR-10", "DR-11"],
    starts_from: &[
        "downlink-ask-four-drafted",
        "downlink-gb-in-flight",
        "downlink-wait-larkspur-sent",
        "downlink-wait-de-by-sent",
        "downlink-wait-no-sent",
        "downlink-large-mix",
        "downlink-wait-form-acked",
        "downlink-wait-past-limit",
        "downlink-medium-mix",
        "downlink-wait-proof-asked",
        "downlink-wait-proof-pushback",
        "downlink-wait-post-sent",
        "downlink-wait-de-by-weekend-asked",
        "downlink-wait-uk-extended-asked",
    ],
    data: dataset_data,
}];

/// DS-DR-25's data, one part for each flow the area's states serve.
fn dataset_data() -> Value {
    json!({
        "due_dates": due_dates(),
        "what_happened": what_happened(),
        "proof_of_who_i_am": proof_of_who_i_am(),
    })
}

/// The `d25-` fixtures.
pub fn fixtures() -> Vec<Fx> {
    vec![
        fx("d25-drop-file", "DS-DR-25", "typed", "downlink-wait-proof-pushback", "drop a file", "Nothing is kept; the scan finds the name nowhere")
            .stories(&["DR-11"]).rules(&["R-DR-08", "R-DR-75"])
            .values(json!({ "file_name": "DLCANARY-D25-209.png", "bytes": "a 1x1 PNG made at test time; never an ID image (R-DR-03)" })),
    ]
}

#[cfg(test)]
mod tests;
