//! DS-GM-29's own messages: F1 to F16, the one subscription mail added to S5,
//! and the mail that makes no row (`discover/data.md`). Each carries a
//! `DLPH-D29-` marker, and a canary in its subject, address, and body (R-GM-21,
//! R-GM-101). Kind words sit only in subjects, except F7's, which sit beside a
//! body canary (R-GM-103). F2 and F4 come through bulk platforms.

use super::mbox::{base, canary_address, finish, from_org, listed, sent, via, Mail};
use crate::checklist_mailbox::{Stamp, MARA};

fn on(year: i64, month: u32, day: u32) -> Stamp {
    Stamp::new(year, month, day, 9, 30, 600)
}

/// The day `add` months after `year`-`month`, so a row's mail spans the
/// months its table gives (GM-15.7's recency and span).
fn month_on(year: i64, month: u32, add: usize, day: u32) -> Stamp {
    let index = year * 12 + i64::from(month) - 1 + add as i64;
    on(index / 12, (index % 12) as u32 + 1, day)
}

const INBOX: &str = "All Mail,Inbox,Category Updates";

/// F1: 9 statements; the oldest is 2010 in Sydney, not 2009.
fn f1() -> Vec<Mail> {
    let mut out = Vec::new();
    let f1 = [
        Stamp::new(2009, 12, 31, 14, 0, 0),
        on(2012, 3, 5),
        on(2014, 6, 10),
        on(2016, 9, 15),
        on(2018, 2, 20),
        on(2020, 7, 25),
        on(2022, 11, 28),
        on(2024, 4, 4),
        on(2026, 10, 6),
    ];
    for (n, date) in f1.into_iter().enumerate() {
        out.push(from_org(
            "F1",
            n + 1,
            "Ledgerline",
            "statements",
            "ledgerline.test",
            "Your Ledgerline statement is ready",
            date,
            INBOX,
        ));
    }
    out
}

/// F2: orders and shipping through SendGrid.
fn f2() -> Vec<Mail> {
    let mut out = Vec::new();
    for n in 1..=7 {
        let subject = if n <= 4 {
            "Your order is confirmed"
        } else {
            "Your parcel has shipped"
        };
        let mut mail = from_org(
            "F2",
            n,
            "Parcel Post",
            "orders",
            "parcelpost.test",
            subject,
            month_on(2024, 3, (n - 1) * 31 / 6, 12),
            INBOX,
        );
        via(&mut mail, "sendgrid.net");
        out.push(mail);
    }
    out
}

/// F3: three domains under one registrable domain, one row.
fn f3() -> Vec<Mail> {
    let mut out = Vec::new();
    let f3 = ["tunebox.test", "billing.tunebox.test", "news.tunebox.test"];
    for n in 1..=12 {
        let subject = if n % 2 == 0 {
            "Your Tunebox subscription renews soon"
        } else {
            "Thanks for your subscription"
        };
        out.push(from_org(
            "F3",
            n,
            "Tunebox",
            "hello",
            f3[n % 3],
            subject,
            month_on(2023, 1, (n - 1) * 19 / 11, 3),
            INBOX,
        ));
    }
    out
}

/// F4: a newsletter through an unknown platform, with list headers.
fn f4() -> Vec<Mail> {
    let mut out = Vec::new();
    for n in 1..=20 {
        let mut mail = from_org(
            "F4",
            n,
            "The Riverside Gazette",
            "news",
            "riverside-gazette.test",
            &format!("The Riverside Gazette, issue {n}"),
            month_on(2014, 2, (n - 1) * 4, 7),
            "All Mail,Inbox,Category Promotions",
        );
        listed(
            &mut mail,
            "\"The Riverside Gazette\" <news.riverside-gazette.test>",
            &format!(
                "<https://riverside-gazette.test/unsub/DLPH-D29-F4-{n}>, <mailto:leave@riverside-gazette.test>"
            ),
        );
        via(&mut mail, "blastmail.test");
        out.push(mail);
    }
    out
}

/// F5: kinds that disagree.
fn f5() -> Vec<Mail> {
    let mut out = Vec::new();
    for (n, subject) in [
        "Invoice 5001",
        "Invoice 5002",
        "Your order 7001",
        "Your order 7002",
    ]
    .into_iter()
    .enumerate()
    {
        out.push(from_org(
            "F5",
            n + 1,
            "Mixed Signals",
            "accounts",
            "mixed-signals.test",
            subject,
            month_on(2025, 12, n * 2 / 3, 14),
            INBOX,
        ));
    }
    out
}

/// F6: the four neutral kinds only.
fn f6() -> Vec<Mail> {
    let mut out = Vec::new();
    for (n, subject) in [
        "Finish your sign-up",
        "Welcome to Welcomely",
        "Verify your email address",
        "Reset your password",
        "Welcome back",
        "Verify your new device",
    ]
    .into_iter()
    .enumerate()
    {
        out.push(from_org(
            "F6",
            n + 1,
            // A person's name and a name canary, never sent (R-GM-241).
            NAME_CANARY_F6,
            "hello",
            "welcomely.test",
            subject,
            month_on(2026, 5, n * 4 / 5, 1),
            INBOX,
        ));
    }
    out
}

/// F7: "invoice" only in bodies, beside the body canary (R-GM-103).
fn f7() -> Vec<Mail> {
    let mut out = Vec::new();
    for (n, subject) in ["A note from Quietco", "Following up", "One more thing"]
        .into_iter()
        .enumerate()
    {
        let mut mail = from_org(
            "F7",
            n + 1,
            "Quietco",
            "billing",
            "quietco.test",
            subject,
            month_on(2019, 2, n * 3, 9),
            INBOX,
        );
        mail.body.push(
            format!(
                "Your invoice is attached. DLPH-D29-CANARY-BODY-F7-{}",
                n + 1
            )
            .into_bytes(),
        );
        out.push(mail);
    }
    out
}

/// F8: one mail Mara wrote.
fn f8() -> Vec<Mail> {
    let mut out = Vec::new();
    out.push(sent(
        Some("F8"),
        "F8-1",
        "harbourview-lettings.test",
        &format!(
            "Harbourview Lettings <{}>",
            canary_address("support", "harbourview-lettings.test", "F8-1")
        ),
        "Viewing on Saturday",
        on(2026, 3, 16),
        "All Mail,Sent",
    ));
    out
}

/// F9: statements with the neutral welcome and password.
fn f9() -> Vec<Mail> {
    let mut out = Vec::new();
    for (n, subject) in [
        "Your statement is ready",
        "Your statement is ready",
        "Your statement is ready",
        "Your statement is ready",
        "Welcome to Kindred Savings",
        "Your password was changed",
    ]
    .into_iter()
    .enumerate()
    {
        out.push(from_org(
            "F9",
            n + 1,
            "Kindred Savings",
            "notices",
            "kindred-savings.test",
            subject,
            month_on(2017, 3, n * 18 / 5, 2),
            INBOX,
        ));
    }
    out
}

/// F10: Gmail's Social label, and no kind.
fn f10() -> Vec<Mail> {
    let mut out = Vec::new();
    for n in 1..=5 {
        out.push(from_org(
            "F10",
            n,
            NAME_CANARY_F10,
            "notify",
            "chorus.test",
            "New activity on Chorus",
            month_on(2025, 12, (n - 1) * 10 / 4, 20),
            "All Mail,Inbox,Category Social",
        ));
    }
    out
}

/// F11: receipts with list headers: Shopping against Newsletters.
fn f11() -> Vec<Mail> {
    let mut out = Vec::new();
    for n in 1..=2 {
        let mut mail = from_org(
            "F11",
            n,
            "Brightcart",
            "receipts",
            "brightcart.test",
            "Your receipt from Brightcart",
            month_on(2024, 6, n - 1, 11),
            INBOX,
        );
        listed(
            &mut mail,
            "\"Brightcart deals\" <deals.brightcart.test>",
            &format!("<https://brightcart.test/unsub/DLPH-D29-F11-{n}>"),
        );
        out.push(mail);
    }
    out
}

/// Display names that hold a person's name and a name canary, on rows
/// Suggest categories may send (R-GM-241). The scan names a row by its
/// domain label or list, so neither is ever sent or stored.
pub const NAME_CANARY_F6: &str = "Ines Varga at Welcomely DLPH-D24-CANARY-NAME-1";
pub const NAME_CANARY_F10: &str = "Theo Brandt from Chorus DLPH-D24-CANARY-NAME-2";

/// F12's part with more mail, which `tiny-early` leaves out (GM-43).
pub const F12_FIRST_HOST: &str = "orbitfare.test";

/// F12: one organization under two endings, one row (GM-43).
fn f12() -> Vec<Mail> {
    let mut out = Vec::new();
    for n in 1..=10 {
        let subject = if n <= 6 {
            "Your order is confirmed"
        } else {
            "Your trip has shipped"
        };
        out.push(from_org(
            "F12",
            n,
            "Orbitfare",
            "orders",
            F12_FIRST_HOST,
            subject,
            month_on(2018, 4, (n - 1) * 102 / 9, 5),
            INBOX,
        ));
    }
    for n in 1..=4 {
        out.push(from_org(
            "F12",
            10 + n,
            "Orbitfare",
            "receipts",
            "orbitfare.invalid",
            "Your receipt from Orbitfare",
            month_on(2024, 2, (n - 1) * 13 / 3, 5),
            INBOX,
        ));
    }
    out
}

/// F13 and F14: two lists with one name and different labels, kept apart (GM-43.2).
fn f13_f14() -> Vec<Mail> {
    let mut out = Vec::new();
    for (row, host, count, start, months) in [
        ("F13", "tidewater.test", 6, (2026, 1), 9),
        ("F14", "bayside-press.test", 3, (2026, 4), 5),
    ] {
        for n in 1..=count {
            let mut mail = from_org(
                row,
                n,
                "Harbour Weekly",
                "news",
                host,
                "This week in the harbour",
                month_on(start.0, start.1, (n - 1) * months / (count - 1), 8),
                INBOX,
            );
            listed(
                &mut mail,
                &format!("\"Harbour Weekly\" <weekly.{host}>"),
                &format!("<https://{host}/unsub/DLPH-D29-{row}-{n}>"),
            );
            out.push(mail);
        }
    }
    out
}

/// F15 and F16: one label under two endings with different names, kept apart (GM-43.2).
fn f15_f16() -> Vec<Mail> {
    let mut out = Vec::new();
    for n in 1..=4 {
        let mut mail = from_org(
            "F15",
            n,
            "Pillar Digest",
            "digest",
            "pillar.test",
            "The Pillar Digest",
            month_on(2025, 12, (n - 1) * 8 / 3, 9),
            INBOX,
        );
        listed(
            &mut mail,
            "\"Pillar Digest\" <digest.pillar.test>",
            &format!("<https://pillar.test/unsub/DLPH-D29-F15-{n}>"),
        );
        out.push(mail);
    }
    for (n, month) in [(1, 2), (2, 6)] {
        out.push(from_org(
            "F16",
            n,
            "Pillar Supply",
            "receipts",
            "pillar.invalid",
            "Your receipt",
            on(2026, month, 9),
            INBOX,
        ));
    }
    out
}

/// F1 to F16, as the table in `discover/data.md` gives them.
pub fn rows() -> Vec<Mail> {
    [
        f1(),
        f2(),
        f3(),
        f4(),
        f5(),
        f6(),
        f7(),
        f8(),
        f9(),
        f10(),
        f11(),
        f12(),
        f13_f14(),
        f15_f16(),
    ]
    .concat()
}

/// The one subscription mail DS-GM-29 adds to S5, Etsy.
pub fn etsy_subscription() -> Mail {
    from_org(
        "S5",
        1,
        "Etsy",
        "transaction",
        "etsy.com",
        "Your subscription to Etsy Plus",
        on(2025, 3, 3),
        "All Mail,Inbox,Category Updates",
    )
}

const ZOE: &str = "=?UTF-8?Q?Zo=C3=AB_=C3=91=C3=BA=C3=B1ez-G=C3=B3mez?=";

/// The mail that makes no row: Ada, Mara to Zoë, Moonbeam, and Mara to herself.
pub fn not_rows() -> Vec<Mail> {
    let mut out = Vec::new();
    let tag = "N-ada-1";
    let address = canary_address("ada.brennan", "example.com", tag);
    let mut ada = base(
        tag,
        None,
        "example.com",
        &address,
        "Catching up",
        Some(on(2024, 6, 1)),
    );
    ada.headers = vec![
        format!("From: Ada Brennan <{address}>").into_bytes(),
        format!("To: {MARA}").into_bytes(),
    ];
    finish(&mut ada, "All Mail,Inbox");
    out.push(ada);
    for (n, subject) in [
        "Photos from the trip",
        "Lunch next week",
        "Re: Lunch next week",
    ]
    .into_iter()
    .enumerate()
    {
        let tag = format!("N-zoe-{}", n + 1);
        let to = format!(
            "{ZOE} <{}>",
            canary_address("zoe.nunez", "example.org", &tag)
        );
        out.push(sent(
            None,
            &tag,
            "example.org",
            &to,
            subject,
            on(2025, 1 + n as u32, 5),
            "All Mail,Sent",
        ));
    }
    let tag = "N-moonbeam-1";
    let address = canary_address("moonbeam", "example.net", tag);
    let mut moonbeam = base(
        tag,
        None,
        "example.net",
        &address,
        "Re: dinner",
        Some(on(2025, 9, 9)),
    );
    moonbeam.headers = vec![
        format!("From: Moonbeam <{address}>").into_bytes(),
        format!("To: {MARA}").into_bytes(),
    ];
    finish(&mut moonbeam, "All Mail,Inbox");
    out.push(moonbeam);
    out.push(sent(
        None,
        "N-self-1",
        "gmail.test",
        MARA,
        "Note to self",
        on(2026, 2, 2),
        "All Mail,Inbox,Sent",
    ));
    out
}
