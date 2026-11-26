use super::*;

/// Sydney on the test states' today.
fn sydney() -> Clock {
    Clock::fixed("Australia/Sydney", "2026-11-13").unwrap()
}

/// One message folded in, read in Sydney.
fn absorb(orgs: &mut BTreeMap<String, Org>, headers: &[(String, String)]) {
    super::absorb(orgs, headers, &sydney());
}

fn from(host: &str) -> Vec<(String, String)> {
    vec![("from".to_owned(), format!("Sender <news@{host}>"))]
}

fn listed(date: Option<&str>, link: Option<&str>) -> Vec<(String, String)> {
    let mut headers = from("list.test");
    headers.push(("subject".to_owned(), "Weekly news".to_owned()));
    if let Some(date) = date {
        headers.push(("date".to_owned(), date.to_owned()));
    }
    if let Some(link) = link {
        headers.push(("list-unsubscribe".to_owned(), format!("<{link}>")));
    }
    headers
}

#[test]
fn the_newest_dated_mail_with_a_link_gives_the_unsubscribe_link() {
    let mut orgs = BTreeMap::new();
    absorb(
        &mut orgs,
        &listed(Some("2030-01-01"), Some("https://list.test/u/new")),
    );
    absorb(
        &mut orgs,
        &listed(Some("1970-01-01"), Some("https://list.test/u/old")),
    );
    absorb(
        &mut orgs,
        &listed(None, Some("https://list.test/u/undated")),
    );
    absorb(&mut orgs, &listed(Some("2031-01-01"), None));
    let kept = orgs["list.test"].unsubscribe.clone().unwrap();
    assert_eq!(kept.link, "https://list.test/u/new");
    assert_eq!(kept.date, "2030-01-01");
}

// GM-16.17, SEC-052
#[test]
fn a_link_to_another_site_is_offered_marked_and_spam_gives_none() {
    let mut orgs = BTreeMap::new();
    absorb(
        &mut orgs,
        &listed(Some("2030-01-01"), Some("https://evil.test/u")),
    );
    let kept = orgs["list.test"].unsubscribe.clone().unwrap();
    assert_eq!(kept.link, "https://evil.test/u");
    assert!(kept.off_site, "another host is marked");
    let mut orgs = BTreeMap::new();
    let mut spam = listed(Some("2030-01-02"), Some("https://list.test/u/spam"));
    spam.push(("x-gmail-labels".to_owned(), "All Mail,Spam".to_owned()));
    absorb(&mut orgs, &spam);
    assert!(
        orgs["list.test"].unsubscribe.is_none(),
        "Spam is not trusted"
    );
    absorb(
        &mut orgs,
        &listed(Some("2030-01-03"), Some("https://news.list.test/u")),
    );
    let kept = |orgs: &BTreeMap<String, Org>| orgs["list.test"].unsubscribe.clone().unwrap().link;
    assert_eq!(kept(&orgs), "https://news.list.test/u");
    assert!(!orgs["list.test"].unsubscribe.clone().unwrap().off_site);
    absorb(
        &mut orgs,
        &listed(Some("2030-01-04"), Some("https://us1.list-manage.com/u")),
    );
    assert_eq!(
        kept(&orgs),
        "https://us1.list-manage.com/u",
        "a mailing platform"
    );
}

fn mail(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect()
}

/// The scan's input classes, scan-message in `discover/scan.md` and
/// from-domain, message Origin missing or odd, and List header forms
/// in `formats.md` (GM-13, GM-16): each row's messages give these rows,
/// each with these kinds. Values are restated here, never stored.
// GM-13.1, GM-13.14
#[test]
fn each_scan_class_gives_its_rows() {
    type Rows = &'static [(&'static str, &'static [&'static str])];
    type Mail = Vec<(String, String)>;
    let rows: Vec<(&str, Vec<Mail>, Rows)> = vec![
        (
            "scan-message / Kind words not in English",
            ["Ihre Rechnung", "領収書", "Счёт"]
                .iter()
                .map(|subject| {
                    mail(&[
                        ("from", "Shop <billing@foreign-kind.test>"),
                        ("subject", subject),
                    ])
                })
                .collect(),
            &[("foreign-kind.test", &[])],
        ),
        (
            "scan-message / Looks like another service",
            vec![
                mail(&[
                    ("from", "\"Northbank\" <alerts@not-northbank.test>"),
                    ("subject", "Your receipt"),
                ]),
                mail(&[
                    ("from", "Alerts <alerts@n\u{3bf}rthbank.test>"),
                    ("subject", "Your receipt"),
                ]),
                mail(&[
                    ("from", "Alerts <alerts@xn--nrthbank-zdg.test>"),
                    ("subject", "Your receipt"),
                ]),
                mail(&[
                    ("from", "Alpha <hi@alpha-bakery.github.io>"),
                    ("subject", "Hello"),
                ]),
                mail(&[
                    ("from", "Beta <hi@beta-tools.github.io>"),
                    ("subject", "Hello"),
                ]),
            ],
            &[
                ("alpha-bakery.github.io", &[]),
                ("beta-tools.github.io", &[]),
                ("not-northbank.test", &["receipt"]),
                ("xn--nrthbank-zdg.test", &["receipt"]),
            ],
        ),
        (
            "scan-message / No one to make a row for",
            vec![mail(&[
                ("from", "Sender <noreply@sendgrid.net>"),
                ("subject", "Hello"),
            ])],
            &[],
        ),
        (
            "scan-message / Sent to mixed recipients",
            vec![mail(&[
                ("from", "Mara <mara.lindqvist@gmail.com>"),
                ("to", "Ada <ada@example.com>"),
                ("cc", "bookings@harbourview-lettings.test"),
                ("bcc", "Zo\u{eb} <zoe@example.org>"),
                ("x-gmail-labels", "Sent"),
            ])],
            // bookings@ is a team address, so the row also has wrote-team (D-GM-201).
            &[("harbourview-lettings.test", &["wrote", "wrote-team"])],
        ),
        (
            "scan-message / Gmail labels only",
            (0..3)
                .map(|_| {
                    mail(&[
                        ("from", "Deals <deals@labels-only.test>"),
                        ("subject", "Hello"),
                        ("x-gmail-labels", "Inbox,Category Promotions"),
                    ])
                })
                .collect(),
            &[("labels-only.test", &[])],
        ),
        (
            "from-domain / One domain, two forms",
            vec![
                mail(&[("from", "B\u{fc}cher <news@b\u{fc}cher.test>")]),
                mail(&[("from", "B\u{fc}cher <news@xn--bcher-kva.test>")]),
                mail(&[("from", "Netflix <info@NETFLIX.COM>")]),
                mail(&[("from", "Netflix <info@netflix.com>")]),
            ],
            &[("netflix.com", &[]), ("xn--bcher-kva.test", &[])],
        ),
        (
            "message / Origin missing or odd",
            vec![
                mail(&[("reply-to", "Help <help@reply-only.test>")]),
                mail(&[("list-id", "\"List Only\" <news.list-only.test>")]),
                mail(&[("sender", "bulk@sender-only.test")]),
            ],
            &[
                ("list-only.test", &["newsletter"]),
                ("reply-only.test", &[]),
            ],
        ),
        (
            "message / List header forms",
            vec![
                mail(&[
                    ("from", "A <a@list-id.test>"),
                    ("list-id", "<news.list-id.test>"),
                ]),
                mail(&[
                    ("from", "B <b@list-unsub.test>"),
                    ("list-unsubscribe", "<https://list-unsub.test/u>"),
                ]),
                mail(&[
                    ("from", "C <c@list-post.test>"),
                    ("list-post", "<mailto:post@list-post.test>"),
                ]),
            ],
            &[
                ("list-id.test", &["newsletter"]),
                ("list-post.test", &["newsletter"]),
                ("list-unsub.test", &["newsletter"]),
            ],
        ),
    ];
    for (class, messages, want) in rows {
        let mut orgs = BTreeMap::new();
        for headers in &messages {
            absorb(&mut orgs, headers);
        }
        let got: Vec<(String, Vec<String>)> = orgs
            .iter()
            .map(|(key, org)| (key.clone(), org.kinds.iter().cloned().collect()))
            .collect();
        let want: Vec<(String, Vec<String>)> = want
            .iter()
            .map(|(key, kinds)| {
                (
                    (*key).to_owned(),
                    kinds.iter().map(|k| (*k).to_owned()).collect(),
                )
            })
            .collect();
        assert_eq!(got, want, "{class}");
    }
}

/// A service's catalog domains are one row, named by its first (D-GM-105).
// GM-13.2
#[test]
fn a_services_catalog_domains_are_one_row() {
    let mut orgs = BTreeMap::new();
    absorb(&mut orgs, &from("facebookmail.com"));
    absorb(&mut orgs, &from("mail.facebook.com"));
    absorb(&mut orgs, &from("unlisted-mail.test"));
    let keys: Vec<&str> = orgs.keys().map(String::as_str).collect();
    assert_eq!(keys, ["facebook.com", "unlisted-mail.test"]);
    assert_eq!(orgs["facebook.com"].count, 2);
}

/// Mail I sent to my own address makes no row, whatever its host (GM-13.4).
#[test]
fn mail_i_sent_myself_makes_no_row() {
    let mut orgs = BTreeMap::new();
    absorb(
        &mut orgs,
        &mail(&[
            ("from", "Mara <mara@own-domain.test>"),
            ("to", "mara@own-domain.test"),
            ("x-gmail-labels", "Sent"),
        ]),
    );
    assert!(orgs.is_empty(), "{:?}", orgs.keys());
    absorb(
        &mut orgs,
        &mail(&[
            ("from", "Mara <mara@own-domain.test>"),
            ("to", "Mara <MARA@own-domain.test>, desk@own-domain.test"),
            ("x-gmail-labels", "Sent"),
        ]),
    );
    assert_eq!(
        orgs["own-domain.test"].count, 1,
        "a colleague is still a row"
    );
}

/// A future Date still counts to its row and adds no year, judged in my
/// zone; 1 January 1970 is a real year (GM-13.13).
// GM-13.12
#[test]
fn a_future_date_counts_but_adds_no_year() {
    let mut orgs = BTreeMap::new();
    for date in [
        "Thu, 1 Jan 1970 00:00:00 +0000",
        "Fri, 13 Nov 2026 13:30:00 +0000",
        "not a date",
    ] {
        let mut headers = from("dated.test");
        headers.push(("date".to_owned(), date.to_owned()));
        absorb(&mut orgs, &headers);
    }
    let org = &orgs["dated.test"];
    assert_eq!(org.count, 3);
    assert_eq!(org.earliest.as_deref(), Some("1970-01-01"));
    assert_eq!(
        org.latest.as_deref(),
        Some("1970-01-01"),
        "14 November in Sydney is after today"
    );
}

#[test]
fn a_stranger_cannot_add_rows_past_the_limit() {
    let mut orgs = BTreeMap::new();
    for n in 0..=MAX_DISTINCT {
        absorb(&mut orgs, &from(&format!("sender{n}.test")));
    }
    assert_eq!(orgs.len(), MAX_DISTINCT);
}

#[test]
fn a_long_list_name_is_cut() {
    let mut orgs = BTreeMap::new();
    let mut headers = from("lists.test");
    let name = "a".repeat(MAX_NAME + 1);
    headers.push((
        "list-id".to_owned(),
        format!("\"{name}\" <news.lists.test>"),
    ));
    absorb(&mut orgs, &headers);
    let org = orgs.values().next().unwrap();
    assert_eq!(org.name.chars().count(), MAX_NAME);
}

// GM-16.17, GM-16.19
#[test]
fn the_newest_by_instant_wins_and_an_own_https_link_comes_first() {
    let mut orgs = BTreeMap::new();
    // Both are 2 November in Sydney; the second was sent later that day.
    absorb(
        &mut orgs,
        &listed(
            Some("Mon, 2 Nov 2026 09:30:00 +0000"),
            Some("https://list.test/u/evening"),
        ),
    );
    absorb(
        &mut orgs,
        &listed(
            Some("Mon, 2 Nov 2026 09:00:00 +1100"),
            Some("https://list.test/u/morning"),
        ),
    );
    let kept = orgs["list.test"].unsubscribe.clone().unwrap();
    assert_eq!(kept.link, "https://list.test/u/evening");
    assert_eq!(kept.date, "2026-11-02", "the day in my zone");

    let mut orgs = BTreeMap::new();
    let mut headers = listed(Some("2026-11-03"), None);
    headers.push((
        "list-unsubscribe".to_owned(),
        "<mailto:leave@list.test>, <https://other.test/u>".to_owned(),
    ));
    headers.push((
        "list-unsubscribe".to_owned(),
        "<https://list.test/u/own>".to_owned(),
    ));
    absorb(&mut orgs, &headers);
    let kept = orgs["list.test"].unsubscribe.clone().unwrap();
    assert_eq!(kept.link, "https://list.test/u/own", "own https first");
    assert!(!kept.off_site);

    let mut orgs = BTreeMap::new();
    let mut headers = listed(Some("2026-11-03"), None);
    headers.push((
        "list-unsubscribe".to_owned(),
        "<mailto:leave@list.test>, <https://other.test/u>".to_owned(),
    ));
    absorb(&mut orgs, &headers);
    let kept = orgs["list.test"].unsubscribe.clone().unwrap();
    assert_eq!(
        kept.link, "https://other.test/u",
        "a web link before a mailto"
    );
    assert!(kept.off_site);
}

// MOD-173: the date rule apart from header parsing; a day widens the
// earliest and latest only past them.
#[test]
fn a_day_widens_the_earliest_and_latest() {
    let mut org = Org::named("Northbank".into());
    org.note_day("2026-03-01");
    org.note_day("2026-01-15");
    org.note_day("2026-02-01");
    org.note_day("2026-06-30");
    assert_eq!(org.earliest.as_deref(), Some("2026-01-15"));
    assert_eq!(org.latest.as_deref(), Some("2026-06-30"));
}

// GM-15.6, D-GM-207: a team address is a fixed list of names before the @.
#[test]
fn a_team_address_is_named_before_the_at() {
    for address in [
        "support@harbourview-lettings.test",
        "Claims@insurer.test",
        "support+au@x.test",
        "customer.care@x.test",
        "info@x.test",
    ] {
        assert!(super::is_team_address(address), "{address}");
    }
    for address in [
        "ada@example.com",
        "mara.lindqvist@x.test",
        "supporter@x.test",
        "noreply@x.test",
    ] {
        assert!(!super::is_team_address(address), "{address}");
    }
}
