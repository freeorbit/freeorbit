//! The edge fixtures of `updates/service.md` that are stored archives: D23
//! `tiny` with one thing changed or one fixture sender added (GM-16). Each
//! is picked at `gmail-prepare-started`, scanned, and opened.

use super::{messages, takeout, Message, Profile, Stamp};
use crate::uplink::takeout::Built;

/// The sender the fixtures that need a service of their own add.
pub const FIXTURE_HOST: &str = "fixture-list.test";
const FIXTURE_NUMBER: u32 = 90;
/// S7's mail with https and `mailto:`, the newest that has a link.
const S7_LINK_DAY: &str = "2026-09-14";

fn fixture_mail(index: u32, host: &str, display: &str, date: Stamp, headers: &[String]) -> Message {
    Message {
        service: FIXTURE_NUMBER,
        index,
        host: host.to_owned(),
        display: display.to_owned(),
        local: "news".to_owned(),
        subject: format!("Fixture issue {}", index + 1),
        date: Some(date),
        headers: headers.to_vec(),
        body: vec![
            format!("DLPH-D23-FIX-{index}"),
            format!("DLPH-D23-CANARY-BODY-{FIXTURE_NUMBER}"),
        ],
        labels: "All Mail,Inbox,Category Promotions".to_owned(),
    }
}

fn list_id() -> String {
    format!("List-Id: \"Fixture List\" <news.{FIXTURE_HOST}>")
}

/// One fixture-list mail with these List-Unsubscribe links.
fn listed(index: u32, date: Stamp, links: &str) -> Message {
    fixture_mail(
        index,
        FIXTURE_HOST,
        "Fixture List",
        date,
        &[list_id(), format!("List-Unsubscribe: {links}")],
    )
}

/// D23 `tiny` with these messages added at the end.
fn tiny_plus(extra: Vec<Message>, seed: u64) -> Built {
    let mut all = messages(Profile::Tiny, seed);
    let services = Profile::Tiny.services() + usize::from(!extra.is_empty());
    all.extend(extra);
    takeout(&all, "d23-tiny", services, seed)
}

/// D23 `tiny` with S7's 2026-09-14 links swapped for `links`.
fn s7_with(links: &str, seed: u64) -> Result<Built, String> {
    let mut all = messages(Profile::Tiny, seed);
    let mail = all
        .iter_mut()
        .find(|m| m.service == 7 && m.date.map(|d| d.day()).as_deref() == Some(S7_LINK_DAY))
        .ok_or("D23 has no S7 mail of 2026-09-14")?;
    mail.headers
        .retain(|header| !header.starts_with("List-Unsubscribe:"));
    mail.headers.push(format!("List-Unsubscribe: {links}"));
    Ok(takeout(&all, "d23-tiny", Profile::Tiny.services(), seed))
}

/// A 64 KB List-Unsubscribe of 200 links; the first https is the third.
fn huge_header() -> String {
    let pad = "a".repeat(300);
    let mut links = vec![
        format!("<mailto:leave@{FIXTURE_HOST}?subject={pad}>"),
        format!("<http://{FIXTURE_HOST}/unsub/000/{pad}>"),
    ];
    for i in 2..200 {
        links.push(format!("<https://{FIXTURE_HOST}/unsub/{i:03}/{pad}>"));
    }
    format!("List-Unsubscribe: {}", links.join(",\n "))
}

/// The first https link of `optout-huge-header`, which the tab offers.
pub fn huge_header_first_https() -> String {
    format!("https://{FIXTURE_HOST}/unsub/002/{}", "a".repeat(300))
}

/// S6 with 120 sender addresses, one per message (R-69).
fn many_senders(seed: u64) -> Built {
    let mut all: Vec<Message> = messages(Profile::Tiny, seed)
        .into_iter()
        .filter(|m| m.service != 6)
        .collect();
    for i in 0..120u32 {
        let local = if i == 1 {
            "DLPH-D23-CANARY-ADDRESS-6".to_owned()
        } else {
            format!("sender-{i:03}")
        };
        let mut body = vec![
            format!("DLPH-D23-MSG-6-{i}"),
            "DLPH-D23-CANARY-BODY-6".to_owned(),
        ];
        if i == 2 {
            body.push(
                "Unsubscribe: https://unsubscribe.invalid/corner-shop/DLPH-D23-CANARY-UNSUBSCRIBE-6"
                    .to_owned(),
            );
        }
        let subject = if i == 0 {
            "Your receipt DLPH-D23-CANARY-SUBJECT-6".to_owned()
        } else {
            "Your receipt".to_owned()
        };
        all.push(Message {
            service: 6,
            index: i,
            host: "corner-shop.test".to_owned(),
            display: "Corner Shop".to_owned(),
            local,
            subject,
            date: Some(Stamp::new(
                2010 + i64::from(i % 16),
                1 + i % 12,
                1 + i % 28,
                9,
                0,
                600,
            )),
            headers: Vec::new(),
            body,
            labels: "All Mail,Inbox,Category Updates".to_owned(),
        });
    }
    takeout(&all, "d23-tiny", Profile::Tiny.services(), seed)
}

/// Each stored archive fixture of `updates/service.md`, by file name.
pub fn variants(seed: u64) -> Result<Vec<(&'static str, Built)>, String> {
    let day = |m: u32, d: u32| Stamp::new(2026, m, d, 9, 0, 600);
    let https = |path: &str| format!("<https://{FIXTURE_HOST}/unsub/{path}>");
    let schemes = format!(
        "<javascript:alert(1)>, <data:text/html,DLPH-D23-FIX-SCHEME>, <ftp://{FIXTURE_HOST}/unsub>, <file:///tmp/unsubscribe>"
    );
    let folded = format!(
        "List-Unsubscribe: (=?utf-8?Q?Abmelden_=C3=BCber_diesen_Link?=)\n <mailto:leave@{FIXTURE_HOST}?subject=leave>,\n {}",
        https("DLPH-D23-LINK-93/folded")
    );
    let dst_link = |name: &str| https(&format!("dst-{name}"));
    let dst = vec![
        listed(0, Stamp::new(2026, 10, 4, 1, 30, 600), &dst_link("a")),
        listed(1, Stamp::new(2026, 10, 4, 3, 30, 660), &dst_link("b")),
        listed(2, Stamp::new(2026, 10, 3, 15, 30, 0), &dst_link("a")),
        listed(3, Stamp::new(2026, 10, 3, 12, 30, -240), &dst_link("b")),
    ];
    let idn = |index: u32, host: &str| fixture_mail(index, host, "Bücher", day(5, 1 + index), &[]);
    Ok(vec![
        (
            "optout-schemes.zip",
            tiny_plus(vec![listed(0, day(10, 1), &schemes)], seed),
        ),
        (
            "optout-http-only.zip",
            tiny_plus(
                vec![listed(
                    0,
                    day(10, 1),
                    &format!("<http://{FIXTURE_HOST}/unsub/http-only>"),
                )],
                seed,
            ),
        ),
        (
            "optout-mailto-newest.zip",
            tiny_plus(
                vec![
                    listed(0, Stamp::new(2025, 5, 1, 9, 0, 0), &https("2025-05-01")),
                    listed(
                        1,
                        day(10, 1),
                        &format!("<mailto:leave@{FIXTURE_HOST}?subject=2026-10-01>"),
                    ),
                ],
                seed,
            ),
        ),
        (
            "optout-folded-encoded.zip",
            tiny_plus(
                vec![fixture_mail(
                    0,
                    FIXTURE_HOST,
                    "Fixture List",
                    day(10, 1),
                    &[list_id(), folded],
                )],
                seed,
            ),
        ),
        (
            "optout-huge-header.zip",
            tiny_plus(
                vec![fixture_mail(
                    0,
                    FIXTURE_HOST,
                    "Fixture List",
                    day(10, 1),
                    &[list_id(), huge_header()],
                )],
                seed,
            ),
        ),
        (
            "optout-other-host.zip",
            s7_with("<https://weekly-digest.test@evil.invalid/x>", seed)?,
        ),
        ("optout-dst-dates.zip", tiny_plus(dst, seed)),
        (
            "optout-canary-trail.zip",
            s7_with(
                "<https://weekly-digest.test/unsub/DLPH-D23-CANARY-UNSUBSCRIBE-7/2026-09-14>, <mailto:leave@weekly-digest.test?subject=2026-09-14>",
                seed,
            )?,
        ),
        (
            "seen-idn-pair.zip",
            tiny_plus(vec![idn(0, "bücher.test"), idn(1, "xn--bcher-kva.test")], seed),
        ),
        ("seen-many-senders.zip", many_senders(seed)),
    ])
}
