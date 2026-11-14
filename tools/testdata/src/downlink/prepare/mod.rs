//! DS-DR-19 where you live, DS-DR-20 the company list, and DS-DR-21 a company typed by
//! hand, from `prepare/` (DR-02 to DR-04), with fixtures pr-12 to pr-15, pr-17, and pr-18.

pub(crate) mod states;

use serde_json::{json, Value};

use freeorbit_downlink as downlink;

use super::manifest::{fx, Dataset, Fx};
use super::shared::companies::{list_toml, ENTRIES, MOSS};
use super::shared::{sh_names, SEED};

pub(crate) use states::all;

/// The covered countries, the German states, and CH and US, as the shipped rows give them.
fn countries() -> Value {
    let rows: Vec<Value> = downlink::country_choices()
        .into_iter()
        .filter(|c| c.law.is_some() || c.code == "CH" || c.code == "US")
        .map(|c| {
            json!({
                "code": c.code,
                "law": c.law.map(|l| l.name),
                "regulator": c.regulator.map(|r| r.name),
                "states": c.states.iter().map(|s| json!({ "code": s.code, "regulator": s.regulator.name })).collect::<Vec<_>>(),
            })
        })
        .collect();
    json!({ "countries": rows, "markers": ["DLCANARY-D19-1", "DLCANARY-D19-2"] })
}

fn lists() -> Value {
    json!({
        "named": ENTRIES.iter().map(|e| json!({
            "key": e.key, "name": e.name, "domain": e.domain, "email": e.email,
            "form": e.form, "postal": e.postal, "region": e.region, "v1": e.in_v1, "v2": e.in_v2,
        })).collect::<Vec<_>>(),
        "files": ["companies-v1.toml", "companies-v2.toml"],
        "medium": "generate downlink medium writes both lists at 300 entries",
    })
}

fn typed() -> Value {
    json!({
        "h-moss": { "name": MOSS.name, "email": MOSS.email },
        "sh-names": sh_names(),
        "markers": "DLCANARY-D21-n in each typed field and in the letter as sent",
    })
}

pub const DATASETS: [Dataset; 3] = [
    Dataset {
        id: "DS-DR-19",
        title: "Where you live",
        covers: &["DR-02"],
        starts_from: &[
            "downlink-fresh",
            "downlink-de-by-sent",
            "downlink-lives-ch",
            "downlink-where-mixed-letters",
            "downlink-medium-mix",
        ],
        data: countries,
    },
    Dataset {
        id: "DS-DR-20",
        title: "The company list",
        covers: &["DR-03"],
        starts_from: &[
            "downlink-lives-gb",
            "downlink-lives-de-by",
            "downlink-four-not-sent",
            "downlink-list-v2-arrived",
        ],
        data: lists,
    },
    Dataset {
        id: "DS-DR-21",
        title: "A company typed by hand",
        covers: &["DR-04"],
        starts_from: &["downlink-four-not-sent", "downlink-hand-sent"],
        data: typed,
    },
];

/// The fixtures of `prepare/`: pr-12 to pr-15, pr-17, and pr-18. The
/// one-input cases are the `typed-text`, `company-name`, `email-address`,
/// and `form-url` input classes, tested where each rule lives.
pub fn fixtures() -> Vec<Fx> {
    let mixed = "downlink-where-mixed-letters";
    vec![
        fx("pr-12", "DS-DR-21", "typed", "downlink-four-not-sent", "Save", "One row at most. After a restart there is a whole row or none")
            .stories(&["DR-04"]).rules(&["R-DR-22"])
            .values(json!({ "name": "Pike Annex", "email": "privacy@pikeannex.test", "steps": ["Press Save twice quickly", "Quit between Save and the row showing, then restart"] })),
        fx("pr-13", "DS-DR-21", "stored", "downlink-hand-sent", "Edit", "The sent request keeps the old address. Its letter as sent still holds the old value and DLCANARY-D21-1, byte for byte")
            .stories(&["DR-04"]).rules(&["R-DR-34"])
            .values(json!({ "old": "privacy@mosspike.test", "new": "privacy+DLCANARY-D21-2@mosspike.test" })),
        fx("pr-14", "DS-DR-21", "stored", "downlink-hand-sent", "Remove", "It asks first, naming the request. Afterwards no canary from it is on disk")
            .stories(&["DR-04", "DR-17"]).rules(&["R-DR-08", "R-DR-35"])
            .values(json!({ "canaries": {
                "letter as sent": "DLCANARY-D21-1", "email after pr-13": "DLCANARY-D21-2",
                "form": "https://mosspike.test/DLCANARY-D21-3", "postal": "DLCANARY-D21-4, Leeds ZZ99 4MP",
                "reference": "TEST-DLCANARY-D21-5",
            } })),
        fx("pr-15", "DS-DR-19", "stored", mixed, "change where I live", "After each move: each sent request keeps its law, regulator, and due date, and says so; Bright Kettle stays UK GDPR, the ICO, 2026-05-20; each letter as sent is the same, byte for byte; at medium, every sent request matches its manifest row from before; unedited unsent letters are redrafted under the new law, and in CH become kept by hand, with no due date; edited ones keep my text and canary, with a note to check it; back in GB, Use the template gives the GB template")
            .stories(&["DR-02", "DR-07"]).rules(&["R-DR-24", "R-DR-34", "R-DR-64", "R-DR-88"])
            .values(json!({
                "pairwise": true,
                "moves": [[["DE", "DE-BY"]], [["NO", null]], [["CH", null]], [["DE", "DE-BY"], ["GB", null]]],
                "starts": [
                    { "state": mixed },
                    { "state": "downlink-medium-mix", "profile": "medium", "edit_every": 2 },
                ],
                "record": ["law", "regulator", "due", "letter as sent"],
            })),
        fx("pr-17", "DS-DR-19", "typed", mixed, "Save", "Where I live stays GB, never DE without a state. One change, none applied twice")
            .stories(&["DR-02"]).rules(&["R-DR-86"])
            .values(json!({ "steps": ["Pick DE with no state, then quit", "Pick DE-BY and press Save twice"] })),
        fx("pr-18", "DS-DR-19", "date", mixed, "correct sent date", "It stays under UK GDPR and the ICO. The due date follows the UK row from 2026-04-18, and the kept letter is unchanged")
            .stories(&["DR-02", "DR-08"]).rules(&["R-DR-60", "R-DR-64"])
            .values(json!({ "move": ["DE", "DE-BY"], "sent": "2026-04-18", "local_times": ["23:30", "00:30"], "due_uk": "2026-05-18" })),
    ]
}

/// List v1 and v2 at the small size, 30 entries each.
pub fn list_files() -> Vec<(String, Vec<u8>)> {
    [1, 2]
        .map(|v| {
            (
                format!("companies-v{v}.toml"),
                list_toml(v, 30, SEED).into_bytes(),
            )
        })
        .into()
}

#[cfg(test)]
mod tests;
