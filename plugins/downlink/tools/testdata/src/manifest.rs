//! The shapes each flow area hands the fixture writer: a dataset, whose
//! manifest lists each persona, company, request, date, and story it covers,
//! read back from the states it starts from; and an edge-case
//! fixture, with the values it varies and what a passing run shows.

use serde_json::{json, Value};

use freeorbit_downlink as downlink;

use super::shared::{day, DOWNLINK, SEED, TIME_ZONE, TODAY};

/// One `### D<n>.` dataset of a flow area's `data.md`.
pub struct Dataset {
    pub id: &'static str,
    pub title: &'static str,
    pub covers: &'static [&'static str],
    pub starts_from: &'static [&'static str],
    /// What the dataset adds beyond its states: tables, payloads, readings.
    pub data: fn() -> Value,
}

/// One edge-case fixture row.
pub struct Fx {
    pub id: &'static str,
    pub dataset: &'static str,
    /// `typed`, `stored`, `date`, or `unit`, as the Reach column says.
    pub reach: &'static str,
    /// The state it is reached from, empty for `unit`.
    pub state: &'static str,
    pub action: &'static str,
    pub stories: &'static [&'static str],
    pub rules: &'static [&'static str],
    pub values: Value,
    pub expect: &'static str,
}

/// A fixture with no rules and no values yet; the builder fills them in.
pub const fn fx(
    id: &'static str,
    dataset: &'static str,
    reach: &'static str,
    state: &'static str,
    action: &'static str,
    expect: &'static str,
) -> Fx {
    Fx {
        id,
        dataset,
        reach,
        state,
        action,
        stories: &[],
        rules: &[],
        values: Value::Null,
        expect,
    }
}

impl Fx {
    pub fn stories(mut self, stories: &'static [&'static str]) -> Self {
        self.stories = stories;
        self
    }

    pub fn rules(mut self, rules: &'static [&'static str]) -> Self {
        self.rules = rules;
        self
    }

    pub fn values(mut self, values: Value) -> Self {
        self.values = values;
        self
    }

    /// The fixture's file text.
    pub fn json(&self) -> String {
        pretty(&json!({
            "fixture": self.id,
            "dataset": self.dataset,
            "reach": self.reach,
            "state": self.state,
            "action": self.action,
            "stories": self.stories,
            "rules": self.rules,
            "today": TODAY,
            "time_zone": TIME_ZONE,
            "values": self.values,
            "expect": self.expect,
        }))
    }
}

pub use freeorbit_testdata_base::pretty_json as pretty;

/// The size profiles a dataset may start from, which `generate` writes.
const PROFILE_STATES: [(&str, &str); 3] = [
    ("downlink-small-mix", "small"),
    ("downlink-medium-mix", "medium"),
    ("downlink-large-mix", "large"),
];

/// The states with the model on, and the state each adds it to.
const STAND_IN_BASES: [(&str, &str); 3] = [
    ("downlink-ai-on-local", "downlink-gb-in-flight"),
    ("downlink-ai-on-cloud", "downlink-gb-in-flight"),
    ("downlink-ai-on-drafted", "downlink-ask-four-drafted"),
];

/// What a built state holds: where I live, each company, and each request
/// with its dates, due date, status, and history, read through the plugin.
pub fn dump_state(name: &str) -> Value {
    if let Some((_, profile)) = PROFILE_STATES.iter().find(|(state, _)| *state == name) {
        return json!({ "profile": profile, "manifest": format!("generate downlink {profile}") });
    }
    // A state with the model on starts the stand-in, which writing files must not.
    if let Some(base) = STAND_IN_BASES.iter().find(|(state, _)| *state == name) {
        return json!({ "as": base.1, "plus": "the assistant on, played by the stand-in model" });
    }
    let Some(scenario) = crate::testkit::find(name) else {
        return json!({ "not_built": "the plugin has no call for this state yet (38h)" });
    };
    let (_dir, core) = match built(scenario) {
        Ok(built) => built,
        Err(err) => return json!({ "not_built": err }),
    };
    read_state(&core).unwrap_or_else(|err| json!({ "not_read": err }))
}

/// A scenario built in a folder of its own.
#[cfg(not(any(test, feature = "scenario-cache")))]
fn built(scenario: crate::Scenario) -> Result<(tempfile::TempDir, freeorbit_core::Core), String> {
    let dir = tempfile::tempdir().map_err(|err| err.to_string())?;
    let core = crate::testkit::open(dir.path()).map_err(|err| err.to_string())?;
    (scenario.build)(&core).map_err(|err| err.to_string())?;
    Ok((dir, core))
}

/// In tests, here or in the tool's, from the run's scenario cache, as the other
/// tests build it (37i).
#[cfg(any(test, feature = "scenario-cache"))]
fn built(scenario: crate::Scenario) -> Result<(tempfile::TempDir, freeorbit_core::Core), String> {
    Ok(crate::testkit::build(scenario.name))
}

fn read_state(core: &freeorbit_core::Core) -> Result<Value, String> {
    let ctx = core.context(DOWNLINK).map_err(|e| e.to_string())?;
    let today = day(TODAY);
    let lives = downlink::residence(&ctx).map_err(|e| e.to_string())?;
    let mine = downlink::my_companies(&ctx).map_err(|e| e.to_string())?;
    let rows = downlink::requests(&ctx, today).map_err(|e| e.to_string())?;
    // On top of a size profile, the profile's own rows are in its manifest; only the named ones are listed here.
    let big = mine.len() > 30;
    let named = |name: &str| {
        !big || super::shared::companies::ENTRIES
            .iter()
            .any(|e| e.name == name)
            || name == super::shared::companies::MOSS.name
    };
    let mut requests = Vec::new();
    for row in rows
        .iter()
        .filter(|row| row.request.is_some() && named(&row.company.name))
    {
        let id = row.request.unwrap_or_default();
        let view = downlink::request(&ctx, id, today).map_err(|e| e.to_string())?;
        requests.push(json!({
            "company": row.company.name,
            "rights": row.rights.iter().map(|r| r.as_str()).collect::<Vec<_>>(),
            "law": view.law,
            "by_hand": row.by_hand,
            "sent_on": row.sent_on.map(|d| d.to_string()),
            "sent_by": view.sent_by.map(|b| format!("{b:?}").to_lowercase()),
            "received_on": view.received_on.map(|d| d.to_string()),
            "due": row.due.map(|d| d.to_string()),
            "status": format!("{:?}", row.status),
            "late_days": row.late_days,
            "check_on": row.check_on.map(|d| d.to_string()),
            "letter_chars": view.letter.chars().count(),
            "edited": view.edited,
            "events": view.events.iter().map(|e| json!({
                "kind": format!("{:?}", e.kind), "on": e.on.to_string(),
                "note": e.note, "value": e.value,
            })).collect::<Vec<_>>(),
        }));
    }
    Ok(json!({
        "lives": lives.map(|l| json!({ "country": l.country, "state": l.state })),
        "counts": { "companies": mine.len(), "requests": rows.iter().filter(|r| r.request.is_some()).count() },
        "companies": mine.iter().filter(|c| named(&c.name)).map(|c| json!({
            "name": c.name, "email": c.contact.email, "form": c.contact.form,
            "postal": c.contact.postal, "origin": format!("{:?}", c.origin).to_lowercase(),
            "domains": c.domains,
        })).collect::<Vec<_>>(),
        "requests": requests,
    }))
}

impl Dataset {
    /// The dataset's manifest file text.
    pub fn manifest(&self) -> String {
        let states: serde_json::Map<String, Value> = self
            .starts_from
            .iter()
            .map(|name| ((*name).to_owned(), dump_state(name)))
            .collect();
        pretty(&json!({
            "dataset": self.id,
            "title": self.title,
            "covers": self.covers,
            "seed": SEED,
            "today": TODAY,
            "time_zone": TIME_ZONE,
            "data": (self.data)(),
            "starts_from": states,
        }))
    }

    /// The manifest's file name. It keeps the dataset's old short name, such
    /// as `d17-manifest.json` for DS-DR-17, so the committed fixtures and the
    /// spec's Reach lines keep theirs.
    pub fn file_name(&self) -> String {
        let short = self
            .id
            .strip_prefix("DS-DR-")
            .map_or_else(|| self.id.to_lowercase(), |n| format!("d{n}"));
        format!("{short}-manifest.json")
    }
}
