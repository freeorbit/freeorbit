//! DS-GM-37, mail after the snapshot (GM-21), and DS-GM-38, the retire choices
//! (GM-22, GM-23), from `retire/`. DS-GM-37's 13 messages reach DS-GM-39's INBOX
//! (`inbox-later`), most forwarded from Gmail with its forwarding headers,
//! dated after DS-GM-27's export stamp but one (R-GM-145). Each sender's expected
//! outcome is in the manifest (R-GM-146). `newer-takeout` is DS-GM-27 `tiny`
//! exported again on 2026-11-12, with N2, N3, and N6 as Gmail got them.
//! Everything DS-GM-37 adds carries `DLPH-D37-` and a canary per subject,
//! address, and body (R-GM-21).

pub(crate) mod fixtures;
pub(crate) mod states;

use serde_json::json;

use super::assess::{self, Profile as D27};

const OLD: &str = "mara.lindqvist@gmail.test";
/// The newer Takeout's stamp and first part's name.
pub const NEWER_STAMP: &str = "20261112T000000Z";

/// One message DS-GM-37 plants.
#[derive(Debug, Clone)]
pub struct Mail {
    /// Its N number, or a fixture's own.
    pub n: u32,
    /// Its place among that sender's mail, from 1.
    pub k: u32,
    pub from: String,
    pub subject: String,
    /// The Date header's value, or none for no Date.
    pub date: Option<String>,
    /// Forwarded by Gmail, with its forwarding headers.
    pub forwarded: bool,
    pub headers: Vec<String>,
}

impl Mail {
    fn new(n: u32, k: u32, from: &str, subject: &str, day: u32, month: u32) -> Self {
        Self {
            n,
            k,
            from: from.to_owned(),
            subject: subject.to_owned(),
            date: Some(format!(
                "{day:02} {} 2026 09:{k:02}:00 +1100",
                month_name(month)
            )),
            forwarded: true,
            headers: Vec::new(),
        }
    }

    fn direct(mut self) -> Self {
        self.forwarded = false;
        self
    }

    fn with(mut self, header: &str) -> Self {
        self.headers.push(header.to_owned());
        self
    }

    /// The raw message as it reaches `to`, the new mailbox.
    pub fn raw(&self, to: &str) -> Vec<u8> {
        let host = self
            .from
            .rsplit('@')
            .next()
            .unwrap_or("example.test")
            .trim_end_matches('>');
        let mut out = String::new();
        if self.forwarded {
            out.push_str(&format!(
                "Delivered-To: {OLD}\r\nX-Forwarded-To: {to}\r\nX-Forwarded-For: {OLD} {to}\r\n"
            ));
        }
        for header in &self.headers {
            out.push_str(header);
            out.push_str("\r\n");
        }
        out.push_str(&format!("From: {}\r\n", self.from));
        let rcpt = if self.forwarded {
            format!("Mara Lindqvist <{OLD}>")
        } else {
            to.to_owned()
        };
        out.push_str(&format!("To: {rcpt}\r\n"));
        out.push_str(&format!(
            "Reply-To: DLPH-D37-CANARY-ADDRESS-{}@{host}\r\n",
            self.n
        ));
        let canary = if self.k == 1 {
            format!(" DLPH-D37-CANARY-SUBJECT-{}", self.n)
        } else {
            String::new()
        };
        out.push_str(&format!("Subject: {}{canary}\r\n", self.subject));
        if let Some(date) = &self.date {
            out.push_str(&format!("Date: {date}\r\n"));
        }
        out.push_str(&format!(
            "Message-ID: <DLPH-D37-{}-{}@{host}>\r\n",
            self.n, self.k
        ));
        out.push_str("Content-Type: text/plain; charset=UTF-8\r\n\r\n");
        out.push_str(&format!(
            "DLPH-D37-MSG-{}-{}\r\nDLPH-D37-CANARY-BODY-{}\r\n",
            self.n, self.k, self.n
        ));
        out.into_bytes()
    }

    /// The message as an mbox entry received at Gmail, for the newer Takeout.
    fn at_gmail(&self) -> Vec<u8> {
        let mut plain = self.clone();
        plain.forwarded = false;
        let address = self
            .from
            .rsplit('<')
            .next()
            .unwrap_or("")
            .trim_end_matches('>');
        let raw = String::from_utf8_lossy(&plain.raw(&format!("Mara Lindqvist <{OLD}>")))
            .replace("\r\n", "\n");
        format!("From {address} Thu Nov 12 09:00:00 2026\nX-Gmail-Labels: All Mail,Inbox\n{raw}\n")
            .into_bytes()
    }
}

fn month_name(month: u32) -> &'static str {
    ["Oct", "Nov"][(month == 11) as usize]
}

/// DS-GM-37's thirteen messages, N1 to N9, in arrival order (`retire/data.md`).
pub fn mail() -> Vec<Mail> {
    let dropbox = "Dropbox <no-reply@dropbox.com>";
    let parkwise = "Parkwise <billing@parkwise.test>";
    vec![
        Mail::new(
            1,
            1,
            "Netflix <info@mailer.netflix.com>",
            "New on Netflix this week",
            30,
            10,
        ),
        Mail::new(
            1,
            2,
            "Netflix <info@mailer.netflix.com>",
            "Your Netflix receipt",
            5,
            11,
        ),
        Mail::new(2, 1, dropbox, "Your receipt from Dropbox", 2, 11),
        Mail::new(3, 1, parkwise, "Your Parkwise subscription", 20, 10),
        Mail::new(3, 2, parkwise, "Your Parkwise subscription renews", 3, 11),
        Mail::new(
            4,
            1,
            "Spotify <no-reply@spotify.com>",
            "Your Spotify receipt",
            4,
            11,
        ),
        Mail::new(
            5,
            1,
            "Ada Brennan <ada.brennan@example.com>",
            "Coffee on Saturday?",
            6,
            11,
        ),
        Mail::new(
            6,
            1,
            "Tidewater Tickets <orders@tidewater-tickets.test>",
            "Your order is confirmed",
            7,
            11,
        )
        .with("Return-Path: <bounces+DLPH-D37-6@em.sendgrid.net>")
        .with("Received: from o1.sendgrid.net (o1.sendgrid.net [192.0.2.25])")
        .with("DKIM-Signature: v=1; a=rsa-sha256; d=sendgrid.net; s=s1; b=DLPH"),
        Mail::new(
            7,
            1,
            "Oneoff <hello@oneoff.test>",
            "Hello from Oneoff",
            8,
            11,
        ),
        Mail::new(
            8,
            1,
            "Greenleaf Energy <billing@greenleaf-energy.test>",
            "Your invoice for October",
            9,
            11,
        )
        .direct(),
        Mail::new(
            8,
            2,
            "Greenleaf Energy <billing@greenleaf-energy.test>",
            "Your invoice for November",
            11,
            11,
        )
        .direct(),
        Mail::new(
            9,
            1,
            "Gmail Team <forwarding-noreply@google.com>",
            "Gmail Forwarding Confirmation",
            12,
            11,
        )
        .direct(),
        Mail::new(3, 3, parkwise, "Your Parkwise subscription receipt", 10, 11),
    ]
}

/// DS-GM-39 `inbox-later`'s INBOX for `to`: the twelve now, and N3's third
/// mail, held back until N3 is dismissed.
pub fn inbox_later(to: &str) -> (Vec<Vec<u8>>, Vec<Vec<u8>>) {
    let all = mail();
    let (later, now): (Vec<_>, Vec<_>) = all.iter().partition(|m| m.n == 3 && m.k == 3);
    (
        now.iter().map(|m| m.raw(to)).collect(),
        later.iter().map(|m| m.raw(to)).collect(),
    )
}

/// The sender hosts of DS-GM-23 `tiny`'s services, which are on the checklist.
const LISTED_HOSTS: [&str; 12] = [
    "netflix.com",
    "mailer.netflix.com",
    "northbank.test",
    "revenue-office.test",
    "harbour-clinic.test",
    "etsy.com",
    "corner-shop.test",
    "weekly-digest.test",
    "club-news.test",
    "facebookmail.com",
    "github.com",
    "odd-sender.test",
];

/// The flood's 40 senders not on the list.
pub const FLOOD_NEW: usize = 40;

/// DS-GM-39 `inbox-flood`: 5,000 forwarded messages from 300 senders, 260 at
/// services on the list and 40 not. Made when asked, never stored.
pub fn flood(to: &str) -> Vec<Vec<u8>> {
    (0..5_000u32)
        .map(|i| {
            let sender = i % 300;
            let from = if (sender as usize) < 300 - FLOOD_NEW {
                let host = LISTED_HOSTS[sender as usize % LISTED_HOSTS.len()];
                format!("Listed <user{sender}@{host}>")
            } else {
                let j = sender as usize - (300 - FLOOD_NEW);
                format!("Flood Org {j} <billing@flood-org-{j}.test>")
            };
            let mut mail = Mail::new(
                100 + sender,
                1 + i / 300,
                &from,
                "Your receipt",
                1 + i % 12,
                11,
            );
            mail.date = Some(format!(
                "{:02} Nov 2026 10:{:02}:00 +1100",
                1 + i % 12,
                i % 60
            ));
            mail.raw(to)
        })
        .collect()
}

/// The newer Takeout: DS-GM-27 `tiny`'s files, with N2, N3, and N6 as Gmail got them.
pub fn newer_takeout(seed: u64) -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<_> = assess::build(D27::Tiny, seed).files().cloned().collect();
    if let Some(mbox) = files.iter_mut().find(|(name, _)| name == assess::MBOX) {
        for m in mail().iter().filter(|m| matches!(m.n, 2 | 3 | 6)) {
            mbox.1.extend(m.at_gmail());
        }
    }
    files
}

/// Each sender's expected outcome (R-GM-146).
pub const OUTCOMES: [(&str, &str, &str); 9] = [
    (
        "N1",
        "mailer.netflix.com",
        "no proposal: already on the list",
    ),
    ("N2", "dropbox.com", "proposed"),
    ("N3", "parkwise.test", "proposed once; stays dismissed"),
    ("N4", "spotify.com", "skipped: S12 was added by name"),
    ("N5", "example.com", "no proposal: a person"),
    (
        "N6",
        "tidewater-tickets.test",
        "proposed as Tidewater, not the platform",
    ),
    ("N7", "oneoff.test", "no proposal: one mail and no kind"),
    ("N8", "greenleaf-energy.test", "no proposal: not forwarded"),
    ("N9", "google.com", "no proposal from Google's own mail"),
];

/// DS-GM-37's manifest: the senders, their outcomes, and the INBOX counts.
pub fn d37_manifest_json() -> String {
    let (now, later) = inbox_later(super::new_provider::MARA);
    let value = json!({
        "dataset": "DS-GM-37",
        "seed": crate::DEFAULT_SEED,
        "today": assess::TODAY,
        "checklist": "gmail-updates-midway, DS-GM-23 tiny, 12 services",
        "messages": now.len() + later.len(),
        "inbox_now": now.len(),
        "inbox_later": later.len(),
        "senders": OUTCOMES.iter().map(|(n, host, outcome)| json!({ "sender": n, "host": host, "outcome": outcome })).collect::<Vec<_>>(),
        "proposed": ["N2", "N3", "N6"],
        "flood": { "messages": 5000, "senders": 300, "not_on_list": FLOOD_NEW },
        "newer_takeout": format!("takeout-{NEWER_STAMP}-001.zip: DS-GM-27 tiny plus N2, N3, and N6"),
    });
    let mut text = serde_json::to_string_pretty(&value).unwrap_or_default();
    text.push('\n');
    text
}

/// DS-GM-38's checklists: the services still to do in each variant (R-GM-151).
pub const D38_TO_DO: [(&str, u64); 6] = [
    ("default", 8),
    ("none-left", 0),
    ("one-left", 1),
    ("two-new", 7),
    ("typical", 120),
    ("proton", 8),
];

/// DS-GM-38's manifest.
pub fn d38_manifest_json() -> String {
    let value = json!({
        "dataset": "DS-GM-38",
        "seed": crate::DEFAULT_SEED,
        "today": assess::TODAY,
        "checklist": "gmail-watch-decided: DS-GM-23 tiny's 12 services and the accepted N2 and N6",
        "to_do": ["S1", "S3", "S4", "S8", "S9", "S11", "S12", "N2"],
        "variants": D38_TO_DO.iter().map(|(name, n)| json!({ "variant": name, "to_do": n })).collect::<Vec<_>>(),
        "pages": "Google's Takeout and delete pages open only through the link stand-in (R-GM-91, R-GM-149)",
        "markers": "DLPH-D38-; no new mail",
    });
    let mut text = serde_json::to_string_pretty(&value).unwrap_or_default();
    text.push('\n');
    text
}

#[cfg(test)]
mod tests;
