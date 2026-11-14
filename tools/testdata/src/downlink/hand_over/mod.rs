//! DS-DR-22, the Uplink payloads, from `hand-over/` (DR-05), with fixtures
//! ho-06, ho-14, ho-15, and ho-17. No dataset seeds an Uplink store (R-DR-30): a payload is a
//! list of services, delivered as if Uplink had approved it, and every field
//! beyond name and domains carries a `DLCANARY-D22-` canary (R-DR-31).

pub(crate) mod states;

use std::collections::BTreeMap;

use freeorbit_plugin_api::HandoverFields;
use serde_json::{json, Value};

use super::manifest::{fx, Dataset, Fx};

pub(crate) use states::all;

/// P1's day, and P2's.
pub const P1_DAY: &str = "2026-05-14";
pub const P2_DAY: &str = "2026-05-21";

/// The services of P1: name and domains.
pub const P1: [(&str, &[&str]); 8] = [
    ("Netflix", &["netflix.com", "help.netflix.com"]),
    ("Bright Kettle Mail", &["mail.brightkettle.test"]),
    ("Buecher", &["XN--BCHER-KVA.TEST"]),
    ("Larkspur", &["larkspurrail.test"]),
    ("Fennimore Games", &["fennimore.test"]),
    ("quillon bank", &["quillonbank-mail.test"]),
    ("Alder Pages", &["a.github.io"]),
    ("Moss & Pike", &["mosspike.test"]),
];

/// What P2 adds to P1.
pub const P2_ADDS: [(&str, &[&str]); 2] = [
    ("Fjordlys", &["fjordlys.test"]),
    ("Pellucid Notes", &["pellucid.test"]),
];

/// A company typed by hand that ho-15 removes: email and form on two domains, one a subdomain.
pub const SKIP_HAND: (&str, &str, &str) = (
    "Pike Forms Ltd",
    "privacy@pikeforms.test",
    "https://forms.pike-requests.test/r",
);

fn service(name: &str, domains: &[&str]) -> Value {
    json!({ "name": [name], "domains": domains })
}

/// A service with each field Uplink must not send, each holding a canary.
fn with_extras(name: &str, domains: &[&str], n: usize) -> Value {
    let mut one = service(name, domains);
    for (k, field) in ["mail", "status", "guide", "address", "token"]
        .iter()
        .enumerate()
    {
        one[field] = json!([format!("DLCANARY-D22-{}", n * 5 + k + 1)]);
    }
    one
}

/// A payload of services as the stand-in delivers it.
pub fn payload(day: &str, services: Vec<Value>) -> Value {
    json!({ "kind": "services", "from": "uplink", "day": day, "services": services })
}

/// P1, its services carrying the extra fields.
pub fn p1() -> Value {
    let services = P1
        .iter()
        .enumerate()
        .map(|(n, (name, domains))| with_extras(name, domains, n))
        .collect();
    payload(P1_DAY, services)
}

/// P2: P1 and Fjordlys and Pellucid Notes, on 2026-05-21.
pub fn p2() -> Value {
    let mut services: Vec<Value> = P1.iter().map(|(n, d)| service(n, d)).collect();
    services.extend(P2_ADDS.iter().map(|(n, d)| service(n, d)));
    payload(P2_DAY, services)
}

/// A payload's services as the hand-over gives them to Downlink.
pub fn items(payload: &Value) -> Vec<HandoverFields> {
    payload["services"]
        .as_array()
        .map(|services| {
            services
                .iter()
                .filter_map(Value::as_object)
                .map(|fields| {
                    fields
                        .iter()
                        .map(|(key, values)| {
                            let values = values
                                .as_array()
                                .map(|v| {
                                    v.iter()
                                        .filter_map(|s| s.as_str().map(str::to_owned))
                                        .collect()
                                })
                                .unwrap_or_default();
                            (key.clone(), values)
                        })
                        .collect::<BTreeMap<_, _>>()
                })
                .collect()
        })
        .unwrap_or_default()
}

fn d22() -> Value {
    json!({ "p1": p1(), "p2": p2(), "medium": "generate downlink medium writes a payload of 40", "large": "generate downlink large writes a payload of 400" })
}

pub const DATASETS: [Dataset; 1] = [Dataset {
    id: "DS-DR-22",
    title: "Uplink payloads",
    covers: &["DR-05"],
    starts_from: &[
        "downlink-four-not-sent",
        "downlink-handover-once",
        "downlink-handover-removed",
        "downlink-handover-no-uplink",
        "downlink-lives-gb",
        "downlink-large-mix",
    ],
    data: d22,
}];

/// ho-06, ho-14, ho-15, and ho-17. The one-input cases are the
/// `uplink-payload`, `uplink-service-name`, `uplink-domains`,
/// `uplink-service`, and `domain` input classes, tested where each rule lives.
pub fn fixtures() -> Vec<Fx> {
    let removed = "downlink-handover-removed";
    let once = "downlink-handover-once";
    vec![
        fx("ho-06", "DS-DR-22", "stored", "downlink-large-mix", "hand-over", "After a restart nothing from it has landed. Delivered again, all 400 land once")
            .stories(&["DR-05"]).rules(&["R-DR-22"])
            .values(json!({ "payload": "generate downlink large writes a payload of 400", "quit": ["after the first service", "before the last"], "steps": ["Quit while receiving", "Restart", "Deliver again"] })),
        fx("ho-14", "DS-DR-22", "date", once, "hand-over", "A repeat adds nothing. P2 adds only its two new services, marked 2026-05-21 at both times")
            .stories(&["DR-05"]).rules(&["R-DR-60", "R-DR-65"])
            .values(json!({
                "again": [{ "payload": "d22-p1.json", "within_ms": 1000 }, { "payload": "d22-p1.json", "after": "restart" }],
                "then": { "payload": p2(), "local": ["2026-05-21T23:30", "2026-05-21T00:30"] },
            })),
        fx("ho-15", "DS-DR-22", "stored", once, "remove, then hand-over", "Skipped when its domain, a subdomain, or its folded name matches the removed company; only the R-DR-91 entry is on the skip list; the R-DR-35 scan finds nothing else of it")
            .stories(&["DR-05", "DR-17"]).rules(&["R-DR-35", "R-DR-65", "R-DR-91", "R-DR-92"])
            .values(json!({
                "pairwise": true,
                "origin": [
                    { "from": "Uplink", "company": "Fennimore Games" },
                    { "from": "the list", "company": "Larkspur Rail" },
                    { "from": "typed", "company": { "name": SKIP_HAND.0, "email": SKIP_HAND.1, "form": SKIP_HAND.2 } },
                    { "from": "typed", "company": { "name": "Hollowmere Books", "postal": "1 Test Lane, Leeds ZZ99 1TL" } },
                ],
                "later": ["one of its registered domains", "a subdomain, such as play.fennimore.test", "its name on a new domain", "its name with no domain"],
                "payload": p2(),
            })),
        fx("ho-17", "DS-DR-22", "stored", removed, "hand-over", "Added again: one Fennimore Games row. Remove everything: the skip list is empty, and P2 brings Fennimore Games back")
            .stories(&["DR-05", "DR-17"]).rules(&["R-DR-65", "R-DR-91"])
            .values(json!({
                "between": ["Add Fennimore Games by hand from the list", "Remove everything (APP-08)"],
                "payload": p2(),
            })),
    ]
}

/// The payload files: P1 and P2.
pub fn payload_files() -> Vec<(String, Vec<u8>)> {
    vec![
        (
            "d22-p1.json".into(),
            super::manifest::pretty(&p1()).into_bytes(),
        ),
        (
            "d22-p2.json".into(),
            super::manifest::pretty(&p2()).into_bytes(),
        ),
    ]
}

#[cfg(test)]
mod tests;
