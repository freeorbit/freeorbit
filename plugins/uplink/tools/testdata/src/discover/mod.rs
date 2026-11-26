//! DS-GM-29, the scan-rules mailbox (GM-13, GM-14, GM-15, GM-32): DS-GM-23 `tiny`
//! with one subscription mail added to S5, plus F1 to F11 and the mail that
//! makes no row, in one Takeout. Mara, seed 20261028, fixed today
//! 2026-11-13 in Australia/Sydney. `small` adds DS-GM-23 `small`'s
//! extras; `large` adds one organization with 20,000 messages to `small`,
//! for progress and pause.
//!
//! DS-GM-23's mail keeps `DLPH-D23-`; DS-GM-29's own carries `DLPH-D29-` (R-GM-101).
//! The manifest gives each row's count, years, kinds, and category, with
//! the markers behind each kind.

pub(crate) mod mail;
pub(crate) mod mbox;
pub(crate) mod states;

use std::collections::{BTreeMap, BTreeSet};

use serde_json::json;

use super::checklist_mailbox::{self as d23, Message, Stamp};
use mbox::Mail;

pub use states::all;
pub(crate) use states::scanned;

pub(crate) const MBOX: &str = "Takeout/Mail/All mail Including Spam and Trash.mbox";
/// The organization `large` adds, with 20,000 messages.
pub const BIG_ORG: &str = "tallyho-rewards.test";
pub const BIG_ORG_MESSAGES: usize = 20_000;

/// DS-GM-29's profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    Tiny,
    /// `tiny` without F12's `orbitfare.test` mail, so F12 is its
    /// `orbitfare.invalid` part alone, to record before the merge (GM-43).
    TinyEarly,
    Small,
    Large,
}

impl Profile {
    pub const EVERY: [Profile; 4] = [
        Profile::Tiny,
        Profile::TinyEarly,
        Profile::Small,
        Profile::Large,
    ];

    pub fn parse(name: &str) -> Option<Self> {
        Self::EVERY.into_iter().find(|p| p.name() == name)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Tiny => "tiny",
            Self::TinyEarly => "tiny-early",
            Self::Small => "small",
            Self::Large => "large",
        }
    }
}

/// DS-GM-23's mail in DS-GM-29: `tiny`, and in `small` and up the extras of DS-GM-23 `small`.
fn d23_mail(profile: Profile, seed: u64) -> Vec<Message> {
    match profile {
        Profile::Tiny | Profile::TinyEarly => d23::messages(d23::Profile::Tiny, seed),
        Profile::Small | Profile::Large => d23::messages(d23::Profile::Small, seed),
    }
}

/// `large`'s 20,000 messages from one organization, with no kind.
pub(crate) fn big_org() -> Vec<Mail> {
    (1..=BIG_ORG_MESSAGES)
        .map(|n| {
            let month = 1 + (n % 12) as u32;
            mbox::from_org(
                "B1",
                n,
                "Tallyho Rewards",
                "points",
                BIG_ORG,
                "Your points update",
                Stamp::new(
                    2016 + (n % 10) as i64,
                    month,
                    1 + (n % 28) as u32,
                    7,
                    0,
                    600,
                ),
                "All Mail,Inbox,Category Updates",
            )
        })
        .collect()
}

/// DS-GM-29's own mail, in mbox order after DS-GM-23's.
pub(crate) fn own_mail(profile: Profile) -> Vec<Mail> {
    let mut out = vec![mail::etsy_subscription()];
    out.extend(
        mail::rows()
            .into_iter()
            .filter(|m| profile != Profile::TinyEarly || m.host != mail::F12_FIRST_HOST),
    );
    out.extend(mail::not_rows());
    if profile == Profile::Large {
        out.extend(big_org());
    }
    out
}

/// The mbox: DS-GM-23's mail, then DS-GM-29's own.
pub fn mbox(profile: Profile, seed: u64) -> Vec<u8> {
    let mut bytes = d23::render(&d23_mail(profile, seed));
    bytes.extend(mbox::render(&own_mail(profile)));
    bytes
}

/// The Takeout's one file. DS-GM-29 carries no contacts or calendars.
pub fn files(profile: Profile, seed: u64) -> Vec<(String, Vec<u8>)> {
    vec![(MBOX.to_owned(), mbox(profile, seed))]
}

/// One message as the manifest counts it.
struct Seen {
    row: String,
    name: String,
    host: String,
    date: Option<Stamp>,
    subject: String,
    list: bool,
    sent: bool,
    marker: String,
}

/// The kind words, as the manifest names the kinds (English only).
const KIND_WORDS: &[(&[&str], &str)] = &[
    (&["sign-up", "signup"], "sign-up"),
    (&["welcome"], "welcome"),
    (&["verify", "verification"], "verify"),
    (&["password", "security"], "password"),
    (&["receipt", "receipts"], "receipt"),
    (&["invoice", "invoices"], "invoice"),
    (&["statement", "statements"], "statement"),
    (&["order", "orders"], "order"),
    (&["shipping", "shipped", "shipment"], "shipping"),
    (&["subscription", "subscribe", "subscribed"], "subscription"),
];

/// The kinds a message shows: subject words, list headers, and mail Mara wrote.
fn kinds_of(seen: &Seen) -> BTreeSet<&'static str> {
    let mut out = BTreeSet::new();
    let lower = seen.subject.to_lowercase();
    let words: BTreeSet<&str> = lower
        .split(|c: char| !(c.is_alphanumeric() || c == '-'))
        .collect();
    for (forms, kind) in KIND_WORDS {
        if forms.iter().any(|form| words.contains(form)) {
            out.insert(*kind);
        }
    }
    if seen.list {
        out.insert("list headers");
    }
    if seen.sent {
        out.insert("you wrote");
    }
    out
}

/// The category the scan's kind rule gives: the first kind that maps, or
/// Unsorted (GM-14.3, D-GM-186).
fn category_by_kind(kinds: &BTreeSet<&str>) -> &'static str {
    let rule: [(&[&str], &str); 4] = [
        (&["statement", "invoice"], "finance"),
        (&["subscription"], "subscriptions"),
        (&["receipt", "order", "shipping"], "shopping"),
        (&["list headers"], "newsletters"),
    ];
    rule.iter()
        .find(|(tokens, _)| tokens.iter().any(|token| kinds.contains(token)))
        .map_or("unsorted", |(_, category)| category)
}

/// The shipped catalog's category for the four real-domain services it
/// names (R-GM-89); every other row takes the kind rule in the app.
fn shipped_category(row: &str) -> Option<&'static str> {
    match row {
        "S1" => Some("subscriptions"),
        "S5" => Some("shopping"),
        "S9" => Some("social"),
        "S10" => Some("work"),
        _ => None,
    }
}

/// The categories in the suggested order (GM-15).
pub const GROUPS: [&str; 9] = [
    "finance",
    "government",
    "health",
    "subscriptions",
    "social",
    "work",
    "shopping",
    "newsletters",
    "unsorted",
];

const F_NAMES: [(&str, &str); 16] = [
    ("F1", "Ledgerline"),
    ("F2", "Parcel Post"),
    ("F3", "Tunebox"),
    ("F4", "The Riverside Gazette"),
    ("F5", "Mixed Signals"),
    ("F6", "Welcomely"),
    ("F7", "Quietco"),
    ("F8", "Harbourview Lettings"),
    ("F9", "Kindred Savings"),
    ("F10", "Chorus"),
    ("F11", "Brightcart"),
    ("F12", "Orbitfare"),
    ("F13", "Harbour Weekly"),
    ("F14", "Harbour Weekly"),
    ("F15", "Pillar Digest"),
    ("F16", "Pillar Supply"),
];

/// Every message that makes a row, with its row id and name.
fn seen(profile: Profile, seed: u64) -> Vec<Seen> {
    let services = d23::services(match profile {
        Profile::Tiny | Profile::TinyEarly => d23::Profile::Tiny,
        _ => d23::Profile::Small,
    });
    let mut out = Vec::new();
    for m in d23_mail(profile, seed) {
        let service = services.iter().find(|s| s.number == m.service);
        let row = if m.service <= 12 {
            format!("S{}", m.service)
        } else {
            format!("X{}", m.service)
        };
        out.push(Seen {
            row,
            name: service.map(|s| s.name.clone()).unwrap_or_default(),
            host: m.host.clone(),
            date: m.date,
            subject: m.subject.clone(),
            list: m
                .headers
                .iter()
                .any(|h| h.starts_with("List-Id") || h.starts_with("List-Unsubscribe")),
            sent: false,
            marker: format!("DLPH-D23-{}-{}", m.service, m.index),
        });
    }
    for m in own_mail(profile) {
        let Some(row) = m.row.clone() else {
            continue;
        };
        let name = match row.as_str() {
            "S5" => "Etsy".to_owned(),
            "B1" => "Tallyho Rewards".to_owned(),
            _ => F_NAMES
                .iter()
                .find(|(id, _)| *id == row)
                .map(|(_, name)| (*name).to_owned())
                .unwrap_or_default(),
        };
        out.push(Seen {
            row,
            name,
            host: m.host.clone(),
            date: m.date,
            subject: m.subject.clone(),
            list: m.list,
            sent: m.sent,
            marker: m.marker(),
        });
    }
    out
}

/// One row of the manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub id: String,
    pub name: String,
    pub domains: BTreeSet<String>,
    pub count: usize,
    pub first_year: Option<i64>,
    pub last_year: Option<i64>,
    /// Each kind and the markers of the messages behind it.
    pub kinds: BTreeMap<&'static str, Vec<String>>,
    /// In the app, against the shipped catalog.
    pub category: &'static str,
    /// Against fixture catalog v1, for the DS-GM-23 rows that have one.
    pub category_v1: Option<&'static str>,
}

/// Every row, in the suggested order: by group, then by count, then by name.
pub fn rows(profile: Profile, seed: u64) -> Vec<Row> {
    let services = d23::services(d23::Profile::Small);
    let mut by_id: BTreeMap<String, Row> = BTreeMap::new();
    for seen in seen(profile, seed) {
        let row = by_id.entry(seen.row.clone()).or_insert_with(|| Row {
            id: seen.row.clone(),
            name: seen.name.clone(),
            domains: BTreeSet::new(),
            count: 0,
            first_year: None,
            last_year: None,
            kinds: BTreeMap::new(),
            category: "unsorted",
            category_v1: None,
        });
        row.domains.insert(seen.host.clone());
        row.count += 1;
        if let Some(date) = seen.date {
            let year = date.sydney_year();
            row.first_year = Some(row.first_year.map_or(year, |y| y.min(year)));
            row.last_year = Some(row.last_year.map_or(year, |y| y.max(year)));
        }
        for kind in kinds_of(&seen) {
            row.kinds.entry(kind).or_default().push(seen.marker.clone());
        }
    }
    let mut rows: Vec<Row> = by_id
        .into_values()
        .map(|mut row| {
            let kinds: BTreeSet<&str> = row.kinds.keys().copied().collect();
            row.category = shipped_category(&row.id).unwrap_or_else(|| category_by_kind(&kinds));
            let number = row.id[1..].parse::<u32>().ok();
            row.category_v1 = number
                .filter(|_| !row.id.starts_with('F') && !row.id.starts_with('B'))
                .and_then(|n| services.iter().find(|s| s.number == n))
                .map(|s| s.category);
            row
        })
        .collect();
    let group = |row: &Row| GROUPS.iter().position(|g| *g == row.category);
    rows.sort_by(|a, b| {
        group(a)
            .cmp(&group(b))
            .then(b.count.cmp(&a.count))
            .then(a.name.cmp(&b.name))
    });
    rows
}

/// The ground-truth manifest. It names domains, never an address,
/// subject, body, or canary.
pub fn manifest_json(profile: Profile, seed: u64) -> String {
    let rows: Vec<_> = rows(profile, seed)
        .into_iter()
        .map(|row| {
            let row_by = if row.kinds.keys().any(|k| *k != "you wrote") {
                "kind"
            } else if row.kinds.contains_key("you wrote") {
                "you wrote"
            } else {
                "repetition"
            };
            json!({
                "id": row.id,
                "name": row.name,
                "domains": row.domains,
                "messages": row.count,
                "first_year": row.first_year,
                "last_year": row.last_year,
                "kinds": row.kinds,
                "category": row.category,
                "category_v1": row.category_v1,
                "row_by": row_by,
            })
        })
        .collect();
    let messages = d23_mail(profile, seed).len() + own_mail(profile).len();
    let value = json!({
        "dataset": "DS-GM-29",
        "seed": seed,
        "profile": profile.name(),
        "today": super::assess::TODAY,
        "time_zone": "Australia/Sydney",
        "persona": "Mara Lindqvist",
        "catalog": "shipped in the app; fixture v1 and v2 in unit runs",
        "messages": messages,
        "rows": rows.len(),
        "suggested_order": rows,
        "not_rows": [
            { "who": "Ada Brennan", "domain": "example.com", "messages": 1, "why": "personal mailbox host, no kind" },
            { "who": "Zoë, written to by Mara", "domain": "example.org", "messages": 3, "why": "personal mailbox host" },
            { "who": "Moonbeam", "domain": "example.net", "messages": 1, "why": "personal mailbox host" },
            { "who": "Mara to herself", "domain": "gmail.test", "messages": 1, "why": "her own address" },
            { "who": "the platforms behind F2 and F4", "domain": "sendgrid.net, blastmail.test", "messages": 0, "why": "a platform is not a row" },
        ],
    });
    let mut text = serde_json::to_string_pretty(&value).unwrap_or_default();
    text.push('\n');
    text
}

#[cfg(test)]
mod tests;
