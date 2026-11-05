//! Which organizations one message's headers name (GM-13): the sender's or
//! the mailing list's host, without freemail hosts and bulk senders, and the
//! kinds its subject and list headers show.

use std::collections::{BTreeMap, BTreeSet};

use super::Org;
use crate::mail::headers::{
    decode_subject, domains_in, header, headers_named, list_host, list_phrase, mailboxes,
    parse_date,
};
use crate::mail::limits::{keep, MAX_DISTINCT};

/// Hosts that are a person's mailbox, not an organization.
/// `example.com`, `example.org`, and `example.net` are the accepted rule.
/// The rest are freemail hosts, so one person's address is not a service.
/// Longest name kept for a row. It comes from a stranger's header.
const MAX_NAME: usize = 200;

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
    for key in keys {
        if orgs.len() >= MAX_DISTINCT && !orgs.contains_key(&key) {
            continue;
        }
        let org = orgs.entry(key.clone()).or_insert_with(|| Org {
            name: domain_name(&key),
            name_rank: 0,
            count: 0,
            earliest: None,
            latest: None,
            kinds: BTreeSet::new(),
            domains: BTreeSet::new(),
            addresses: BTreeSet::new(),
        });
        org.count += 1;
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
