//! DS-DR-25 due dates, DS-DR-26 what happened, and DS-DR-27 proof of who I am, from
//! `wait/` (DR-09 to DR-11), with the `d25-` to `d27-` fixtures. DS-DR-25's
//! manifest holds both readings of each edge day's due date and the one the
//! shipped row picks (R-DR-47); DS-DR-27's the due date after proof (R-DR-73).

pub(crate) mod states;

use serde_json::{json, Value};

use freeorbit_downlink as downlink;

use super::manifest::{fx, Dataset, Fx};
use super::shared::day;

pub(crate) use states::all;

/// UK bank holidays in England and Wales, as GOV.UK publishes them (R-DR-48).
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

fn d25() -> Value {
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

fn d26() -> Value {
    json!({
        "quillon_bank": { "answered_in_part": "2026-04-28", "ticked": [0, 1], "of": 6, "reference": "TEST-REF-QB-01" },
        "moss_and_pike": { "answered_in_part_then_undone": "2026-05-02", "note": "the plugin has no undo yet (38h)" },
        "hollin_and_daughters": { "refused": "2026-04-30", "reason": "SYNTHETIC: they say they must keep everything" },
        "markers": "DLCANARY-D26-1 to -20, one per event note, in date order (R-DR-74); named states take -21 and up",
    })
}

fn d27() -> Value {
    let proof = day("2026-05-04");
    let due = downlink::shipped_laws()
        .law_for("GB")
        .map(|law| downlink::due_date(proof, law.rule.months).to_string());
    json!({
        "id_asked": "2026-04-27", "proof_sent": "2026-05-04", "due_after_proof": due,
        "markers": (1..=9).map(|n| format!("DLCANARY-D27-{n}")).collect::<Vec<_>>(),
        "dropped_file": "DLCANARY-D27-9.png",
        "never": "no ID number and no image of an ID (R-DR-03)",
    })
}

pub const DATASETS: [Dataset; 3] = [
    Dataset {
        id: "DS-DR-25",
        title: "Due dates",
        covers: &["DR-09"],
        starts_from: &[
            "downlink-ask-four-drafted",
            "downlink-gb-in-flight",
            "downlink-wait-larkspur-sent",
            "downlink-wait-de-by-sent",
            "downlink-wait-no-sent",
            "downlink-large-mix",
            "downlink-wait-form-acked",
            "downlink-wait-past-limit",
        ],
        data: d25,
    },
    Dataset {
        id: "DS-DR-26",
        title: "What happened",
        covers: &["DR-10"],
        starts_from: &[
            "downlink-gb-in-flight",
            "downlink-medium-mix",
            "downlink-wait-form-acked",
            "downlink-wait-past-limit",
        ],
        data: d26,
    },
    Dataset {
        id: "DS-DR-27",
        title: "Proof of who I am",
        covers: &["DR-11"],
        starts_from: &["downlink-wait-proof-asked", "downlink-wait-proof-pushback"],
        data: d27,
    },
];

/// The `d25-`, `d26-`, and `d27-` fixtures.
pub fn fixtures() -> Vec<Fx> {
    let drafted = "downlink-ask-four-drafted";
    let flight = "downlink-gb-in-flight";
    vec![
        fx("d25-late-edge", "DS-DR-25", "date", flight, "open overview", "Untouched: not late on the due day, with 0 days left; late from the day after, on the request and the overview. The other four are never late")
            .stories(&["DR-01", "DR-09", "DR-11"]).rules(&["R-DR-37", "R-DR-72"])
            .values(json!({
                "company": "Moss & Pike", "due": "2026-05-20", "pairwise": true,
                "todays": ["2026-05-20", "2026-05-21", "2026-06-30"], "reopen": "the app each time",
                "moss": ["untouched", "refused", "waiting on my ID", "answered in full", "closed"],
            })),
        fx("d25-post-guess", "DS-DR-25", "typed", drafted, "mark sent", "The guess uses the shipped days, is marked as a guess, and moves with the first correction. The entered 2026-05-13 stays through the second")
            .stories(&["DR-08", "DR-09"]).rules(&["R-DR-25"])
            .values(json!({ "company": "Hollin & Daughters", "steps": [
                { "mark_sent": "2026-05-11", "by": "post" }, { "correct_sent": "2026-05-08" },
                { "arrival": "2026-05-13" }, { "correct_sent": "2026-05-09" },
            ] })),
        fx("d26-order-undo", "DS-DR-26", "typed", flight, "record events, undo", "One day's events list in the order entered. Undo takes back the last change entered; a second undo in a row is not offered; after a restart the undo shows in the history, and the change stays undone")
            .stories(&["DR-10"]).rules(&["R-DR-56", "R-DR-74", "R-DR-89"])
            .values(json!({
                "company": "Moss & Pike",
                "same_day": { "on": "2026-05-12", "notes": ["DLCANARY-D26-1", "DLCANARY-D26-2", "DLCANARY-D26-3"] },
                "later": ["2026-05-13", "2026-05-14"],
                "undo": ["once", "twice in a row", "after a restart"],
            })),
        fx("d26-two-kinds", "DS-DR-26", "typed", "downlink-gb-closed-set", "reopen and record", "The list holds each kind's items; answered in full needs every item of both kinds ticked")
            .stories(&["DR-10"]).rules(&["R-DR-25"])
            .values(json!({ "company": "Tamarind Outfitters", "rights": ["access", "erasure"], "items": 9, "ticks": [0, 1, 6] })),
        fx("d27-pause-order", "DS-DR-27", "typed", flight, "record ID asked, then proof sent", "After proof, a whole new period from the proof date. An earlier extension is dropped, and no extension note decides late; the history shows each pause; the status goes back to the one before this ask; an extended one goes back to extended, with the new period's due date")
            .stories(&["DR-09", "DR-11"]).rules(&["R-DR-73", "R-DR-102"])
            .values(json!({
                "company": "Larkspur Rail", "pairwise": true,
                "before": ["nothing", "the extension to 2026-06-02", "an earlier ask and proof"],
                "status": ["sent", "acknowledged", "extended"],
            })),
        fx("d27-drop-file", "DS-DR-27", "typed", "downlink-wait-proof-pushback", "drop a file", "Nothing is kept; the scan finds the name nowhere")
            .stories(&["DR-11"]).rules(&["R-DR-08", "R-DR-75"])
            .values(json!({ "file_name": "DLCANARY-D27-9.png", "bytes": "a 1x1 PNG made at test time; never an ID image (R-DR-03)" })),
    ]
}

#[cfg(test)]
mod tests;
