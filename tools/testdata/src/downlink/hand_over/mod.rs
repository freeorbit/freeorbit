//! D22, the Uplink payloads, from `hand-over/` (DR-05), with fixtures
//! ho-01 to ho-21. No dataset seeds an Uplink store (R-30): a payload is a
//! list of services, delivered as if Uplink had approved it, and every field
//! beyond name and domains carries a `DLCANARY-D22-` canary (R-31).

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

/// The company `d31-skip-hand` removes: email and form on two domains, one a subdomain.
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
    id: "D22",
    title: "Uplink payloads",
    covers: &["DR-05"],
    starts_from: &[
        "downlink-four-not-sent",
        "downlink-handover-once",
        "downlink-handover-removed",
        "downlink-handover-no-uplink",
    ],
    data: d22,
}];

fn one(day: &str, services: &[(&str, &[&str])]) -> Value {
    payload(day, services.iter().map(|(n, d)| service(n, d)).collect())
}

/// The 400 services of ho-04, with one long name and one of 50 domains.
fn four_hundred() -> Value {
    let mut services: Vec<Value> = (1..=400)
        .map(|n| {
            service(
                &format!("Service {n:03}"),
                &[&format!("service{n:03}.test")],
            )
        })
        .collect();
    let long: String = "Fennimore Long Name ☕ نور "
        .chars()
        .cycle()
        .take(5000)
        .collect();
    services[10] = service(&long, &["longname.test"]);
    let domains: Vec<String> = (1..=50)
        .map(|n| {
            if n == 21 {
                "tamarind.test".into()
            } else {
                format!("d{n:02}.manydomains.test")
            }
        })
        .collect();
    services[20] = json!({ "name": ["Many Domains"], "domains": domains });
    payload(P1_DAY, services)
}

/// ho-01 to ho-21. P1 and P2 are their own files.
pub fn fixtures() -> Vec<Fx> {
    let four = "downlink-four-not-sent";
    let gb = "downlink-lives-gb";
    let removed = "downlink-handover-removed";
    let once = "downlink-handover-once";
    let mut p2_studio = p2();
    if let Some(services) = p2_studio["services"].as_array_mut() {
        services.push(service("Fennimore Studio", &["play.fennimore.test"]));
    }
    vec![
        fx("ho-01", "D22", "stored", four, "hand-over", "After receipt, no canary is in stored data, logs, or temp files")
            .stories(&["DR-05"]).rules(&["R-08", "R-31"]).values(json!({ "payload": p1() })),
        fx("ho-02", "D22", "stored", four, "hand-over", "Nothing is added and the journey is unchanged")
            .stories(&["DR-05"]).rules(&["R-66"]).values(json!({ "payload": payload(P1_DAY, Vec::new()) })),
        fx("ho-03", "D22", "stored", four, "hand-over", "The nameless service is skipped; blank, URL, IP, and address-like domains dropped; netflix.com. becomes netflix.com, kept once; services left with no domain added by name only")
            .stories(&["DR-05"]).rules(&["R-66"])
            .values(json!({ "payload": payload(P1_DAY, vec![
                json!({ "domains": ["nameless.test"] }),
                json!({ "name": ["No Domains Ltd"] }),
                service("Blank Domain", &[" "]),
                service("Url Domain", &["https://netflix.com/account"]),
                service("Ip Domain", &["192.0.2.7"]),
                service("Netflix", &["netflix.com.", "netflix.com"]),
                service("Address Domain", &["privacy@netflix.com"]),
            ]) })),
        fx("ho-04", "D22", "stored", "downlink-large-mix", "hand-over", "All arrive. The long name is kept whole, as plain text. The 50-domain service keeps 20 domains, matches no Tamarind, and arrives with no contact")
            .stories(&["DR-05"]).rules(&["R-24", "R-50", "R-87"]).values(json!({ "payload": four_hundred() })),
        fx("ho-05", "D22", "stored", four, "hand-over", "Each is shown as plain text, and nothing runs")
            .stories(&["DR-05"]).rules(&["R-58"])
            .values(json!({ "payload": one(P1_DAY, &[
                ("Bu\u{308}cher Nook", &["nook.test"]), ("\u{202e}ekiP & ssoM", &["rtl.test"]),
                ("Kettle ☕ Club", &["club.test"]), ("<img src=x>", &["markup.test"]),
            ]) })),
        fx("ho-06", "D22", "stored", "downlink-large-mix", "hand-over", "After a restart nothing from it has landed. Delivered again, all 400 land")
            .stories(&["DR-05"]).rules(&["R-22"])
            .values(json!({ "payload": "ho-04's 400 services", "steps": ["Quit after 200 services", "Restart", "Deliver again"] })),
        fx("ho-07", "D22", "stored", gb, "hand-over", "The trailing dot is removed, so all three match Bright Kettle as one company")
            .stories(&["DR-05"]).rules(&["R-44"])
            .values(json!({ "payload": one(P1_DAY, &[("BK One", &["mail.brightkettle.test"]), ("BK Two", &["BrightKettle.TEST"]), ("BK Three", &["brightkettle.test."])]) })),
        fx("ho-08", "D22", "stored", gb, "hand-over", "Each matches Bücherwurm")
            .stories(&["DR-05"]).rules(&["R-44", "R-53"])
            .values(json!({ "payload": one(P1_DAY, &[("Wurm One", &["bücher.test"]), ("Wurm Two", &["XN--BCHER-KVA.TEST"]), ("Wurm Three", &["bu\u{308}cher.test"])]) })),
        fx("ho-09", "D22", "stored", gb, "hand-over", "The first three match nothing. news.bbc.co.uk matches BBC")
            .stories(&["DR-05"]).rules(&["R-45", "R-51", "R-52"])
            .values(json!({ "payload": one(P1_DAY, &[("Alder Pages", &["a.github.io"]), ("Hub Pages", &["github.io"]), ("Couk", &["co.uk"]), ("BBC News", &["news.bbc.co.uk"])]) })),
        fx("ho-10", "D22", "stored", gb, "hand-over", "The first two match Quillon Bank by name. The double space does not")
            .stories(&["DR-05"]).rules(&["R-54", "R-63"])
            .values(json!({ "payload": one(P1_DAY, &[("quillon bank", &["qb-one.test"]), ("QUILLON BANK\u{a0}", &["qb-two.test"]), ("Quillon  Bank", &["qb-three.test"])]) })),
        fx("ho-11", "D22", "stored", gb, "hand-over", "It matches Fjordlys, not Netflix")
            .stories(&["DR-05"]).values(json!({ "payload": one(P1_DAY, &[("Netflix", &["fjordlys.test"])]) })),
        fx("ho-12", "D22", "stored", gb, "hand-over", "It matches Quillon Bank, its first domain that matches")
            .stories(&["DR-05"]).values(json!({ "payload": one(P1_DAY, &[("Two Banks", &["quillon.test", "tamarind.test"])]) })),
        fx("ho-13", "D22", "stored", gb, "hand-over", "One company, named Bright Kettle, the first service")
            .stories(&["DR-05"]).values(json!({ "payload": one(P1_DAY, &[("Bright Kettle", &["brightkettle.test"]), ("BK Mail", &["brightkettle.test"])]) })),
        fx("ho-14", "D22", "stored", four, "hand-over", "The same count as a single delivery")
            .stories(&["DR-05"]).rules(&["R-65"]).values(json!({ "payload": "p1.json", "deliveries": 2, "within_ms": 1000 })),
        fx("ho-15", "D22", "stored", removed, "hand-over", "Not added back. Only fennimore.test is on the skip list, and no other trace of Fennimore Games is on disk")
            .stories(&["DR-05", "DR-17"]).rules(&["R-35", "R-65"]).values(json!({ "payload": p2() })),
        fx("ho-16", "D22", "date", once, "hand-over", "The new services show as from Uplink on 2026-05-21")
            .stories(&["DR-05"]).rules(&["R-60"]).values(json!({ "payload": p2(), "local": "2026-05-21T00:30", "utc_date": "2026-05-20" })),
        fx("ho-17", "D22", "stored", removed, "hand-over", "One Fennimore Games row")
            .stories(&["DR-05"]).rules(&["R-65"])
            .values(json!({ "steps": ["Add Fennimore Games by hand with privacy@fennimore.test", "Deliver P2"], "payload": p2() })),
        fx("ho-18", "D22", "stored", removed, "hand-over", "The skip list is empty, and Fennimore Games comes back")
            .stories(&["DR-05", "DR-17"]).rules(&["R-35", "R-65"])
            .values(json!({ "steps": ["Remove everything (APP-08)", "Deliver P2"], "payload": p2() })),
        fx("ho-19", "D22", "stored", removed, "hand-over", "Skipped by registered domain; the same name on a new domain is added, since the skip list holds its domain")
            .stories(&["DR-05"]).rules(&["R-65"]).values(json!({ "payload": p2_studio })),
        fx("ho-20", "D22", "stored", once, "hand-over", "Not added back; only Larkspur's registered domain is on the skip list")
            .stories(&["DR-05", "DR-17"]).rules(&["R-65", "R-91"])
            .values(json!({ "steps": ["Remove Larkspur Rail", "Deliver P2"], "payload": p2() })),
        fx("ho-21", "D22", "stored", removed, "hand-over", "Skipped by that domain")
            .stories(&["DR-05", "DR-17"]).rules(&["R-65", "R-91"])
            .values(json!({
                "company": { "name": SKIP_HAND.0, "email": SKIP_HAND.1, "form": SKIP_HAND.2 },
                "steps": ["Add the company by hand", "Remove it", "Deliver the payload"],
                "payload": one(P2_DAY, &[("Pike Requests", &["pike-requests.test"])]),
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
