//! DS-GM-35, the filters and labels archive (`forwarding/`, GM-11, GM-12). DS-GM-27
//! `tiny`'s mail with four user labels on it and its filter export replaced
//! by L1 to L8; `small` and `typical` take DS-GM-32's labelled mail and add
//! generated filters. `nofilters` has no filter export. What DS-GM-35 adds
//! carries `DLPH-D35-`; DS-GM-23's mail keeps its own markers (R-GM-131).
//!
//! The filter export follows Gmail's Atom shape with the property names
//! the plugin already reads; the size criterion's names wait for Ken's shape
//! check (R-GM-134). The archive has no forwarding setting: whether forwarding
//! is on is only ever the user's mark.

pub(crate) mod states;

use serde_json::json;

use super::assess::{self, Owner, Profile as D27};
use super::checklist_mailbox::Message;
use super::move_mail;
use super::takeout::FILTERS;

/// The filter canaries (R-GM-135): L2's subject criterion, and the label L6's
/// club mail carries.
pub const FILTER_CANARY: &str = "DLPH-D35-CANARY-FILTER-1";
pub const CLUB_LABEL: &str = "Club news DLPH-D35-CANARY-FILTER-2";
/// `tiny`'s four user labels: two named by filters, one in its own script,
/// and the club label.
pub const LABELS: [&str; 4] = ["Money/Bank", "Shopping", "Receipts ✓", CLUB_LABEL];
/// The fake code in Google's confirmation (R-GM-137).
pub const CODE: &str = "DLPH-D35-CODE-1";

/// DS-GM-35's profiles and variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    Tiny,
    Small,
    Typical,
    NoFilters,
}

impl Profile {
    pub const EVERY: [Profile; 4] = [
        Profile::Tiny,
        Profile::Small,
        Profile::Typical,
        Profile::NoFilters,
    ];

    pub fn parse(name: &str) -> Option<Self> {
        Self::EVERY.into_iter().find(|p| p.name() == name)
    }

    pub fn name(self) -> &'static str {
        match self {
            Profile::Tiny => "tiny",
            Profile::Small => "small",
            Profile::Typical => "typical",
            Profile::NoFilters => "nofilters",
        }
    }

    /// Generated filters past L1 to L8: core.md's 5 and 15.
    fn extra_filters(self) -> usize {
        match self {
            Profile::Small => 5,
            Profile::Typical => 15,
            _ => 0,
        }
    }
}

/// L1 to L8 of `forwarding/data.md`, as Gmail's `apps:property` pairs.
pub fn filters() -> Vec<Vec<(&'static str, String)>> {
    let p = |name: &'static str, value: &str| (name, value.to_owned());
    vec![
        vec![
            p("from", "alerts@northbank.test"),
            p("label", "Money/Bank"),
            p("shouldArchive", "true"),
        ],
        vec![p("subject", FILTER_CANARY), p("shouldStar", "true")],
        vec![p("from", "*@weekly-digest.test"), p("shouldTrash", "true")],
        vec![
            p("to", "mara.lindqvist+shop@gmail.test"),
            p("label", "Shopping"),
        ],
        vec![
            p("hasTheWord", "Rechnung OR 領収書"),
            p("label", "Receipts ✓"),
        ],
        vec![
            p("from", "club-news.test"),
            p("forwardTo", "mara.backup@example.org"),
        ],
        vec![
            p("hasAttachment", "true"),
            p("size", "10485760"),
            p("sizeOperator", "s_sl"),
            p("sizeUnit", "s_smb"),
            p("label", "Big"),
        ],
        vec![
            p("from", "Ada Brennan"),
            p("shouldNeverSpam", "true"),
            p("shouldAlwaysMarkAsImportant", "true"),
        ],
    ]
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('\'', "&apos;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// The filter export: L1 to L8, then `extra` generated ones.
pub fn filters_xml(extra: usize) -> String {
    let mut all = filters();
    for n in 1..=extra {
        all.push(vec![
            ("from", format!("news{n}@fixture-filters.test")),
            ("label", format!("Label {n}")),
        ]);
    }
    let mut xml = String::from(
        "<?xml version='1.0' encoding='UTF-8'?>\n<feed xmlns='http://www.w3.org/2005/Atom' xmlns:apps='http://schemas.google.com/apps/2006'>\n  <title>Mail Filters</title>\n",
    );
    for (n, properties) in all.iter().enumerate() {
        xml.push_str(&format!("  <entry>\n    <category term='filter'></category>\n    <title>Mail Filter</title>\n    <id>tag:mail.google.com,2008:filter:DLPH-D35-F{}</id>\n", n + 1));
        for (name, value) in properties {
            xml.push_str(&format!(
                "    <apps:property name='{name}' value='{}'/>\n",
                escape(value)
            ));
        }
        xml.push_str("  </entry>\n");
    }
    xml.push_str("</feed>\n");
    xml
}

/// `tiny`'s mail with the four labels: Northbank's in Money/Bank, Corner
/// Shop's and Etsy's in Shopping, Revenue Office's in Receipts ✓, and Club
/// News's in the club label.
pub(crate) fn tiny_messages(seed: u64) -> Vec<Message> {
    let mut mail = assess::messages(D27::Tiny, seed);
    for message in &mut mail {
        let label = match message.service {
            2 => Some(LABELS[0]),
            5 | 6 => Some(LABELS[1]),
            3 => Some(LABELS[2]),
            8 => Some(LABELS[3]),
            _ => None,
        };
        if let Some(label) = label {
            message.labels.push(',');
            message.labels.push_str(label);
        }
    }
    mail
}

/// A profile's Takeout files, the filter export last.
pub fn files(profile: Profile, seed: u64) -> Vec<(String, Vec<u8>)> {
    let (base, mail) = match profile {
        Profile::Tiny | Profile::NoFilters => (D27::Tiny, tiny_messages(seed)),
        Profile::Small => (
            D27::Small,
            move_mail::messages(move_mail::Profile::Small, seed),
        ),
        Profile::Typical => (
            D27::Typical,
            move_mail::messages(move_mail::Profile::Typical, seed),
        ),
    };
    let mut files: Vec<_> = assess::build(base, seed).files().cloned().collect();
    if let Some(mbox) = files.iter_mut().find(|(name, _)| name == assess::MBOX) {
        mbox.1 = assess::mbox(&mail, Owner::Mara);
    }
    if profile != Profile::NoFilters {
        files.push((
            FILTERS.to_owned(),
            filters_xml(profile.extra_filters()).into_bytes(),
        ));
    }
    files
}

/// The user labels the mail carries, each with its messages.
pub fn label_counts(profile: Profile, seed: u64) -> Vec<(String, u64)> {
    let mail = match profile {
        Profile::Tiny | Profile::NoFilters => tiny_messages(seed),
        Profile::Small => move_mail::messages(move_mail::Profile::Small, seed),
        Profile::Typical => move_mail::messages(move_mail::Profile::Typical, seed),
    };
    let system = ["Inbox", "Spam", "Trash", "Drafts", "Sent", "Archived"];
    let mut counts = std::collections::BTreeMap::<String, u64>::new();
    for message in &mail {
        for folder in move_mail::folders_of(message) {
            if !system.contains(&folder.as_str()) {
                *counts.entry(folder).or_default() += 1;
            }
        }
    }
    counts.into_iter().collect()
}

/// Google's forwarding confirmation in DS-GM-39's INBOX (R-GM-137): from Google's
/// own address, a fake code, and a link to `.invalid`.
pub fn confirmation(to: &str) -> Vec<u8> {
    format!(
        "Return-Path: <forwarding-noreply@google.com>\r\n\
         From: Gmail Team <forwarding-noreply@google.com>\r\n\
         To: {to}\r\n\
         Subject: (#{CODE}) Gmail Forwarding Confirmation - Receive Mail from mara.lindqvist@gmail.test\r\n\
         Date: Fri, 13 Nov 2026 09:15:00 +1100\r\n\
         Message-ID: <DLPH-D35-CONFIRM-1@google.invalid>\r\n\
         Content-Type: text/plain; charset=UTF-8\r\n\
         \r\n\
         mara.lindqvist@gmail.test has requested to automatically forward mail to your address.\r\n\
         Confirmation code: {CODE}\r\n\
         To allow it, open https://mail-settings.google.invalid/vf-{CODE}\r\n"
    )
    .into_bytes()
}

/// The manifest: labels, filters with their parts, and counts. It names no
/// address of a person but the forward-to that L6 shows.
pub fn manifest_json(profile: Profile, seed: u64) -> String {
    let filters: Vec<_> = if profile == Profile::NoFilters {
        Vec::new()
    } else {
        filters()
            .iter()
            .enumerate()
            .map(|(n, props)| {
                json!({
                    "filter": format!("L{}", n + 1),
                    "properties": props.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>(),
                    "forwards": props.iter().any(|(k, _)| *k == "forwardTo"),
                })
            })
            .collect()
    };
    let value = json!({
        "dataset": "DS-GM-35",
        "seed": seed,
        "profile": profile.name(),
        "today": assess::TODAY,
        "persona": "Mara Lindqvist",
        "filter_export": profile != Profile::NoFilters,
        "filters": filters,
        "generated_filters": profile.extra_filters(),
        "labels": label_counts(profile, seed).iter().map(|(l, n)| json!({ "label": l, "messages": n })).collect::<Vec<_>>(),
        "forwarding_setting": "none: the user's mark",
        "new_side": "DS-GM-39 ok, or inbox-confirm once the address is added",
    });
    let mut text = serde_json::to_string_pretty(&value).unwrap_or_default();
    text.push('\n');
    text
}

#[cfg(test)]
mod tests;
