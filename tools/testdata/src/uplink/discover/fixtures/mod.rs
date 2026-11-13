//! The stored edge fixtures of `discover/scan-faults.md` (GM-13, GM-14):
//! each is D29 `tiny` with a few messages added or changed, as a Takeout.
//! `sweep-big-org` is D29 `large` itself (`generate uplink d29-large`),
//! which is not committed; `sweep-kill-resume` is the steps on
//! `gmail-discover-paused`; `sweep-catalog-address` is a unit run with a
//! fixture catalog v1 file, kept here and read by its crate test.

use std::path::Path;

use serde_json::json;

use super::mail::{self, canary_address, from_org, sent, Mail};
use super::{files, Profile, MBOX};
use crate::uplink::checklist_mailbox::{Stamp, MARA};
use crate::uplink::takeout::{write_file, zip_bytes};
use crate::DEFAULT_SEED;

/// `sweep-catalog-address`: fixture v1's S3 file, which also lists one
/// address on a shared domain (R-41).
pub const CATALOG_ADDRESS: &str = r#"# Fixture sweep-catalog-address. D23 catalog v1's S3 with one address on a shared domain.

id = "revenue-office"
name = "Revenue Office"
category = "government"
domains = ["revenue-office.test", "revenue-portal.test"]
addresses = ["dlph-d23-unused-3@revenue-office.test", "notices@govmail-shared.test"]
"#;

const INBOX: &str = "All Mail,Inbox,Category Updates";

fn on(year: i64, month: u32, day: u32) -> Stamp {
    Stamp::new(year, month, day, 10, 0, 600)
}

/// D29 `tiny` with `extra` after it.
fn tiny_with(extra: &[u8]) -> Result<Vec<u8>, String> {
    let mut files = files(Profile::Tiny, DEFAULT_SEED);
    files[0].1.extend_from_slice(extra);
    zip_bytes(&files, DEFAULT_SEED)
}

fn tiny_with_mail(extra: &[Mail]) -> Result<Vec<u8>, String> {
    tiny_with(&mail::render(extra))
}

/// Replace a message's header that starts with `name` by `line`, or drop it.
fn set_header(mail: &mut Mail, name: &str, line: Option<Vec<u8>>) {
    let at = mail
        .headers
        .iter()
        .position(|h| h.starts_with(name.as_bytes()));
    match (at, line) {
        (Some(at), Some(line)) => mail.headers[at] = line,
        (Some(at), None) => {
            mail.headers.remove(at);
        }
        (None, Some(line)) => mail.headers.insert(0, line),
        (None, None) => {}
    }
}

fn org(id: &str, n: usize, name: &str, host: &str, subject: &str, date: Stamp) -> Mail {
    from_org(id, n, name, "hello", host, subject, date, INBOX)
}

fn encoded_kind() -> Vec<Mail> {
    let host = "encoded-kinds.test";
    let mut out = Vec::new();
    for (n, raw) in [
        "Subject: =?UTF-8?B?WW91ciByZWNlaXB0?= DLPH-D29-CANARY-SUBJECT-ENC-1",
        "Subject: =?ISO-8859-1?Q?Ihr_statement_f=FCr_M=E4rz?= DLPH-D29-CANARY-SUBJECT-ENC-2",
        "Subject: =?UTF-8?Q?Your_new?=\n =?UTF-8?Q?_invoice?=\n DLPH-D29-CANARY-SUBJECT-ENC-3",
    ]
    .into_iter()
    .enumerate()
    {
        let mut mail = org(
            "ENC",
            n + 1,
            "Encoded Kinds",
            host,
            "",
            on(2025, 1 + n as u32, 2),
        );
        set_header(&mut mail, "Subject:", Some(raw.as_bytes().to_vec()));
        out.push(mail);
    }
    out
}

fn foreign_kind() -> Vec<Mail> {
    let mut out = Vec::new();
    for (n, raw) in [
        "Subject: Ihre Rechnung DLPH-D29-CANARY-SUBJECT-FOR-1",
        "Subject: =?UTF-8?B?6aCY5Y+O5pu4?= DLPH-D29-CANARY-SUBJECT-FOR-2",
        "Subject: =?UTF-8?B?0KHRh9GR0YI=?= DLPH-D29-CANARY-SUBJECT-FOR-3",
    ]
    .into_iter()
    .enumerate()
    {
        let mut mail = org(
            "FOR",
            n + 1,
            "Fremdwort",
            "fremdwort.test",
            "",
            on(2025, 2 + n as u32, 4),
        );
        set_header(&mut mail, "Subject:", Some(raw.as_bytes().to_vec()));
        out.push(mail);
    }
    out
}

fn display_spoof() -> Vec<Mail> {
    (1..=2)
        .map(|n| {
            from_org(
                "SPOOF",
                n,
                "Northbank",
                "alerts",
                "not-northbank.test",
                "Your receipt",
                on(2026, n as u32, 9),
                INBOX,
            )
        })
        .collect()
}

fn confusable() -> Vec<Mail> {
    ["n\u{3bf}rthbank.test", "xn--nrthbank-zdg.test"]
        .into_iter()
        .enumerate()
        .map(|(n, host)| {
            org(
                "CONF",
                n + 1,
                "Northbank",
                host,
                "Your receipt",
                on(2026, 3 + n as u32, 1),
            )
        })
        .collect()
}

fn shared_suffix() -> Vec<Mail> {
    let mut out = Vec::new();
    for (row, name, host) in [
        ("ALPHA", "Alpha Bakery", "alpha-bakery.github.io"),
        ("BETA", "Beta Tools", "beta-tools.github.io"),
    ] {
        for n in 1..=2 {
            out.push(org(
                row,
                n,
                name,
                host,
                "Your receipt",
                on(2025, 5 + n as u32, 6),
            ));
        }
    }
    out
}

fn platform_alone() -> Vec<Mail> {
    (1..=2)
        .map(|n| {
            let mut mail = from_org(
                "PLAT",
                n,
                "SendGrid",
                "noreply",
                "sendgrid.net",
                "Account notice",
                on(2025, 7, n as u32),
                INBOX,
            );
            mail::via(&mut mail, "sendgrid.net");
            mail
        })
        .collect()
}

fn missing_headers() -> Vec<Mail> {
    let host = "obsolete-forms.test";
    let mut no_from = org("MISS", 1, "", host, "Your receipt", on(2025, 1, 1));
    set_header(&mut no_from, "From:", None);
    let mut group = org("MISS", 2, "", host, "Your receipt", on(2025, 1, 2));
    set_header(
        &mut group,
        "From:",
        Some(b"From: Undisclosed recipients:;".to_vec()),
    );
    let mut obsolete = org("MISS", 3, "", host, "", on(2025, 1, 3));
    let address = canary_address("billing", host, "MISS-3");
    set_header(
        &mut obsolete,
        "From:",
        Some(format!("From: {address} (Obsolete Forms)").into_bytes()),
    );
    set_header(
        &mut obsolete,
        "Subject:",
        Some(b"Subject : Your receipt DLPH-D29-CANARY-SUBJECT-MISS-3".to_vec()),
    );
    set_header(
        &mut obsolete,
        "Date:",
        Some(b"Date: 3 Jan 25 09:00 EST".to_vec()),
    );
    let mut sender = org(
        "MISS",
        4,
        "",
        "sender-only.test",
        "Your receipt",
        on(2025, 1, 4),
    );
    set_header(&mut sender, "From:", None);
    let address = canary_address("notices", "sender-only.test", "MISS-4");
    sender
        .headers
        .insert(0, format!("Sender: {address}").into_bytes());
    vec![no_from, group, obsolete, sender]
}

fn bad_dates() -> Vec<Mail> {
    let host = "bad-dates.test";
    let mut out = Vec::new();
    for (n, date) in [
        None,
        Some("Date: not a date"),
        Some("Date: Thu, 01 Jan 1970 00:00:00 +0000"),
        Some("Date: Mon, 03 Mar 2031 10:00:00 +0000"),
    ]
    .into_iter()
    .enumerate()
    {
        let mut mail = org(
            "DATE",
            n + 1,
            "Bad Dates",
            host,
            "Your receipt",
            on(2024, 5, 5),
        );
        mail.date = None;
        set_header(&mut mail, "Date:", date.map(|d| d.as_bytes().to_vec()));
        out.push(mail);
    }
    out.push(org(
        "DATE",
        5,
        "Bad Dates",
        host,
        "Your receipt",
        on(2024, 5, 5),
    ));
    out
}

fn dup_ids() -> Vec<Mail> {
    let one = org(
        "DUP",
        1,
        "Dupes",
        "dupes.test",
        "Your receipt",
        on(2025, 6, 6),
    );
    vec![one.clone(), one]
}

fn huge_header() -> Vec<Mail> {
    let mut mail = org(
        "HUGE",
        1,
        "Huge Header",
        "huge-header.test",
        "",
        on(2025, 8, 8),
    );
    let subject = format!(
        "Subject: Your receipt {} DLPH-D29-CANARY-SUBJECT-HUGE-1",
        "x".repeat(64 * 1024)
    );
    set_header(&mut mail, "Subject:", Some(subject.into_bytes()));
    for n in 0..5_000 {
        mail.headers.push(
            format!(
                "Received: from relay{n}.huge-header.test (relay{n}.huge-header.test [192.0.2.{}]) by relay{}.huge-header.test with ESMTPS id DLPH-D29-HUGE-{n}; Fri, 08 Aug 2025 10:00:00 +1000",
                n % 250,
                n + 1
            )
            .into_bytes(),
        );
    }
    vec![mail]
}

fn bad_charset() -> Vec<Mail> {
    (1..=2)
        .map(|n| {
            let mut mail = org("CHAR", n, "", "bad-charset.test", "", on(2025, 9, n as u32));
            let address = canary_address("shop", "bad-charset.test", &format!("CHAR-{n}"));
            let mut from = b"From: M\xFCller Gr\xFC\xDFe <".to_vec();
            from.extend_from_slice(address.as_bytes());
            from.push(b'>');
            set_header(&mut mail, "From:", Some(from));
            let mut subject = b"Subject: Your receipt f\xFCr Gr\xFC\xDFe ".to_vec();
            subject.extend_from_slice(format!("DLPH-D29-CANARY-SUBJECT-CHAR-{n}").as_bytes());
            set_header(&mut mail, "Subject:", Some(subject));
            mail
        })
        .collect()
}

fn truncated() -> Result<Vec<u8>, String> {
    let mut extra = mail::render(&[org(
        "CUT",
        1,
        "Truncated",
        "truncated.test",
        "Your receipt",
        on(2025, 10, 1),
    )]);
    extra.extend_from_slice(
        b"From cut@truncated.test Wed Oct  1 00:00:00 2025\nFrom: Truncated <cut@truncated.test>\nSubject: Your rec",
    );
    tiny_with(&extra)
}

fn own_mail() -> Vec<Mail> {
    vec![
        sent(
            None,
            "OWN-1",
            "gmail.test",
            MARA,
            "Reminder to self",
            on(2026, 1, 1),
            "All Mail,Sent",
        ),
        sent(
            None,
            "OWN-2",
            "newmail.example.net",
            "Mara Lindqvist <mara.lindqvist@newmail.example.net>",
            "Testing my new address",
            on(2026, 1, 2),
            "All Mail,Sent",
        ),
    ]
}

fn sent_mixed() -> Vec<Mail> {
    let mut mail = sent(
        Some("F8"),
        "F8-2",
        "harbourview-lettings.test",
        &format!(
            "Ada Brennan <{}>",
            canary_address("ada.brennan", "example.com", "F8-2")
        ),
        "Flat viewing notes",
        on(2025, 8, 20),
        "All Mail,Sent",
    );
    mail.headers
        .push(b"Cc: Harbourview Lettings <bookings@harbourview-lettings.test>".to_vec());
    mail.headers
        .push(b"Bcc: =?UTF-8?Q?Zo=C3=AB?= <zoe.nunez@example.org>".to_vec());
    vec![mail]
}

fn list_forms() -> Vec<Mail> {
    let mut out = Vec::new();
    for (n, (host, line)) in [
        (
            "listid-only.test",
            "List-Id: <weekly.listid-only.test>".to_owned(),
        ),
        (
            "unsub-only.test",
            "List-Unsubscribe: <https://unsub-only.test/leave>".to_owned(),
        ),
        (
            "post-only.test",
            "List-Post: <mailto:post@post-only.test>".to_owned(),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut mail = org(
            "LIST",
            n + 1,
            "",
            host,
            "This week",
            on(2025, 11, 1 + n as u32),
        );
        mail.headers.push(line.into_bytes());
        out.push(mail);
    }
    out
}

fn label_only() -> Vec<Mail> {
    (1..=3)
        .map(|n| {
            from_org(
                "PROMO",
                n,
                "Promo Only",
                "picks",
                "promo-only.test",
                "This week's picks",
                on(2025, 4, n as u32),
                "All Mail,Inbox,Category Promotions",
            )
        })
        .collect()
}

/// D29 `tiny` with F1's oldest mail dated in New York, the same instant.
fn year_edge() -> Result<Vec<u8>, String> {
    let mut own = super::own_mail(Profile::Tiny);
    let first = own
        .iter_mut()
        .find(|m| m.tag == "F1-1")
        .ok_or("F1-1 is in D29")?;
    set_header(
        first,
        "Date:",
        Some(b"Date: Thu, 31 Dec 2009 09:00:00 -0500".to_vec()),
    );
    let mut mbox =
        crate::uplink::checklist_mailbox::render(&crate::uplink::checklist_mailbox::messages(
            crate::uplink::checklist_mailbox::Profile::Tiny,
            DEFAULT_SEED,
        ));
    mbox.extend(mail::render(&own));
    zip_bytes(&[(MBOX.to_owned(), mbox)], DEFAULT_SEED)
}

fn kill_resume() -> Vec<u8> {
    let mut text = serde_json::to_string_pretty(&json!({
        "fixture": "sweep-kill-resume",
        "state": "gmail-discover-paused",
        "dataset": "D29 large",
        "steps": ["Resume the scan", "Quit the app hard at about half", "Start it again", "Resume"],
        "expect": "The rows so far stay; after the resume, each row's count equals D29 large's manifest, none doubled (R-38)",
    }))
    .unwrap_or_default();
    text.push('\n');
    text.into_bytes()
}

/// Every stored fixture's file name and bytes.
fn all() -> Result<Vec<(&'static str, Vec<u8>)>, String> {
    Ok(vec![
        ("sweep-encoded-kind.zip", tiny_with_mail(&encoded_kind())?),
        ("sweep-foreign-kind.zip", tiny_with_mail(&foreign_kind())?),
        ("sweep-display-spoof.zip", tiny_with_mail(&display_spoof())?),
        ("sweep-confusable.zip", tiny_with_mail(&confusable())?),
        ("sweep-shared-suffix.zip", tiny_with_mail(&shared_suffix())?),
        (
            "sweep-platform-alone.zip",
            tiny_with_mail(&platform_alone())?,
        ),
        (
            "sweep-missing-headers.zip",
            tiny_with_mail(&missing_headers())?,
        ),
        ("sweep-bad-dates.zip", tiny_with_mail(&bad_dates())?),
        ("sweep-year-edge.zip", year_edge()?),
        ("sweep-dup-ids.zip", tiny_with_mail(&dup_ids())?),
        ("sweep-huge-header.zip", tiny_with_mail(&huge_header())?),
        ("sweep-bad-charset.zip", tiny_with_mail(&bad_charset())?),
        ("sweep-truncated.zip", truncated()?),
        ("sweep-own-mail.zip", tiny_with_mail(&own_mail())?),
        ("sweep-sent-mixed.zip", tiny_with_mail(&sent_mixed())?),
        ("sweep-list-forms.zip", tiny_with_mail(&list_forms())?),
        ("sweep-label-only.zip", tiny_with_mail(&label_only())?),
        ("sweep-kill-resume.json", kill_resume()),
        (
            "sweep-catalog-address/revenue-office.toml",
            CATALOG_ADDRESS.as_bytes().to_vec(),
        ),
    ])
}

/// Write the stored D29 fixtures into `dir`.
pub fn write_fixtures(dir: &Path) -> Result<(), String> {
    for (name, bytes) in all()? {
        write_file(&dir.join(name), &bytes)?;
    }
    Ok(())
}

/// The files `write_fixtures` writes, for the drift test.
#[cfg(test)]
pub const FILES: &[&str] = &[
    "sweep-encoded-kind.zip",
    "sweep-foreign-kind.zip",
    "sweep-display-spoof.zip",
    "sweep-confusable.zip",
    "sweep-shared-suffix.zip",
    "sweep-platform-alone.zip",
    "sweep-missing-headers.zip",
    "sweep-bad-dates.zip",
    "sweep-year-edge.zip",
    "sweep-dup-ids.zip",
    "sweep-huge-header.zip",
    "sweep-bad-charset.zip",
    "sweep-truncated.zip",
    "sweep-own-mail.zip",
    "sweep-sent-mixed.zip",
    "sweep-list-forms.zip",
    "sweep-label-only.zip",
    "sweep-kill-resume.json",
    "sweep-catalog-address/revenue-office.toml",
];

/// The mail `sweep-catalog-address` scans: two from the catalog's address,
/// two from another address on the same shared domain.
#[cfg(test)]
pub(crate) fn catalog_address_mail() -> Vec<Mail> {
    let mut out = Vec::new();
    for (row, local) in [("GOV", "notices"), ("OTHER", "office")] {
        for n in 1..=2 {
            let mut mail = org(
                row,
                n,
                "Govmail",
                "govmail-shared.test",
                "Your notice",
                on(2025, 3, n as u32),
            );
            set_header(
                &mut mail,
                "From:",
                Some(format!("From: Govmail <{local}@govmail-shared.test>").into_bytes()),
            );
            out.push(mail);
        }
    }
    out
}

#[cfg(test)]
mod tests;
