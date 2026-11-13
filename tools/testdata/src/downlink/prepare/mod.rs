//! D19 where you live, D20 the company list, and D21 a company typed by
//! hand, from `prepare/` (DR-02 to DR-04), with fixtures pr-01 to pr-19.

pub(crate) mod states;

use serde_json::{json, Value};

use freeorbit_downlink as downlink;

use super::manifest::{fx, Dataset, Fx};
use super::shared::companies::{list_toml, ENTRIES, MOSS};
use super::shared::{long_text, sh_names, SEED};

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
        id: "D19",
        title: "Where you live",
        covers: &["DR-02"],
        starts_from: &[
            "downlink-fresh",
            "downlink-one-sent-gb",
            "downlink-de-by-sent",
            "downlink-lives-ch",
            "downlink-where-mixed-letters",
        ],
        data: countries,
    },
    Dataset {
        id: "D20",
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
        id: "D21",
        title: "A company typed by hand",
        covers: &["DR-04"],
        starts_from: &["downlink-four-not-sent", "downlink-hand-sent"],
        data: typed,
    },
];

/// Every Unicode `White_Space` character (PropList.txt).
pub const WHITE_SPACE: [char; 25] = [
    '\u{9}', '\u{a}', '\u{b}', '\u{c}', '\u{d}', ' ', '\u{85}', '\u{a0}', '\u{1680}', '\u{2000}',
    '\u{2001}', '\u{2002}', '\u{2003}', '\u{2004}', '\u{2005}', '\u{2006}', '\u{2007}', '\u{2008}',
    '\u{2009}', '\u{200a}', '\u{2028}', '\u{2029}', '\u{202f}', '\u{205f}', '\u{3000}',
];

const TYPED: &str = "downlink-four-not-sent";
const FIELDS: [&str; 4] = ["name", "email", "form", "postal"];

/// A name of `chars` code points mixing right-to-left text, emoji, and combining marks.
fn mixed(chars: usize) -> String {
    let unit = "Moss نور ☕ Ku\u{308}hn ";
    unit.chars().cycle().take(chars).collect()
}

/// The stored files of `prepare/`: the two lists and pr-01 to pr-19.
pub fn fixtures() -> Vec<Fx> {
    let blanks: Vec<String> = WHITE_SPACE.iter().map(char::to_string).collect();
    vec![
        fx("pr-01", "D21", "typed", TYPED, "Save", "Nothing is added. A field that is only blank counts as empty")
            .stories(&["DR-04"]).rules(&["R-63"])
            .values(json!({ "fields": FIELDS, "each": blanks, "mix": WHITE_SPACE.iter().collect::<String>() })),
        fx("pr-02", "D21", "typed", TYPED, "Save", "Each is content: not trimmed, not blank, and not a match for Moss & Pike")
            .stories(&["DR-04"]).rules(&["R-63"])
            .values(json!({ "names": ["\u{200b}", "\u{180e}", "Moss & Pike\u{feff}"], "email": MOSS.email })),
        fx("pr-03", "D21", "typed", TYPED, "Save", "Each is refused under the field")
            .stories(&["DR-04"]).rules(&["R-42"])
            .values(json!({ "name": MOSS.name, "emails": ["privacy@", "@mosspike.test", "a@@mosspike.test", "a b@mosspike.test", "privacy@mosspike..test"] })),
        fx("pr-04", "D21", "typed", TYPED, "Save", "All five are accepted")
            .stories(&["DR-04"]).rules(&["R-42"])
            .values(json!({ "name": "Pike Annex", "emails": ["a+tag@sub.mosspike.test", "\"a b\"@mosspike.test", "privacy@[192.0.2.1]", "privacy@bücher.test", "josé@bücher.test"] })),
        fx("pr-05", "D21", "typed", TYPED, "Save", "Each is refused, and Save waits")
            .stories(&["DR-04"]).rules(&["R-43"])
            .values(json!({ "name": "Pike Annex", "forms": ["http://mosspike.test/f", "mosspike.test/f", "javascript:alert(1)", "data:text/html,x", "https:// mosspike.test"] })),
        fx("pr-06", "D21", "typed", TYPED, "Save", "Both are accepted as https")
            .stories(&["DR-04"]).rules(&["R-43"])
            .values(json!({ "name": "Pike Annex", "forms": ["HTTPS://MossPike.TEST/f", "https://bücher.test/privacy"] })),
        fx("pr-07", "D21", "typed", TYPED, "Save", "The 10,000 and 201 names stop at 200, with a message; characters are code points. The 5,000-character address is kept whole, as plain text")
            .stories(&["DR-04"]).rules(&["R-50"])
            .values(json!({
                "name_10000": mixed(10_000), "name_200": mixed(200), "name_201": mixed(201),
                "postal_5000": long_text("SYNTHETIC postal address, 3 Testing Row, Leeds ZZ99 3RM", 5000),
            })),
        fx("pr-08", "D21", "typed", TYPED, "Save", "Each is shown as plain text, and nothing runs")
            .stories(&["DR-04"]).rules(&["R-58"])
            .values(json!({ "names": ["<b>Moss</b> & Pike", "\u{202e}ekiP & ssoM", "[x](javascript:alert(1))"], "sh-names": sh_names(), "email": MOSS.email })),
        fx("pr-09", "D21", "typed", TYPED, "Save", "Each opens the Moss & Pike already on my list")
            .stories(&["DR-04"]).rules(&["R-54", "R-63"])
            .values(json!({ "names": ["MOSS & PIKE", "  Moss & Pike\t", "\u{a0}Moss & Pike\u{3000}"], "email": MOSS.email })),
        fx("pr-10", "D21", "typed", TYPED, "Save", "Moss  & Pike is new. Bücherwurm in NFD uses the list entry and says so. The NFD Kühn Ệlan Ñ opens the first one")
            .stories(&["DR-04"]).rules(&["R-53", "R-54"])
            .values(json!({ "names": ["Moss  & Pike", "Bu\u{308}cherwurm", "Kühn Ệlan Ñ", "Ku\u{308}hn E\u{323}\u{302}lan N\u{303}"], "email": "privacy@kuehn-elan.test" })),
        fx("pr-11", "D21", "typed", TYPED, "Save", "The list entry is used and says so, with the typed privacy@quillon-own.test as its contact")
            .stories(&["DR-04"]).rules(&["R-17"])
            .values(json!({ "name": "quillon bank", "email": "privacy@quillon-own.test" })),
        fx("pr-12", "D21", "typed", TYPED, "Save", "One row at most. After a restart there is a whole row or none")
            .stories(&["DR-04"]).rules(&["R-22"])
            .values(json!({ "name": "Pike Annex", "email": "privacy@pikeannex.test", "steps": ["Press Save twice quickly", "Quit between Save and the row showing, then restart"] })),
        fx("pr-13", "D21", "stored", "downlink-hand-sent", "Edit", "The letter as sent still holds the old value and DLCANARY-D21-1, byte for byte")
            .stories(&["DR-04"]).rules(&["R-34"])
            .values(json!({ "old": "privacy@mosspike.test", "new": "privacy+DLCANARY-D21-2@mosspike.test" })),
        fx("pr-14", "D21", "stored", "downlink-hand-sent", "Remove", "It asks first, naming the request. Afterwards no canary from it is on disk")
            .stories(&["DR-04", "DR-17"]).rules(&["R-08", "R-35"])
            .values(json!({ "canaries": {
                "letter as sent": "DLCANARY-D21-1", "email after pr-13": "DLCANARY-D21-2",
                "form": "https://mosspike.test/DLCANARY-D21-3", "postal": "DLCANARY-D21-4, Leeds ZZ99 4MP",
                "reference": "TEST-DLCANARY-D21-5",
            } })),
        fx("pr-15", "D19", "stored", "downlink-where-mixed-letters", "change where I live", "After each move: sent Bright Kettle keeps UK GDPR, the ICO, and 2026-05-20, and says so; its letter as sent is the same; Larkspur's letter is redrafted; Hollin's keeps my text and canary with a note; in CH unedited unsent letters become kept by hand")
            .stories(&["DR-02"]).rules(&["R-34", "R-64", "R-88"])
            .values(json!({ "moves": [["DE", "DE-BY"], ["NO", null], ["CH", null]], "record": ["law", "regulator", "due", "letter as sent"] })),
        fx("pr-16", "D19", "stored", "downlink-where-mixed-letters", "change where I live", "Bright Kettle never changes; Larkspur is redrafted each time; Hollin keeps my text both times; Use the template then gives the GB template")
            .stories(&["DR-02", "DR-07"]).rules(&["R-64", "R-88"])
            .values(json!({ "moves": [["DE", "DE-BY"], ["GB", null]] })),
        fx("pr-17", "D19", "typed", "downlink-where-mixed-letters", "Save", "Where I live stays GB, never DE without a state. One change, none applied twice")
            .stories(&["DR-02"]).rules(&["R-86"])
            .values(json!({ "steps": ["Pick DE with no state, then quit", "Pick DE-BY and press Save twice"] })),
        fx("pr-18", "D19", "date", "downlink-where-mixed-letters", "correct sent date", "It stays under UK GDPR and the ICO. The due date follows the UK row from 2026-04-18, and the kept letter is unchanged")
            .stories(&["DR-02", "DR-08"]).rules(&["R-34", "R-60"])
            .values(json!({ "move": ["DE", "DE-BY"], "sent": "2026-04-18", "local_times": ["23:30", "00:30"], "due_uk": "2026-05-18" })),
        fx("pr-19", "D19", "stored", "downlink-medium-mix", "change where I live", "Every sent request matches its manifest row from before the move. Unedited letters are redrafted; edited ones keep their text and get the note")
            .stories(&["DR-02"]).rules(&["R-24", "R-64", "R-88"])
            .values(json!({ "profile": "medium", "move": ["NO", null], "edit_every": 2 })),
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
