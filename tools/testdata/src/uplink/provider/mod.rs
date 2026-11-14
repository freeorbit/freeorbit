//! DS-GM-30, the provider lists (GM-03, GM-04), and DS-GM-31, the new addresses
//! (GM-06, GM-24), from `provider/`. The app reads the shipped list (R-GM-110);
//! fixture lists v1 (P1 to P4) and v2 (P5 added) serve unit runs only, each
//! provider's privacy text holding its `DLPH-D30-` marker (R-GM-107). The
//! states that need a provider name it and its write flag, and the build
//! fails when the shipped list lacks one (R-GM-109, R-GM-155).

pub(crate) mod states;

use serde_json::json;

use freeorbit_uplink::{parse_providers, MailCopy, ProviderCatalog};

const SHIPPED: &str = include_str!("../../../../../plugins/uplink/data/providers.toml");

pub(crate) use states::all;
#[cfg(test)]
pub(crate) use states::NAMES;

/// The fixture lists' own date, never the fixed today (R-GM-112).
pub const SNAPSHOT: &str = "2026-10-01";

/// P3's privacy text: exactly 400 characters, marker included.
fn long_privacy() -> String {
    let head = "Ñandú Mail is an invented provider with servers in an invented country. ";
    let tail = " DLPH-D30-P3";
    let filler = "It keeps mail at rest, reads none of it for ads, and says so plainly. ";
    let mut text = head.to_owned();
    while text.chars().count() + filler.chars().count() + tail.chars().count() <= 400 {
        text.push_str(filler);
    }
    let pad = 400 - text.chars().count() - tail.chars().count();
    text.push_str(&".".repeat(pad));
    text.push_str(tail);
    text
}

/// One fixture provider's TOML, P1 to P5 of `provider/data.md`.
fn provider(n: usize) -> String {
    let (id, name, host, price, domain, encryption, writes, privacy) = match n {
        1 => (
            "lanternmail",
            "Lanternmail",
            "lanternmail",
            "Free tier. A custom domain needs a paid plan.",
            "Paid only",
            "At rest",
            true,
            "Invented company. No ads. DLPH-D30-P1".to_owned(),
        ),
        2 => (
            "quillbox",
            "Quillbox",
            "quillbox",
            "No free tier.",
            "Included",
            "End-to-end",
            false,
            "Invented company. No ads. DLPH-D30-P2".to_owned(),
        ),
        3 => (
            "nandu-mail",
            "Ñandú Mail",
            "nandu-mail",
            "Free tier. A custom domain and encryption need a paid plan.",
            "Paid only",
            "Paid only",
            true,
            long_privacy(),
        ),
        4 => (
            "harbor-post",
            "Harbor Post",
            "harbor-post",
            "Free tier.",
            "Not offered",
            "At rest",
            false,
            "Invented company. No ads. DLPH-D30-P4".to_owned(),
        ),
        _ => (
            "sparrowpost",
            "Sparrowpost",
            "sparrowpost",
            "Free tier.",
            "Included",
            "End-to-end",
            true,
            "Invented company. No ads. DLPH-D30-P5".to_owned(),
        ),
    };
    let copy = if writes {
        format!("mail_copy = \"imap\"\nimap_host = \"imap.{host}.test\"\nsmtp_host = \"smtp.{host}.test\"\n")
    } else {
        "mail_copy = \"import\"\n".to_owned()
    };
    format!(
        "[[provider]]\nid = \"{id}\"\nname = \"{name}\"\nchosen_for = \"Fixture provider P{n}\"\n\
         privacy = \"{privacy}\"\nprice = \"{price}\"\ndomain = \"{domain}\"\nencryption = \"{encryption}\"\n\
         storage = \"Invented\"\nsite_name = \"{name}\"\nsignup = \"https://signup.{host}.invalid/\"\n\
         example = \"name@{host}.test\"\nsignup_note = \"{name} may ask for a recovery address.\"\n{copy}\
         mail_import = \"https://import.{host}.invalid/mail\"\ncontacts_import = \"https://import.{host}.invalid/contacts\"\n\
         calendar_import = \"https://import.{host}.invalid/calendar\"\n"
    )
}

/// Fixture list v1 (P1 to P4), v2 (P5 added), or v3 (v2 without P4, for a
/// dropped pick, R-GM-233), in the shipped file's shape.
pub fn list_toml(version: u8) -> String {
    let count = if version >= 2 { 5 } else { 4 };
    let mut text = format!(
        "# DS-GM-30 fixture provider list v{version}, for unit runs only (R-GM-110).\n\
         snapshot = \"{SNAPSHOT}\"\nnote = \"Check prices on the provider's own site.\"\n"
    );
    for n in (1..=count).filter(|n| version < 3 || *n != 4) {
        text.push('\n');
        text.push_str(&provider(n));
    }
    text
}

/// A fixture list, parsed as the plugin parses the shipped one.
pub fn list(version: u8) -> ProviderCatalog {
    parse_providers(&list_toml(version)).expect("the DS-GM-30 fixture lists parse")
}

/// The shipped providers each state needs, with the write flag each must
/// have (R-GM-109, R-GM-155): true when the app copies mail over IMAP.
pub const NEEDED: [(&str, bool); 5] = [
    ("fastmail", true),
    ("zoho", true),
    ("mailfence", true),
    ("proton", false),
    ("tuta", false),
];

/// What the shipped list lacks of `NEEDED`, and any provider missing one of
/// its five facts (D-GM-096). Empty when the list serves every state.
pub fn shipped_list_gaps() -> Vec<String> {
    let shipped = shipped();
    let mut gaps = Vec::new();
    for (id, writes) in NEEDED {
        match shipped.providers.iter().find(|p| p.id == id) {
            None => gaps.push(format!("{id} is missing")),
            Some(p) if (p.mail_copy == MailCopy::Imap) != writes => {
                gaps.push(format!("{id}'s write flag is not {writes}"))
            }
            Some(_) => {}
        }
    }
    for p in &shipped.providers {
        let facts = [&p.privacy, &p.price, &p.domain, &p.encryption, &p.storage];
        if facts.iter().any(|fact| fact.trim().is_empty()) {
            gaps.push(format!("{} lacks one of its five facts", p.id));
        }
    }
    gaps
}

/// The shipped provider list, read from the plugin's own file, never written.
pub fn shipped() -> ProviderCatalog {
    parse_providers(SHIPPED).expect("the shipped provider list parses")
}

/// DS-GM-31's typed addresses (`provider/data.md`), each with whether it is
/// accepted. Its refused and trimmed values are the `new-address` classes.
pub const D31: [(&str, bool); 3] = [
    ("mara.lindqvist@newmail.example.net", true),
    ("tomas@okafor.example.org", true),
    ("ines.varga@newmail.example.net", true),
];

/// How `newaddr-replace` types the second address: with edge blanks.
pub fn replacement_typed() -> String {
    format!("  {REPLACEMENT}\t")
}

/// The address `newaddr-replace` accepts after Mara's.
pub const REPLACEMENT: &str = "mara.l@newmail.example.net";

/// DS-GM-30's and DS-GM-31's manifest: the lists' providers and five facts, the
/// states' needs, and DS-GM-31's table. It names no person.
pub fn manifest_json() -> String {
    let rows = |version: u8| {
        list(version)
            .providers
            .iter()
            .map(|p| {
                json!({
                    "id": p.id, "name": p.name, "price": p.price, "domain": p.domain,
                    "encryption": p.encryption, "storage": p.storage,
                    "writes": p.mail_copy == MailCopy::Imap,
                    "privacy_chars": p.privacy.chars().count(),
                })
            })
            .collect::<Vec<_>>()
    };
    let value = json!({
        "dataset": "DS-GM-30, DS-GM-31",
        "seed": crate::DEFAULT_SEED,
        "snapshot": SNAPSHOT,
        "v1": rows(1),
        "v2": rows(2),
        "shipped_needs": NEEDED.iter().map(|(id, writes)| json!({ "id": id, "writes": writes })).collect::<Vec<_>>(),
        "d31": D31.iter().map(|(typed, ok)| json!({ "typed": typed, "accepted": ok })).collect::<Vec<_>>(),
        "replacement": REPLACEMENT,
    });
    let mut text = serde_json::to_string_pretty(&value).unwrap_or_default();
    text.push('\n');
    text
}

/// The stored files of `provider/`: the two fixture lists, the manifest,
/// and `newaddr-replace`'s steps.
pub(crate) fn fixture_files() -> Vec<(&'static str, Vec<u8>)> {
    let replace = json!({
        "fixture": "newaddr-replace",
        "state": "gmail-setup-address-set",
        "steps": ["Open Set up", "Enter the second address, with edge blanks, and accept it"],
        "typed": replacement_typed(),
        "expect": "Only the second is stored, trimmed, and Move shows it; no stand-in logs a request (R-GM-115)",
    });
    let mut replace = serde_json::to_string_pretty(&replace).unwrap_or_default();
    replace.push('\n');
    vec![
        ("provider-list-v1.toml", list_toml(1).into_bytes()),
        ("provider-list-v2.toml", list_toml(2).into_bytes()),
        ("d30-d31-manifest.json", manifest_json().into_bytes()),
        ("newaddr-replace.json", replace.into_bytes()),
    ]
}

#[cfg(test)]
mod tests;
