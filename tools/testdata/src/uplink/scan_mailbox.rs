//! Spec row D17, the enumerated header-scan mailbox from the Gmail test-data spec.
//! Seed 20261028. Thirty-five messages, in the order the scan reads them.
//! The spec names who is visible after message 4 and after message 6, and
//! does not number the rest, so those two checks fix the start of this list.

use super::takeout::{Built, Manifest};
use crate::DEFAULT_SEED;

const MBOX: &str = "Takeout/Mail/All mail Including Spam and Trash.mbox";
const MARA: &str = "Mara Lindqvist <mara.lindqvist@gmail.test>";

pub fn build() -> Built {
    Built {
        files: vec![(MBOX.to_owned(), mailbox())],
        manifest: Manifest {
            seed: DEFAULT_SEED,
            profile: "d17".to_owned(),
            messages: 35,
            services: 20,
            contacts: 0,
            calendars: 0,
            events: 0,
        },
    }
}

/// D17 with headers added to some messages, and messages added at the end,
/// for the unsubscribe-link fixtures (GM-16). Each `(n, header)` goes after
/// message `n`'s Message-ID.
pub(crate) fn variant(added: &[(u32, &str)], appended: &str) -> Result<Built, String> {
    let mut text = String::from_utf8(mailbox()).map_err(|err| err.to_string())?;
    for (n, header) in added {
        let id = format!("Message-ID: <{n}@gmail.test>\n");
        if text.matches(&id).count() != 1 {
            return Err(format!("D17 has no single message {n}"));
        }
        text = text.replacen(&id, &format!("{id}{header}\n"), 1);
    }
    let mut out = text;
    out.push_str(appended);
    let mut built = build();
    built.files = vec![(MBOX.to_owned(), out.into_bytes())];
    Ok(built)
}

/// One more message from a sender, for a variant's tail.
pub(crate) fn extra_message(n: u32, host: &str, from: &str, date: &str, header: &str) -> String {
    let mut out = String::new();
    push(
        &mut out,
        n,
        host,
        from,
        MARA,
        "Hello",
        date,
        "All Mail,Inbox",
        &format!("{header}\n"),
        "",
    );
    out
}

/// Each unsubscribe-link variant: its fixture name and its archive (GM-16).
pub(crate) fn unsubscribe_variants() -> Result<Vec<(&'static str, Built)>, String> {
    let clock = |n: u32| format!("List-Unsubscribe: <https://clock-shop.test/unsub/{n}>");
    let clock_headers: Vec<(u32, String)> = (25..=29).map(|n| (n, clock(n))).collect();
    let clock_refs: Vec<(u32, &str)> = clock_headers
        .iter()
        .map(|(n, h)| (*n, h.as_str()))
        .collect();
    let clock_tail = extra_message(
        36,
        "clock-shop.test",
        "Clock Shop <clock@clock-shop.test>",
        "",
        "List-Unsubscribe: <https://clock-shop.test/unsub/undated>",
    ) + &extra_message(
        37,
        "clock-shop.test",
        "Clock Shop <clock@clock-shop.test>",
        "Mon, 02 Nov 2026 00:00:00 +0000",
        "List-Unsubscribe: <https://clock-shop.test/unsub/later-in-file>",
    );
    let kettle =
        |link: &str| format!("Date: Mon, 01 Jun 2026 00:00:00 +0000\nList-Unsubscribe: <{link}>");
    Ok(vec![
        (
            "unsub-newest-lacks-link.zip",
            variant(
                &[(
                    5,
                    "List-Unsubscribe: <https://bright-loom.test/unsub/2022-01-01>",
                )],
                "",
            )?,
        ),
        (
            "unsub-newest-by-date.zip",
            variant(&clock_refs, &clock_tail)?,
        ),
        (
            "unsub-bad-scheme-javascript.zip",
            variant(&[(20, &kettle("javascript:void(0)"))], "")?,
        ),
        (
            "unsub-bad-scheme-http.zip",
            variant(&[(20, &kettle("http://blue-kettle.test/unsub"))], "")?,
        ),
        (
            "scan-list-unsubscribe-only.zip",
            variant(
                &[],
                &extra_message(
                    38,
                    "list-only.test",
                    "List Only <hello@list-only.test>",
                    "Tue, 03 Nov 2026 00:00:00 +0000",
                    "List-Unsubscribe: <mailto:leave@list-only.test>",
                ),
            )?,
        ),
    ])
}

fn mailbox() -> Vec<u8> {
    let mut out = String::new();
    // 1–2. Netflix, welcome then receipt. 3. Amazon. 4. Ada, no row.
    push(
        &mut out,
        1,
        "accounts.netflix.com",
        "Netflix <hello@accounts.netflix.com>",
        MARA,
        "Welcome aboard",
        "Fri, 15 Mar 2019 00:00:00 +0000",
        "All Mail,Inbox,Category Updates",
        "",
        "",
    );
    push(
        &mut out,
        2,
        "info.mail.netflix.com",
        "Netflix <receipts@info.mail.netflix.com>",
        MARA,
        "Your receipt from us",
        "Sat, 02 Nov 2024 00:00:00 +0000",
        "All Mail,Inbox,Category Updates",
        "",
        "",
    );
    push(
        &mut out,
        3,
        "amazon.com",
        "Amazon <orders@amazon.com>",
        MARA,
        "Your order",
        "Thu, 01 Jun 2023 00:00:00 +0000",
        "All Mail,Inbox,Category Updates",
        "",
        "",
    );
    push(
        &mut out,
        4,
        "example.com",
        "Ada Pell <ada.pell@example.com>",
        MARA,
        "Lunch Thursday?",
        "Thu, 01 Jun 2023 12:00:00 +0000",
        "All Mail,Inbox,Category Personal",
        "",
        "",
    );
    // 5–6. Bright Loom, two bland notes. The row appears on the second.
    push(
        &mut out,
        5,
        "mail.bright-loom.test",
        "Bright Loom <hello@mail.bright-loom.test>",
        MARA,
        "Hello",
        "Sat, 01 Jan 2022 00:00:00 +0000",
        "All Mail,Inbox",
        "Return-Path: <bounce@sendgrid.net>\n",
        "",
    );
    push(
        &mut out,
        6,
        "bright-loom.test",
        "Bright Loom <news@bright-loom.test>",
        MARA,
        "A note",
        "Sat, 31 Dec 2022 00:00:00 +0000",
        "All Mail,Inbox",
        "Return-Path: <bounce@sendgrid.net>\n",
        "",
    );
    push(
        &mut out,
        7,
        "member.netflix.com",
        "Netflix <news@member.netflix.com>",
        MARA,
        "New episodes this week",
        "Mon, 20 Jan 2025 00:00:00 +0000",
        "All Mail,Inbox,Category Promotions,\"Shows, saved\"",
        "",
        "",
    );
    push(
        &mut out,
        8,
        "github.com",
        "GitHub <noreply@github.com>",
        MARA,
        "Verify your email address",
        "Wed, 02 Feb 2022 00:00:00 +0000",
        "All Mail,Spam",
        "",
        "",
    );
    push(
        &mut out,
        9,
        "paypal.com",
        "PayPal <service@paypal.com>",
        MARA,
        "Your statement is ready",
        "Mon, 15 Jan 2024 00:00:00 +0000",
        "All Mail,Trash,Category Updates",
        "",
        "Card 4242",
    );
    push(
        &mut out,
        10,
        "spotify.com",
        "Spotify <no-reply@spotify.com>",
        MARA,
        "Your subscription",
        "Sun, 08 Aug 2021 00:00:00 +0000",
        "All Mail,Inbox,Category Updates",
        "",
        "",
    );
    push_sent(
        &mut out,
        11,
        "support@spotify.com",
        "A song will not play",
        "Mon, 09 Aug 2021 00:00:00 +0000",
        "",
    );
    push(
        &mut out,
        12,
        "linkedin.com",
        "LinkedIn <messages-noreply@linkedin.com>",
        MARA,
        "=?utf-8?Q?Finish_your_sign-up?=",
        "Sat, 05 May 2018 00:00:00 +0000",
        "All Mail,Inbox,Category Social",
        "",
        "",
    );
    push(
        &mut out,
        13,
        "billing.first-harbor-bank.test",
        "First Harbor Bank <billing@billing.first-harbor-bank.test>",
        MARA,
        "Invoice TEST-1001",
        "Wed, 01 Apr 2020 00:00:00 +0000",
        "All Mail,Inbox,Category Updates",
        "",
        "",
    );
    push(
        &mut out,
        14,
        "security.first-harbor-bank.test",
        "First Harbor Bank <alerts@security.first-harbor-bank.test>",
        MARA,
        "Security notice",
        "Thu, 02 Apr 2020 00:00:00 +0000",
        "All Mail,Inbox,Category Updates",
        "",
        "",
    );
    push(
        &mut out,
        15,
        "first-harbor-bank.test",
        "First Harbor Bank <branch@first-harbor-bank.test>",
        MARA,
        "Hello from your branch",
        "Fri, 03 Apr 2020 00:00:00 +0000",
        "All Mail,Inbox",
        "",
        "The word receipt is only here. Code 028610",
    );
    push_sent(
        &mut out,
        16,
        "permits@city-permits.gov.test",
        "Question about a form",
        "Fri, 01 Dec 2023 00:00:00 +0000",
        "XX000000T",
    );
    push(
        &mut out,
        17,
        "greenleaf-clinic.test",
        "Greenleaf Clinic <notes@greenleaf-clinic.test>",
        MARA,
        "March hours",
        "Mon, 11 Mar 2024 00:00:00 +0000",
        "All Mail,Inbox",
        "List-Id: \"Greenleaf Clinic\" <notes.greenleaf-clinic.test>\n\
         List-Unsubscribe: <mailto:unsub@greenleaf-clinic.test>, <https://greenleaf-clinic.test/unsub>\n",
        "",
    );
    push(
        &mut out,
        18,
        "harbor-weekly.test",
        "Harbor Weekly <weekly@harbor-weekly.test>",
        MARA,
        "This week on the water",
        "Sun, 01 Jun 2025 00:00:00 +0000",
        "All Mail,Inbox,Category Promotions",
        "Return-Path: <bounce@substack.com>\n\
         List-Id: \"Harbor Weekly\" <weekly.harbor-weekly.test>\n\
         List-Unsubscribe: <https://harbor-weekly.test/unsubscribe>\n\
         List-Unsubscribe-Post: List-Unsubscribe=One-Click\n",
        "",
    );
    push(
        &mut out,
        19,
        "north-post.test",
        "North Post <hello@north-post.test>",
        MARA,
        "A note from the shop",
        "",
        "All Mail,Inbox",
        "Return-Path: <bounce@mailchimp.com>\n\
         List-Id: \"North Post\" <news.north-post.list-id.mailchimp.com>\n",
        "",
    );
    push(
        &mut out,
        20,
        "mailchimp.com",
        "Blue Kettle <news@mailchimp.com>",
        MARA,
        "A note from the kettle",
        "",
        "All Mail,Inbox",
        "Reply-To: Greenleaf <hello@blue-kettle.test>\n\
         List-Id: \"Blue Kettle\" <kettle.mailchimp.com>\n",
        "",
    );
    push(
        &mut out,
        21,
        "lane-and-co.test",
        "Lane and Co <ship@lane-and-co.test>",
        MARA,
        "Shipping update",
        "Sun, 07 Jul 2024 00:00:00 +0000",
        "All Mail,Inbox,Category Updates",
        "",
        "",
    );
    push(
        &mut out,
        22,
        "oak-and-ore.test",
        "Oak and Ore <shop@oak-and-ore.test>",
        MARA,
        "Your order and shipping",
        "Fri, 03 Mar 2023 00:00:00 +0000",
        "All Mail,Inbox,Category Updates",
        "",
        "",
    );
    push(
        &mut out,
        23,
        "key-locker.test",
        "Key Locker <alerts@key-locker.test>",
        MARA,
        "Password changed",
        "",
        "All Mail,Inbox",
        "",
        "",
    );
    push(
        &mut out,
        24,
        "mercado-caja.test",
        "Mercado Caja <caja@mercado-caja.test>",
        MARA,
        "=?iso-8859-1?Q?Your_receipt_for_caf=E9?=",
        "",
        "All Mail,Inbox",
        "",
        "",
    );
    let clock = [
        (
            25,
            "clock-shop.test",
            "Hello",
            "Thu, 01 Jan 1970 00:00:00 +0000",
        ),
        (
            26,
            "clock-shop.test",
            "A note",
            "Sat, 03 Oct 2026 16:00:00 +1000",
        ),
        (
            27,
            "mail.clock-shop.test",
            "Hours",
            "Mon, 05 Oct 2026 10:00:00 +1100",
        ),
        (
            28,
            "clock-shop.test",
            "A visit",
            "Sun, 01 Nov 2026 12:00:00 -0400",
        ),
        (
            29,
            "mail.clock-shop.test",
            "Still here",
            "Tue, 01 Jan 2030 00:00:00 +0000",
        ),
    ];
    for (n, host, subject, date) in clock {
        let from = format!("Clock Shop <clock@{host}>");
        push(
            &mut out,
            n,
            host,
            &from,
            MARA,
            subject,
            date,
            "All Mail,Inbox",
            "",
            "",
        );
    }
    push_sent(
        &mut out,
        30,
        "billing@acme-billing.test",
        "Please send the papers",
        "Tue, 01 Oct 2024 00:00:00 +0000",
        "",
    );
    push_sent(
        &mut out,
        31,
        "nia.okonkwo@acme-widgets.test",
        "The Tuesday notes",
        "",
        "",
    );
    push_sent(
        &mut out,
        32,
        "jonas.berg@example.org",
        "The photos",
        "Wed, 02 Oct 2024 00:00:00 +0000",
        "",
    );
    push_sent(
        &mut out,
        33,
        "jonas.berg@example.org",
        "See you soon",
        "Thu, 03 Oct 2024 00:00:00 +0000",
        "",
    );
    push(
        &mut out,
        34,
        "quiet-press.test",
        "Quiet Press <news@quiet-press.test>",
        MARA,
        "Hi",
        "Fri, 04 Oct 2024 00:00:00 +0000",
        "All Mail,Inbox",
        "",
        "welcome",
    );
    push(
        &mut out,
        35,
        "lone-clip.test",
        "Lone Clip <clips@lone-clip.test>",
        MARA,
        "Hi",
        "Sat, 05 Oct 2024 00:00:00 +0000",
        "All Mail,Inbox",
        "Content-Type: application/pdf; name=\"receipt.pdf\"\n\
         Content-Disposition: attachment; filename=\"receipt.pdf\"\n\
         Content-Transfer-Encoding: base64\n",
        "",
    );
    out.into_bytes()
}

fn push_sent(out: &mut String, n: u32, to_addr: &str, subject: &str, date: &str, body_extra: &str) {
    let to = if to_addr.contains("jonas") {
        format!("Jonas Berg <{to_addr}>")
    } else if to_addr.contains("nia") {
        format!("Nia Okonkwo <{to_addr}>")
    } else {
        to_addr.to_owned()
    };
    push(
        out,
        n,
        "gmail.test",
        MARA,
        &to,
        subject,
        date,
        "Sent",
        "",
        body_extra,
    );
}

#[allow(clippy::too_many_arguments)]
fn push(
    out: &mut String,
    n: u32,
    from_host: &str,
    from: &str,
    to: &str,
    subject: &str,
    date: &str,
    labels: &str,
    extra: &str,
    body_extra: &str,
) {
    let date_line = if date.is_empty() {
        String::new()
    } else {
        format!("Date: {date}\n")
    };
    let extra_body = if body_extra.is_empty() {
        String::new()
    } else {
        format!("{body_extra}\n")
    };
    out.push_str(&format!(
        "From notes@{from_host} Mon Oct 28 00:00:00 2026\n\
         From: {from}\n\
         To: {to}\n\
         Subject: {subject}\n\
         {date_line}\
         Message-ID: <{n}@gmail.test>\n\
         X-Synthetic-Seed: {seed}\n\
         X-Gmail-Labels: {labels}\n\
         {extra}\
         \n\
         DLPH-CANARY-BODY-{n}\n\
         {extra_body}\
         \n",
        seed = DEFAULT_SEED,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use freeorbit_plugin_api::JobRun;
    use freeorbit_uplink::{read_scan, read_takeout, scan_status, FILE_KEY};

    use crate::open;

    fn scanned(pause_after: Option<u64>) -> (tempfile::TempDir, freeorbit_core::Core) {
        let dir = tempfile::tempdir().unwrap();
        let core = open(dir.path()).unwrap();
        core.install(freeorbit_uplink::ID, &[]).unwrap();
        let path = dir.path().join("Takeout-d17.zip");
        let built = build();
        crate::uplink::takeout::write_zip(&built, &path).unwrap();
        let before = std::fs::read(&path).unwrap();
        core.note_file(freeorbit_uplink::ID, FILE_KEY, &path)
            .unwrap();
        let ctx = core.context(freeorbit_uplink::ID).unwrap();
        read_takeout(&ctx, &mut || false).unwrap();
        let calls = std::cell::Cell::new(0u64);
        let run = read_scan(&ctx, &mut || match pause_after {
            Some(n) => {
                let call = calls.get();
                calls.set(call + 1);
                call > n
            }
            None => false,
        })
        .unwrap();
        if pause_after.is_some() {
            assert_eq!(run, JobRun::Paused);
        } else {
            assert_eq!(run, JobRun::Finished);
        }
        assert_eq!(std::fs::read(&path).unwrap(), before);
        (dir, core)
    }

    /// Scan this archive, as `scanned` scans D17.
    fn scanned_built(built: &Built) -> (tempfile::TempDir, freeorbit_core::Core) {
        let dir = tempfile::tempdir().unwrap();
        let core = open(dir.path()).unwrap();
        core.install(freeorbit_uplink::ID, &[]).unwrap();
        let path = dir.path().join("Takeout-variant.zip");
        crate::uplink::takeout::write_zip(built, &path).unwrap();
        core.note_file(freeorbit_uplink::ID, FILE_KEY, &path)
            .unwrap();
        let ctx = core.context(freeorbit_uplink::ID).unwrap();
        read_takeout(&ctx, &mut || false).unwrap();
        assert_eq!(read_scan(&ctx, &mut || false).unwrap(), JobRun::Finished);
        (dir, core)
    }

    fn from_mail(core: &freeorbit_core::Core, org: &str) -> Option<(String, String)> {
        let ctx = core.context(freeorbit_uplink::ID).unwrap();
        freeorbit_uplink::service_guide(&ctx, org)
            .unwrap()
            .from_mail
            .map(|mail| (mail.link, mail.date))
    }

    #[test]
    fn the_scan_keeps_each_services_unsubscribe_link_https_first() {
        // GM-16: unsub-https-with-post, unsub-mailto-and-https, unsub-none-in-mail.
        let (_dir, core) = scanned(None);
        let link = |org: &str| from_mail(&core, org).map(|(link, _)| link);
        assert_eq!(
            from_mail(&core, "harbor-weekly.test"),
            Some((
                "https://harbor-weekly.test/unsubscribe".to_owned(),
                "2025-06-01".to_owned()
            ))
        );
        assert_eq!(
            link("greenleaf-clinic.test").as_deref(),
            Some("https://greenleaf-clinic.test/unsub")
        );
        assert_eq!(link("first-harbor-bank.test"), None);
        assert_eq!(link("city-permits.gov.test"), None);
    }

    #[test]
    fn the_suggestion_puts_the_most_mail_first_in_a_category() {
        // GM-15, D17: Clock Shop (5) above Bright Loom (2) in Unsorted.
        let (_dir, core) = scanned(None);
        let ctx = core.context(freeorbit_uplink::ID).unwrap();
        let status = scan_status(&ctx, None).unwrap();
        let place = |org: &str| {
            let row = status
                .services
                .iter()
                .find(|row| row.organization == org)
                .unwrap();
            (row.group_position, row.position)
        };
        assert_eq!(place("clock-shop.test").0, place("bright-loom.test").0);
        assert!(place("clock-shop.test") < place("bright-loom.test"));
    }

    #[test]
    fn each_unsubscribe_variant_offers_what_its_fixture_says() {
        let variants: std::collections::BTreeMap<_, _> =
            unsubscribe_variants().unwrap().into_iter().collect();
        let scan = |name: &str| scanned_built(&variants[name]);
        let (_d, core) = scan("unsub-newest-lacks-link.zip");
        assert_eq!(
            from_mail(&core, "bright-loom.test"),
            Some((
                "https://bright-loom.test/unsub/2022-01-01".to_owned(),
                "2022-01-01".to_owned()
            )),
            "the newest mail that has a link gives it"
        );
        let (_d, core) = scan("unsub-newest-by-date.zip");
        assert_eq!(
            from_mail(&core, "clock-shop.test")
                .map(|(link, _)| link)
                .as_deref(),
            Some("https://clock-shop.test/unsub/29"),
            "by Date, not by place in the file; no Date is never the newest"
        );
        for name in [
            "unsub-bad-scheme-javascript.zip",
            "unsub-bad-scheme-http.zip",
        ] {
            let (_d, core) = scan(name);
            assert_eq!(from_mail(&core, "blue-kettle.test"), None, "{name}");
        }
        let (_d, core) = scan("scan-list-unsubscribe-only.zip");
        assert_eq!(
            from_mail(&core, "list-only.test")
                .map(|(link, _)| link)
                .as_deref(),
            Some("mailto:leave@list-only.test")
        );
    }

    fn kinds(core: &freeorbit_core::Core, org: &str) -> Vec<String> {
        let ctx = core.context(freeorbit_uplink::ID).unwrap();
        let status = scan_status(&ctx, None).unwrap();
        let row = status
            .services
            .iter()
            .find(|row| row.organization == org)
            .unwrap_or_else(|| panic!("no row {org}; have {status:?}"));
        row.kinds.clone()
    }

    #[test]
    fn the_scan_finds_the_twenty_organizations() {
        let (dir, core) = scanned(None);
        let ctx = core.context(freeorbit_uplink::ID).unwrap();
        let status = scan_status(&ctx, None).unwrap();
        assert_eq!(status.services.len(), 20, "{status:?}");
        let have: Vec<_> = status
            .services
            .iter()
            .map(|row| format!("{} ×{}", row.organization, row.count))
            .collect::<Vec<_>>();
        let row = |org: &str| {
            status
                .services
                .iter()
                .find(|row| row.organization == org)
                .unwrap_or_else(|| panic!("no row {org}; have {have:?}"))
                .clone()
        };
        let netflix = row("netflix.com");
        assert_eq!(netflix.name, "Netflix");
        assert_eq!(netflix.category, "Subscriptions");
        assert_eq!(netflix.count, 3);
        assert_eq!(
            netflix.kinds,
            vec!["welcome".to_owned(), "receipt".to_owned()]
        );
        assert_eq!(netflix.earliest.as_deref(), Some("2019-03-15"));
        assert_eq!(netflix.latest.as_deref(), Some("2025-01-20"));
        let amazon = row("amazon.com");
        assert_eq!((amazon.count, amazon.kinds), (1, vec!["order".to_owned()]));
        assert_eq!(row("github.com").name, "GitHub");
        assert_eq!(row("github.com").category, "Work");
        assert_eq!(row("github.com").kinds, vec!["verify".to_owned()]);
        assert_eq!(row("paypal.com").name, "PayPal");
        assert_eq!(row("paypal.com").category, "Finance");
        assert_eq!(row("paypal.com").kinds, vec!["statement".to_owned()]);
        assert_eq!(
            row("spotify.com").kinds,
            vec!["subscription".to_owned(), "you wrote to them".to_owned()]
        );
        assert_eq!(row("linkedin.com").name, "LinkedIn");
        assert_eq!(row("linkedin.com").category, "Social");
        assert_eq!(row("linkedin.com").kinds, vec!["sign-up".to_owned()]);
        assert_eq!(row("amazon.com").category, "Shopping");
        assert_eq!(row("spotify.com").category, "Subscriptions");
        assert_eq!(row("first-harbor-bank.test").category, "Finance");
        assert_eq!(row("city-permits.gov.test").category, "Unsorted");
        assert_eq!(row("greenleaf-clinic.test").category, "Newsletters");
        assert_eq!(row("blue-kettle.test").category, "Newsletters");
        assert_eq!(row("bright-loom.test").category, "Unsorted");
        assert_eq!(row("lane-and-co.test").category, "Shopping");
        assert_eq!(row("key-locker.test").category, "Unsorted");
        assert_eq!(row("acme-widgets.test").category, "Unsorted");
        assert_eq!(status.order, freeorbit_uplink::ListOrder::Suggested);
        assert!(
            row("first-harbor-bank.test").group_position < row("lane-and-co.test").group_position
        );
        assert!(
            row("first-harbor-bank.test").group_position
                < row("greenleaf-clinic.test").group_position
        );
        let bank = row("first-harbor-bank.test");
        assert_eq!(bank.count, 3);
        assert_eq!(
            bank.kinds,
            vec!["security".to_owned(), "invoice".to_owned()]
        );
        assert_eq!(bank.earliest.as_deref(), Some("2020-04-01"));
        assert_eq!(bank.latest.as_deref(), Some("2020-04-03"));
        // The spec names city-permits.gov.test, and the row keeps that name
        // although the suffix list does not know gov.test (E2E-029).
        let permits = row("city-permits.gov.test");
        assert_eq!(permits.count, 1);
        assert_eq!(permits.kinds, vec!["you wrote to them".to_owned()]);
        assert_eq!(permits.earliest.as_deref(), Some("2023-12-01"));
        assert_eq!(
            row("greenleaf-clinic.test").kinds,
            vec!["newsletter".to_owned()]
        );
        let harbor = row("harbor-weekly.test");
        assert_eq!(harbor.name, "Harbor Weekly");
        assert_eq!(harbor.kinds, vec!["newsletter".to_owned()]);
        assert_eq!(row("north-post.test").name, "North Post");
        assert_eq!(row("north-post.test").earliest, None);
        assert_eq!(row("blue-kettle.test").name, "Blue Kettle");
        let loom = row("bright-loom.test");
        assert_eq!(loom.count, 2);
        assert!(loom.kinds.is_empty());
        assert_eq!(row("lane-and-co.test").kinds, vec!["shipping".to_owned()]);
        assert_eq!(
            row("oak-and-ore.test").kinds,
            vec!["order".to_owned(), "shipping".to_owned()]
        );
        assert_eq!(row("key-locker.test").kinds, vec!["security".to_owned()]);
        assert_eq!(row("mercado-caja.test").kinds, vec!["receipt".to_owned()]);
        let clock = row("clock-shop.test");
        assert_eq!(clock.count, 5);
        assert!(clock.kinds.is_empty());
        assert_eq!(clock.earliest.as_deref(), Some("1970-01-01"));
        assert_eq!(clock.latest.as_deref(), Some("2030-01-01"));
        assert_eq!(
            row("acme-billing.test").kinds,
            vec!["you wrote to them".to_owned()]
        );
        assert_eq!(
            row("acme-widgets.test").kinds,
            vec!["you wrote to them".to_owned()]
        );
        for absent in [
            "example.com",
            "example.org",
            "gov.test",
            "quiet-press.test",
            "lone-clip.test",
            "mailchimp.com",
            "sendgrid.net",
            "substack.com",
            "gmail.test",
        ] {
            assert!(
                status.services.iter().all(|row| row.organization != absent),
                "{absent}"
            );
        }
        let stored = std::fs::read(dir.path().join("plugins/uplink/plugin.sqlite")).unwrap();
        let stored = String::from_utf8_lossy(&stored);
        assert!(!stored.contains("DLPH-CANARY"));
        assert!(!stored.contains("4242"));
        assert!(!stored.contains("XX000000T"));
    }

    #[test]
    fn pausing_keeps_netflix_and_amazon_then_bright_loom() {
        let (_dir, early) = scanned(Some(4));
        let ctx = early.context(freeorbit_uplink::ID).unwrap();
        let status = scan_status(&ctx, None).unwrap();
        let orgs: Vec<_> = status
            .services
            .iter()
            .map(|row| row.organization.as_str())
            .collect();
        assert_eq!(orgs, vec!["netflix.com", "amazon.com"]);
        assert_eq!(
            kinds(&early, "netflix.com"),
            vec!["welcome".to_owned(), "receipt".to_owned()]
        );

        let (_dir, mid) = scanned(Some(6));
        let ctx = mid.context(freeorbit_uplink::ID).unwrap();
        let status = scan_status(&ctx, None).unwrap();
        let orgs: Vec<_> = status
            .services
            .iter()
            .map(|row| row.organization.as_str())
            .collect();
        assert_eq!(orgs, vec!["netflix.com", "amazon.com", "bright-loom.test"]);
    }

    #[test]
    fn the_dataset_catalog_places_the_enumerated_rows() {
        let (_dir, core) = scanned(None);
        let ctx = core.context(freeorbit_uplink::ID).unwrap();
        let status = scan_status(&ctx, None).unwrap();
        let merged = freeorbit_uplink::shipped_catalog().merge(&crate::uplink::local::catalog());
        let permits = status
            .services
            .iter()
            .find(|row| row.organization == "city-permits.gov.test")
            .unwrap();
        assert!(permits
            .domains
            .iter()
            .any(|domain| domain == "city-permits.gov.test"));
        for row in &status.services {
            let placed = freeorbit_uplink::place(
                &row.organization,
                &row.name,
                &row.kinds,
                &row.domains,
                &row.addresses,
                &merged,
            );
            assert_eq!(
                placed.category.label(),
                expected_category(&row.organization),
                "{}",
                row.organization
            );
        }
        let clinic = freeorbit_uplink::place(
            "greenleaf-clinic.test",
            "Greenleaf Clinic",
            &["newsletter".into()],
            &["greenleaf-clinic.test".into()],
            &[],
            &merged,
        );
        assert_eq!(clinic.name, "Greenleaf Clinic");
        assert_eq!(clinic.category.label(), "Health");
    }

    fn expected_category(org: &str) -> &'static str {
        match org {
            "netflix.com" => "Subscriptions",
            "amazon.com" => "Shopping",
            "github.com" => "Work",
            "paypal.com" => "Finance",
            "spotify.com" => "Subscriptions",
            "linkedin.com" => "Social",
            "first-harbor-bank.test" => "Finance",
            "city-permits.gov.test" => "Government",
            "greenleaf-clinic.test" => "Health",
            "harbor-weekly.test" => "Newsletters",
            "north-post.test" => "Newsletters",
            "blue-kettle.test" => "Shopping",
            "bright-loom.test" => "Shopping",
            "lane-and-co.test" => "Shopping",
            "oak-and-ore.test" => "Shopping",
            "key-locker.test" => "Unsorted",
            "mercado-caja.test" => "Shopping",
            "clock-shop.test" => "Unsorted",
            "acme-billing.test" => "Work",
            "acme-widgets.test" => "Work",
            other => panic!("no expected category for {other}"),
        }
    }
}
