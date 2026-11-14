//! Which organizations one message's headers name (GM-13): the sender's or
//! the mailing list's host, without freemail hosts and bulk senders, and the
//! kinds its subject and list headers show.

use std::collections::{BTreeMap, BTreeSet};

use super::{Org, Unsubscribe};
use crate::mail::headers::{
    decode_subject, domains_in, header, headers_named, list_host, list_phrase, mailboxes,
    parse_date, unsubscribe_links, UnsubscribeLink,
};
use crate::mail::limits::{keep, MAX_DISTINCT};

/// Longest name kept for a row. It comes from a stranger's header.
const MAX_NAME: usize = 200;

/// Hosts that are a person's mailbox, not an organization.
/// `example.com`, `example.org`, and `example.net` are the accepted rule.
/// The rest are freemail hosts, so one person's address is not a service.
const PERSONAL: &[&str] = &[
    "example.com",
    "example.org",
    "example.net",
    "aol.com",
    "fastmail.com",
    "gmail.com",
    "gmx.com",
    "gmx.de",
    "googlemail.com",
    "hotmail.com",
    "icloud.com",
    "live.com",
    "me.com",
    "outlook.com",
    "proton.me",
    "protonmail.com",
    "yahoo.com",
    "ymail.com",
];

/// Personal mail under a country domain, such as `yahoo.co.uk`.
const PERSONAL_BRANDS: &[&str] = &["gmx", "hotmail", "live", "outlook", "yahoo", "ymail"];

/// A bulk sender is not the row when the headers name the organization.
const PLATFORM: &[&str] = &[
    "mailchimp.com",
    "sendgrid.com",
    "sendgrid.net",
    "substack.com",
];

/// Hosts that serve unsubscribe pages for the bulk senders above.
const UNSUBSCRIBE_PLATFORMS: &[&str] = &["list-manage.com", "mailchimpapp.com", "substackcdn.com"];

const KIND_WORDS: &[(&[&str], &str)] = &[
    (&["sign-up", "signup"], "signup"),
    (&["welcome"], "welcome"),
    (&["verify", "verification"], "verify"),
    (&["password", "security"], "security"),
    (&["receipt", "receipts"], "receipt"),
    (&["invoice", "invoices"], "invoice"),
    (&["statement", "statements"], "statement"),
    (&["order", "orders"], "order"),
    (&["shipping", "shipped", "shipment"], "shipping"),
    (&["subscription", "subscribe", "subscribed"], "subscription"),
];

/// Fold one message's headers into the organization map.
pub(crate) fn absorb(orgs: &mut BTreeMap<String, Org>, headers: &[(String, String)]) {
    let (keys, wrote) = organizations(headers);
    if keys.is_empty() {
        return;
    }
    let (name, rank) = display_name(headers);
    let date = header(headers, "date").and_then(parse_date);
    let mut kinds = BTreeSet::new();
    add_kinds(&mut kinds, headers, wrote);
    let seen = seen_mailboxes(headers);
    // Mail the user sent has no list to leave, and mail in Spam is not trusted
    // to give the service's link (SEC-052).
    let links = if wrote || in_spam(headers) {
        Vec::new()
    } else {
        unsubscribe_links(headers)
    };
    for key in keys {
        if orgs.len() >= MAX_DISTINCT && !orgs.contains_key(&key) {
            continue;
        }
        let org = orgs
            .entry(key.clone())
            .or_insert_with(|| Org::named(domain_name(&key)));
        org.count += 1;
        // The newest dated mail with a link gives it (GM-16). Mail with no
        // Date is never the newest.
        let unsubscribe = own_link(&links, &key);
        if let (Some(link), Some(date)) = (unsubscribe.as_ref(), date.as_ref()) {
            let newer = org
                .unsubscribe
                .as_ref()
                .is_none_or(|kept| date.as_str() > kept.date.as_str());
            if newer {
                org.unsubscribe = Some(Unsubscribe {
                    link: link.clone(),
                    date: date.clone(),
                });
            }
        }
        org.kinds.extend(kinds.iter().cloned());
        for (address, host) in &seen {
            if org_key(host).as_deref() != Some(key.as_str()) {
                continue;
            }
            keep(&mut org.domains, host.clone());
            if !address.is_empty() {
                keep(&mut org.addresses, address.clone());
            }
        }
        if let Some(name) = name.clone() {
            if rank > org.name_rank {
                org.name = name.chars().take(MAX_NAME).collect();
                org.name_rank = rank;
            }
        }
        if let Some(date) = date.clone() {
            let earlier = org
                .earliest
                .as_deref()
                .is_none_or(|earliest| date.as_str() < earliest);
            if earlier {
                org.earliest = Some(date.clone());
            }
            let later = org
                .latest
                .as_deref()
                .is_none_or(|latest| date.as_str() > latest);
            if later {
                org.latest = Some(date);
            }
        }
    }
}

/// True when Gmail filed the message in Spam.
fn in_spam(headers: &[(String, String)]) -> bool {
    header(headers, "x-gmail-labels").is_some_and(|labels| {
        labels
            .split(',')
            .any(|label| label.trim().eq_ignore_ascii_case("spam"))
    })
}

/// The link to keep for this organization: an https link first, then a
/// mailto, and only one that leads to the organization's own site or to a
/// mailing platform that sends for it (SEC-052). A link a stranger put on
/// another host is not offered as the service's own.
fn own_link(links: &[UnsubscribeLink], key: &str) -> Option<String> {
    let under = |host: &str, site: &str| host == site || host.ends_with(&format!(".{site}"));
    let on_site = |host: &str| {
        under(host, key)
            || PLATFORM
                .iter()
                .chain(UNSUBSCRIBE_PLATFORMS)
                .any(|platform| under(host, platform))
    };
    let pick = |web: bool| {
        links
            .iter()
            .find(|link| link.web == web && on_site(&link.host))
            .map(|link| link.link.clone())
    };
    pick(true).or_else(|| pick(false))
}

fn organizations(headers: &[(String, String)]) -> (BTreeSet<String>, bool) {
    if is_sent(headers) {
        let mut keys = BTreeSet::new();
        for value in headers_named(headers, "to") {
            for domain in domains_in(value) {
                if let Some(key) = org_key(&domain) {
                    keys.insert(key);
                }
            }
        }
        return (keys, true);
    }
    for name in ["from", "reply-to"] {
        for value in headers_named(headers, name) {
            for domain in domains_in(value) {
                if let Some(key) = org_key(&domain) {
                    return (BTreeSet::from([key]), false);
                }
            }
        }
    }
    for value in headers_named(headers, "list-id") {
        if let Some(host) = list_host(value) {
            if let Some(key) = org_key(&host) {
                return (BTreeSet::from([key]), false);
            }
        }
    }
    (BTreeSet::new(), false)
}

fn add_kinds(kinds: &mut BTreeSet<String>, headers: &[(String, String)], wrote: bool) {
    if wrote {
        kinds.insert("wrote".into());
    }
    let listed = headers_named(headers, "list-id").next().is_some()
        || headers_named(headers, "list-unsubscribe").next().is_some();
    if listed {
        kinds.insert("newsletter".into());
    }
    let subject = headers_named(headers, "subject")
        .map(decode_subject)
        .collect::<Vec<_>>()
        .join(" ");
    for (words, token) in KIND_WORDS {
        if words.iter().any(|word| has_word(&subject, word)) {
            kinds.insert((*token).to_owned());
        }
    }
}

fn display_name(headers: &[(String, String)]) -> (Option<String>, i64) {
    for value in headers_named(headers, "list-id") {
        if let Some(phrase) = list_phrase(value) {
            return (Some(phrase), 2);
        }
    }
    (None, 0)
}

fn is_sent(headers: &[(String, String)]) -> bool {
    headers_named(headers, "x-gmail-labels").any(|value| {
        value
            .split(',')
            .any(|label| label.trim().eq_ignore_ascii_case("sent"))
    })
}

fn seen_mailboxes(headers: &[(String, String)]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for name in ["from", "reply-to", "to", "sender"] {
        for value in headers_named(headers, name) {
            out.extend(mailboxes(value));
        }
    }
    for value in headers_named(headers, "list-id") {
        if let Some(host) = list_host(value) {
            out.push((String::new(), host));
        }
    }
    out
}

fn org_key(host: &str) -> Option<String> {
    if host.split('.').filter(|label| !label.is_empty()).count() < 2 {
        return None;
    }
    // A registrable domain, so two services under `.co.uk` stay two rows.
    let key = with_generic_suffix(host, crate::services::guide_proposal::site(host));
    let brand = key.split('.').next().unwrap_or_default();
    if is_listed(&key, PERSONAL) || is_listed(&key, PLATFORM) || PERSONAL_BRANDS.contains(&brand) {
        None
    } else {
        Some(key)
    }
}

/// Second-level names that are a suffix under any country, such as `gov`.
const GENERIC_SECOND: &[&str] = &["ac", "co", "com", "edu", "gov", "net", "org"];

/// The suffix list does not know every country's `gov.` or `co.`, so a
/// domain such as `gov.test` takes one more label from the host, and
/// `city-permits.gov.test` is one organization, not a row named Gov.
fn with_generic_suffix(host: &str, key: String) -> String {
    let labels: Vec<&str> = key.split('.').collect();
    if labels.len() != 2 || !GENERIC_SECOND.contains(&labels[0]) {
        return key;
    }
    let host = host.trim_end_matches('.').to_lowercase();
    let Some(before) = host.strip_suffix(&format!(".{key}")) else {
        return key;
    };
    match before.rsplit('.').next() {
        Some(label) if !label.is_empty() => format!("{label}.{key}"),
        _ => key,
    }
}

#[cfg(test)]
mod org_key_tests {
    use super::org_key;

    #[test]
    fn two_services_under_a_country_domain_stay_two_rows() {
        assert_eq!(org_key("mail.shop.co.uk").as_deref(), Some("shop.co.uk"));
        assert_eq!(org_key("bank.co.uk").as_deref(), Some("bank.co.uk"));
    }

    #[test]
    fn a_service_under_an_unlisted_gov_suffix_is_named_for_itself() {
        assert_eq!(
            org_key("mail.city-permits.gov.test").as_deref(),
            Some("city-permits.gov.test")
        );
        assert_eq!(super::domain_name("city-permits.gov.test"), "City Permits");
        assert_eq!(org_key("gov.test").as_deref(), Some("gov.test"));
        assert_eq!(org_key("news.gov.uk").as_deref(), Some("news.gov.uk"));
    }

    #[test]
    fn personal_mail_under_a_country_domain_is_no_row() {
        assert_eq!(org_key("yahoo.co.uk"), None);
        assert_eq!(org_key("mail.hotmail.fr"), None);
    }
}

fn is_listed(host: &str, roots: &[&str]) -> bool {
    roots
        .iter()
        .any(|root| host == *root || host.ends_with(&format!(".{root}")))
}

fn domain_name(org: &str) -> String {
    let label = org.split('.').next().unwrap_or(org);
    label
        .split('-')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn has_word(subject: &str, word: &str) -> bool {
    subject
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '-')
        .any(|token| token.eq_ignore_ascii_case(word))
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn a_link_to_another_site_or_from_spam_is_not_the_services_own() {
        let mut orgs = BTreeMap::new();
        absorb(
            &mut orgs,
            &listed(Some("2030-01-01"), Some("https://evil.test/u")),
        );
        assert!(orgs["list.test"].unsubscribe.is_none(), "another host");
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
        let kept =
            |orgs: &BTreeMap<String, Org>| orgs["list.test"].unsubscribe.clone().unwrap().link;
        assert_eq!(kept(&orgs), "https://news.list.test/u");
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

    /// The scan's input classes, `scan-message` in `discover/scan.md` and
    /// `from-domain`, `message` Origin missing or odd, and List header forms
    /// in `formats.md` (GM-13, GM-16): each row's messages give these rows,
    /// each with these kinds. Values are restated here, never stored. A row
    /// whose Expect the app does not meet yet is in `GAPS`.
    #[test]
    fn each_scan_class_gives_its_rows() {
        // GM-13.14
        const GAPS: &[&str] = &[
            // A U-label and its A-label are two rows; the spec makes them one.
            "scan-message / Looks like another service",
            "from-domain / One domain, two forms",
            // List-Post alone is not read as a list header (R-GM-48).
            "message / List header forms",
        ];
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
                &[],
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
        let mut gaps = Vec::new();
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
            if got != want {
                gaps.push(class);
            }
        }
        assert_eq!(gaps, GAPS);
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
}
