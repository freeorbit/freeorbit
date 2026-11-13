//! D25 due dates, D26 what happened, and D27 proof of who I am, from
//! `wait/` (DR-09 to DR-11), with the `d25-` to `d27-` fixtures. D25's
//! manifest holds both readings of each edge day's due date and the one the
//! shipped row picks (R-47); D27's the due date after proof (R-73).

pub(crate) mod states;

use serde_json::{json, Value};

use freeorbit_downlink as downlink;

use super::manifest::{fx, Dataset, Fx};
use super::shared::{day, long_text};

pub(crate) use states::all;

/// UK bank holidays in England and Wales, as GOV.UK publishes them (R-48).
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

/// The edge sends of D25, each with the today it is read on.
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
        "markers": "DLCANARY-D26-1 to -20, one per event note, in date order (R-74); named states take -21 and up",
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
        "never": "no ID number and no image of an ID (R-03)",
    })
}

pub const DATASETS: [Dataset; 3] = [
    Dataset {
        id: "D25",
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
        id: "D26",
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
        id: "D27",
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
    let asked = "downlink-wait-proof-asked";
    let pushback = "downlink-wait-proof-pushback";
    vec![
        fx("d25-month-ends", "D25", "date", drafted, "mark sent", "Due as the shipped row picks; the manifest holds both readings")
            .stories(&["DR-09"]).rules(&["R-46", "R-47"])
            .values(json!({ "sends": (["2026-01-31", "2026-08-31", "2025-12-31", "2028-02-29"].map(readings)), "today_for_2028": "2028-03-01" })),
        fx("d25-holiday", "D25", "date", drafted, "mark sent", "As the shipped row picks, with the next working day also recorded")
            .stories(&["DR-09"]).rules(&["R-47", "R-48"])
            .values(json!({ "sends": (["2026-04-25", "2026-04-30"].map(readings)) })),
        fx("d25-dst", "D25", "date", drafted, "mark sent", "Day one is the local day; the hour change moves nothing")
            .stories(&["DR-09"]).rules(&["R-46", "R-60"])
            .values(json!({ "sends": (["2026-03-29", "2026-10-25"].map(readings)), "local_times": ["00:30", "23:30"] })),
        fx("d25-late-edge", "D25", "date", flight, "open overview", "Due day: not late, 0 days left. Day after: late, on the request and the overview")
            .stories(&["DR-01", "DR-09"]).rules(&["R-37", "R-72"])
            .values(json!({ "company": "Moss & Pike", "due": "2026-05-20", "todays": ["2026-05-20", "2026-05-21"] })),
        fx("d25-ext-limit", "D25", "typed", "downlink-wait-larkspur-sent", "record extended", "At the limit it moves; past it the due date stays 2026-06-02, the company's date is a note, and late, days left, and the reminder follow 2026-06-02")
            .stories(&["DR-09", "DR-10"]).rules(&["R-36"])
            .values(json!({ "on": "2026-03-20", "dates": ["2026-06-02", "2026-06-03", "2026-07-30"], "limit": "2026-06-02" })),
        fx("d25-post-guess", "D25", "typed", drafted, "mark sent", "The guess uses the shipped days, is marked as a guess, and moves with the first correction. The entered 2026-05-13 stays through the second")
            .stories(&["DR-08", "DR-09"]).rules(&["R-25"])
            .values(json!({ "company": "Hollin & Daughters", "steps": [
                { "mark_sent": "2026-05-11", "by": "post" }, { "correct_sent": "2026-05-08" },
                { "arrival": "2026-05-13" }, { "correct_sent": "2026-05-09" },
            ] })),
        fx("d25-large", "D25", "stored", "downlink-large-mix", "open overview", "Every due date and late flag matches the manifest")
            .stories(&["DR-09"]).rules(&["R-24"]).values(json!({ "manifest": "generate downlink large" })),
        fx("d26-event-dates", "D26", "typed", flight, "record event", "On the sent day and today: kept; before the sent day and tomorrow: refused with the reason")
            .stories(&["DR-10"]).rules(&["R-74"])
            .values(json!({ "company": "Moss & Pike", "sent": "2026-04-20", "kept": ["2026-04-20", "2026-05-14"], "refused": ["2026-04-19", "2026-05-15"] })),
        fx("d26-same-day", "D26", "typed", flight, "record event", "The history keeps the order they were entered")
            .stories(&["DR-10"]).rules(&["R-74"])
            .values(json!({ "company": "Moss & Pike", "on": "2026-05-12", "notes": ["DLCANARY-D26-1", "DLCANARY-D26-2", "DLCANARY-D26-3"] })),
        fx("d26-undo-again", "D26", "stored", flight, "undo", "One undo takes back the last change; a second in a row is not offered. After a restart the undo shows in the history and the change stays undone")
            .stories(&["DR-10"]).rules(&["R-56", "R-89"])
            .values(json!({ "steps": ["Record answered in part on Moss & Pike, note DLCANARY-D26-4", "Undo", "Look for a second undo", "Restart"] })),
        fx("d26-notes", "D26", "typed", flight, "record event", "An empty note is no note; the rest kept whole and shown as plain text")
            .stories(&["DR-10"]).rules(&["R-39", "R-58"])
            .values(json!({ "notes": [
                "", long_text("SYNTHETIC: a long note. DLCANARY-D26-5", 10_000), "<script>alert(1)</script>",
                "\u{202e}eton a", "[x](javascript:alert(1))", "=SUM(A1)", "+44", "-1", "@me",
            ] })),
        fx("d26-two-kinds", "D26", "typed", "downlink-gb-closed-set", "reopen and record", "The list holds each kind's items; answered in full needs every item of both kinds ticked")
            .stories(&["DR-10"]).rules(&["R-25"])
            .values(json!({ "company": "Tamarind Outfitters", "rights": ["access", "erasure"], "items": 9, "ticks": [0, 1, 6] })),
        fx("d26-volume", "D26", "stored", "downlink-medium-mix", "open request", "Each request's history matches the manifest order")
            .stories(&["DR-10"]).rules(&["R-24"]).values(json!({ "manifest": "generate downlink medium" })),
        fx("d27-pause-day", "D27", "typed", "downlink-one-sent-gb", "record ID asked", "In each case a whole new period from the proof date, as in the manifest")
            .stories(&["DR-11"]).rules(&["R-73"])
            .values(json!({ "sent": "2026-04-20", "due": "2026-05-20", "asked": ["2026-04-20", "2026-05-20", "2026-05-21"], "proof": "2026-05-22", "today": "2026-05-22", "due_after_proof": "2026-06-22" })),
        fx("d27-proof-same-day", "D27", "typed", asked, "mark proof sent", "The deadline starts again that day")
            .stories(&["DR-11"]).rules(&["R-73"]).values(json!({ "asked": "2026-04-27", "proof": "2026-04-27", "due_after_proof": "2026-05-27" })),
        fx("d27-proof-dates", "D27", "typed", asked, "mark proof sent", "Refused with the reason")
            .stories(&["DR-11"]).rules(&["R-73"]).values(json!({ "refused": ["2026-04-26", "2026-05-15"] })),
        fx("d27-twice", "D27", "typed", asked, "record ID asked", "Pauses again; the history shows both pauses")
            .stories(&["DR-11"]).rules(&["R-73"])
            .values(json!({ "steps": [{ "proof": "2026-05-04" }, { "id_asked": "2026-05-08", "note": "DLCANARY-D27-2" }] })),
        fx("d27-after-extension", "D27", "typed", flight, "record ID asked", "The 2026-06-02 extension is dropped; after proof, a whole new period, and no extension note decides late")
            .stories(&["DR-09", "DR-11"]).rules(&["R-73"])
            .values(json!({ "company": "Larkspur Rail", "id_asked": "2026-04-01", "proof": "2026-04-10", "due_after_proof": "2026-05-11" })),
        fx("d27-drop-file", "D27", "typed", pushback, "drop a file", "Nothing kept; the scan finds the name nowhere")
            .stories(&["DR-11"]).rules(&["R-08", "R-75"])
            .values(json!({ "file_name": "DLCANARY-D27-9.png", "bytes": "a 1x1 PNG made at test time; never an ID image (R-03)" })),
        fx("d27-scan", "D27", "stored", pushback, "scan", "No file in plugin storage, logs, or temp; notes kept only as notes")
            .stories(&["DR-11"]).rules(&["R-08", "R-75"])
            .values(json!({ "canaries": (1..=9).map(|n| format!("DLCANARY-D27-{n}")).collect::<Vec<_>>() })),
    ]
}

#[cfg(test)]
mod tests;
