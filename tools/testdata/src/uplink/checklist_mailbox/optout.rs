//! `optout-newest-pick`, the stored archive of `updates/service.md` (GM-16):
//! DS-GM-23 `tiny` with three fixture lists added, one for each value of its
//! axes. It is picked at `gmail-prepare-started`, scanned, and opened. The
//! `list-unsubscribe` and `from-domain` input classes are restated in the
//! plugin's tests and never stored.

use super::{messages, takeout, Message, Profile, Stamp};
use crate::uplink::takeout::Built;

/// The newest link mail holds a `mailto:` only.
pub const MAILTO_HOST: &str = "fixture-list.test";
/// The newest link mail holds https and `mailto:`.
pub const BOTH_HOST: &str = "fixture-both.test";
/// Link mails whose clock times sort opposite to their instants.
pub const DST_HOST: &str = "fixture-dst.test";
const FIXTURE_NUMBER: u32 = 90;

/// One fixture list's mail with these List-Unsubscribe links.
fn listed(host: &str, index: u32, date: Stamp, links: &str) -> Message {
    let label = host.split('.').next().unwrap_or(host);
    Message {
        service: FIXTURE_NUMBER,
        index,
        host: host.to_owned(),
        display: "Fixture List".to_owned(),
        local: "news".to_owned(),
        subject: format!("Fixture issue {}", index + 1),
        date: Some(date),
        headers: vec![
            format!("List-Id: \"Fixture List\" <news.{label}.test>"),
            format!("List-Unsubscribe: {links}"),
        ],
        body: vec![
            format!("DLPH-D23-FIX-{index}"),
            format!("DLPH-D23-CANARY-BODY-{FIXTURE_NUMBER}"),
        ],
        labels: "All Mail,Inbox,Category Promotions".to_owned(),
    }
}

/// `optout-newest-pick`: DS-GM-23 `tiny` plus the three fixture lists.
pub fn newest_pick(seed: u64) -> Built {
    let https = |host: &str, path: &str| format!("<https://{host}/unsub/{path}>");
    let mailto = |host: &str, day: &str| format!("<mailto:leave@{host}?subject={day}>");
    let day = |m: u32, d: u32| Stamp::new(2026, m, d, 9, 0, 600);
    let mut extra = vec![
        listed(
            MAILTO_HOST,
            0,
            Stamp::new(2025, 5, 1, 9, 0, 0),
            &https(MAILTO_HOST, "2025-05-01"),
        ),
        listed(
            MAILTO_HOST,
            1,
            day(10, 1),
            &mailto(MAILTO_HOST, "2026-10-01"),
        ),
        listed(
            BOTH_HOST,
            0,
            Stamp::new(2025, 5, 1, 9, 0, 0),
            &https(BOTH_HOST, "2025-05-01"),
        ),
        listed(
            BOTH_HOST,
            1,
            day(10, 1),
            &format!(
                "{}, {}",
                mailto(BOTH_HOST, "2026-10-01"),
                https(BOTH_HOST, "2026-10-01")
            ),
        ),
    ];
    // Sydney's 2026-10-04 change hour, and the same instants in other
    // offsets: dst-b is newest by instant, but its clock time sorts first
    // in two of its forms.
    let dst = |name: &str| https(DST_HOST, &format!("dst-{name}"));
    extra.extend([
        listed(DST_HOST, 0, Stamp::new(2026, 10, 4, 1, 30, 600), &dst("a")),
        listed(DST_HOST, 1, Stamp::new(2026, 10, 4, 3, 30, 660), &dst("b")),
        listed(DST_HOST, 2, Stamp::new(2026, 10, 3, 15, 30, 0), &dst("a")),
        listed(
            DST_HOST,
            3,
            Stamp::new(2026, 10, 3, 12, 30, -240),
            &dst("b"),
        ),
    ]);
    let mut all = messages(Profile::Tiny, seed);
    all.extend(extra);
    takeout(&all, "d23-tiny", Profile::Tiny.services() + 3, seed)
}
