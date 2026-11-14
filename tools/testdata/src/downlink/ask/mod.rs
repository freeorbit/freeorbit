//! DS-DR-23, kinds and the letter, and DS-DR-24, send and mark sent, from `ask/`
//! (DR-06 to DR-08), with the `d23-` and `d24-` fixtures.

pub(crate) mod states;

use serde_json::{json, Value};

use super::manifest::{fx, Dataset, Fx};
use super::shared::companies::MOSS;
use super::shared::{sh_names, P_UK};

pub(crate) use states::all;

fn d23() -> Value {
    json!({
        "persona": P_UK.id,
        "details": { "name": P_UK.name, "account": P_UK.shop_email, "reference": P_UK.reference },
        "asks": [["access"], ["access", "erasure"], ["correction"]],
        "correction": "SYNTHETIC: DLCANARY-D23-1",
        "sh-names": sh_names(),
        "markers": ["DLCANARY-D23-1", "DLCANARY-D23-2", "DLCANARY-D23-3", "DLCANARY-D23-4", "DLCANARY-D23-5", "DLCANARY-D23-6", "DLCANARY-D23-7", "DLCANARY-D23-8"],
    })
}

fn d24() -> Value {
    json!({
        "ways": {
            "Bright Kettle": ["email"], "Larkspur Rail": ["form"],
            "Hollin & Daughters": ["post"], "Quillon Bank": ["email", "form", "post"],
            "Moss & Pike": ["email"],
        },
        "draft_limit": 1800,
        "markers": ["DLCANARY-D24-1", "DLCANARY-D24-2", "DLCANARY-D24-3", "DLCANARY-D24-4", "DLCANARY-D24-5"],
        "local_times": ["23:30", "00:30"],
    })
}

pub const DATASETS: [Dataset; 2] = [
    Dataset {
        id: "DS-DR-23",
        title: "Kinds and the letter",
        covers: &["DR-06", "DR-07"],
        starts_from: &[
            "downlink-four-not-sent",
            "downlink-gb-in-flight",
            "downlink-gb-closed-set",
            "downlink-ask-details-kept",
            "downlink-ask-moved-de-by",
            "downlink-ch-hand-kept",
            "downlink-ask-hand-edited",
            "downlink-ch-hand-kept-empty",
        ],
        data: d23,
    },
    Dataset {
        id: "DS-DR-24",
        title: "Send and mark sent",
        covers: &["DR-08"],
        starts_from: &["downlink-ask-four-drafted", "downlink-gb-in-flight"],
        data: d24,
    },
];

/// The `d23-` and `d24-` fixtures. The one-input cases are the
/// `my-details`, `letter-text`, `mailto-draft`, `form-url`, and
/// `request-date` input classes, tested where each rule lives.
pub fn fixtures() -> Vec<Fx> {
    let kept = "downlink-ask-details-kept";
    let drafted = "downlink-ask-four-drafted";
    vec![
        fx("d23-not-picked", "DS-DR-23", "stored", kept, "open draft", "Only a picked detail lands; an unpicked one reaches neither the letter nor a draft")
            .stories(&["DR-07"]).rules(&["R-DR-68"])
            .values(json!({ "offered": { "name": P_UK.name, "account": P_UK.shop_email, "reference": P_UK.reference }, "picks": [["name"], ["account"], ["reference"], ["name", "account", "reference"], []] })),
        fx("d23-moved-twice", "DS-DR-23", "stored", "downlink-ask-moved-de-by", "change where I live", "Unedited unsent letters end on UK GDPR, or under CH become kept by hand with no due date; the edited one keeps its text and DLCANARY-D23-5, with a note to check it, and under CH also becomes kept by hand; Bright Kettle's sent letter never changes")
            .stories(&["DR-02", "DR-07"]).rules(&["R-DR-88"])
            .values(json!({ "moves": [["DE-BY", "GB"], ["DE-BY", "CH"]], "edited": { "company": "Larkspur Rail", "canary": "DLCANARY-D23-5" }, "sent": "Bright Kettle" })),
        fx("d24-after-event", "DS-DR-24", "typed", "downlink-gb-in-flight", "correct sent date", "The first two kept; 2026-04-23, after the acknowledgement, refused with the reason")
            .stories(&["DR-08", "DR-10"]).rules(&["R-DR-34"])
            .values(json!({ "company": MOSS.name, "kept": ["2026-04-19", "2026-04-22"], "refused": ["2026-04-23"], "acknowledged": "2026-04-22" })),
        fx("d24-twice", "DS-DR-24", "stored", drafted, "mark sent", "One sent event; after a restart, sent or not sent, never half")
            .stories(&["DR-08"]).rules(&["R-DR-22"])
            .values(json!({ "steps": ["Mark Bright Kettle sent twice", "Quit between the dialog and its save, then restart"] })),
    ]
}

#[cfg(test)]
mod tests;
