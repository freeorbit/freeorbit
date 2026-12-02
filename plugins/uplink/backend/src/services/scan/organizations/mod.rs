//! Which organizations one message's headers name (GM-13): the sender's or
//! the mailing list's host, without freemail hosts and bulk senders, and the
//! kinds its subject and list headers show.

use std::collections::{BTreeMap, BTreeSet};

use super::{Org, Unsubscribe};
use crate::mail::day::Clock;
use crate::mail::headers::{
    decode_subject, domains_in, header, headers_named, list_host, list_phrase, mailboxes,
    unsubscribe_links, UnsubscribeLink,
};
use crate::mail::limits::{keep, MAX_DISTINCT};
use crate::services::web_address::under_domain;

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
    "web.de",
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

/// Fold one message's headers into the organization map, its day read in
/// the clock's zone (D-GM-106).
pub(crate) fn absorb(
    orgs: &mut BTreeMap<String, Org>,
    headers: &[(String, String)],
    clock: &Clock,
) {
    absorb_each(orgs, headers, clock, |_| {});
}

/// `absorb`, also noting each organization it changed in `changed`, so a
/// save writes only those (PERF-086).
pub(crate) fn absorb_noting(
    orgs: &mut BTreeMap<String, Org>,
    changed: &mut BTreeSet<String>,
    headers: &[(String, String)],
    clock: &Clock,
) {
    absorb_each(orgs, headers, clock, |key| {
        // Most mail is from an organization already noted: no copy then.
        if !changed.contains(key) {
            changed.insert(key.to_owned());
        }
    });
}

fn absorb_each(
    orgs: &mut BTreeMap<String, Org>,
    headers: &[(String, String)],
    clock: &Clock,
    mut changed: impl FnMut(&str),
) {
    let (keys, wrote, team) = organizations(headers);
    if keys.is_empty() {
        return;
    }
    let (name, rank) = display_name(headers);
    let sent = header(headers, "date").and_then(|value| clock.sent(value));
    // A Date after today still counts the mail, and adds no year (GM-13.12).
    // Only the day kept is copied (PERF-043).
    let year_date = sent
        .as_ref()
        .map(|(day, _)| day)
        .filter(|day| !clock.is_future(day))
        .cloned();
    let mut kinds = BTreeSet::new();
    add_kinds(&mut kinds, headers, wrote);
    // Each mailbox's organization, worked out once per message, not once for
    // every organization it counts toward (PERF-045).
    let seen: Vec<(String, String, Option<String>)> = seen_mailboxes(headers)
        .into_iter()
        .map(|(address, host)| {
            let key = org_key(&host);
            (address, host, key)
        })
        .collect();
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
        changed(&key);
        let org = orgs
            .entry(key.clone())
            .or_insert_with(|| Org::named(domain_name(&key)));
        org.count += 1;
        if let (Some((link, off_site)), Some((day, at))) = (own_link(&links, &key), sent.as_ref()) {
            org.note_link(link, off_site, day, *at);
        }
        org.kinds.extend(kinds.iter().cloned());
        // Mail the user wrote to this organization's team address (D-GM-201).
        if team.contains(&key) {
            org.kinds
                .insert(crate::services::placement::kind::WROTE_TEAM.into());
        }
        for (address, host, host_key) in &seen {
            if host_key.as_deref() != Some(key.as_str()) {
                continue;
            }
            keep(&mut org.domains, host.clone());
            if !address.is_empty() {
                keep(&mut org.addresses, address.clone());
            }
        }
        if let Some(name) = &name {
            org.note_name(name, rank);
        }
        if let Some(day) = &year_date {
            org.note_day(day);
        }
    }
}

/// Each update one message makes to its organization (MOD-173).
impl Org {
    /// The newest dated mail with a link gives it, by instant (GM-16.17).
    /// Mail with no or a bad Date is never the newest (GM-16.20).
    fn note_link(&mut self, link: String, off_site: bool, day: &str, at: i64) {
        let newer = self
            .unsubscribe
            .as_ref()
            .is_none_or(|kept| kept.at.is_none_or(|kept_at| at > kept_at));
        if newer {
            self.unsubscribe = Some(Unsubscribe {
                link,
                date: day.to_owned(),
                at: Some(at),
                off_site,
            });
        }
    }

    /// Fold another part into this merged row, whose key is `lead` (GM-43.1):
    /// counts add, the days span both, the kinds and the hosts join, and the
    /// newer unsubscribe link is kept. A part's link not on the lead's site
    /// is marked, so it never shows as the merged row's own (SEC-112). The
    /// name stays the lead's.
    pub(crate) fn take_part(&mut self, lead: &str, part: Org) {
        self.count += part.count;
        for day in part.earliest.iter().chain(part.latest.iter()) {
            self.note_day(day);
        }
        self.kinds.extend(part.kinds);
        for host in part.domains {
            keep(&mut self.domains, host);
        }
        for address in part.addresses {
            keep(&mut self.addresses, address);
        }
        if let Some(theirs) = part.unsubscribe {
            let newer = self.unsubscribe.as_ref().is_none_or(|kept| {
                (theirs.at, theirs.date.as_str()) > (kept.at, kept.date.as_str())
            });
            if newer {
                let on_site = link_host(&theirs.link).is_some_and(|host| under_domain(&host, lead));
                self.unsubscribe = Some(Unsubscribe {
                    off_site: theirs.off_site || !on_site,
                    ..theirs
                });
            }
        }
    }

    /// A display name ranked above the one kept replaces it.
    fn note_name(&mut self, name: &str, rank: i64) {
        if rank > self.name_rank {
            self.name = name.chars().take(MAX_NAME).collect();
            self.name_rank = rank;
        }
    }

    /// Widen the earliest and latest days to take in `day`.
    fn note_day(&mut self, day: &str) {
        if self
            .earliest
            .as_deref()
            .is_none_or(|earliest| day < earliest)
        {
            self.earliest = Some(day.to_owned());
        }
        if self.latest.as_deref().is_none_or(|latest| day > latest) {
            self.latest = Some(day.to_owned());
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

/// The link to keep for this organization, and whether it is off the
/// service's site. A web link comes before a mailto (GM-16.8), and within
/// each, one on the organization's own site or a mailing platform that sends
/// for it comes first (GM-16.19). A link on another host is still offered,
/// marked as the assistant marks a link (GM-16.17, D-GM-110), so a stranger's
/// link is never shown as the service's own (SEC-052).
fn own_link(links: &[UnsubscribeLink], key: &str) -> Option<(String, bool)> {
    let on_site = |host: &str| {
        under_domain(host, key)
            || PLATFORM
                .iter()
                .chain(UNSUBSCRIBE_PLATFORMS)
                .any(|platform| under_domain(host, platform))
    };
    let pick = |web: bool, own: bool| {
        links
            .iter()
            .find(|link| link.web == web && on_site(&link.host) == own)
            .map(|link| (link.link.clone(), !own))
    };
    pick(true, true)
        .or_else(|| pick(true, false))
        .or_else(|| pick(false, true))
        .or_else(|| pick(false, false))
}

/// The host a kept unsubscribe link goes to: a web link's host, or the
/// domain of a mailto address.
fn link_host(link: &str) -> Option<String> {
    let url = url::Url::parse(link).ok()?;
    if url.scheme() == "mailto" {
        let address = url.path();
        return address
            .rsplit_once('@')
            .map(|(_, host)| host.to_lowercase());
    }
    url.host_str().map(str::to_lowercase)
}

/// Names before the @ that are a team, not a person (D-GM-207): writing to
/// one counts in the importance score (GM-15.6).
const TEAM_NAMES: &[&str] = &[
    "support",
    "help",
    "helpdesk",
    "service",
    "services",
    "customerservice",
    "customercare",
    "care",
    "claims",
    "claim",
    "billing",
    "accounts",
    "account",
    "enquiries",
    "enquiry",
    "contact",
    "hello",
    "info",
    "bookings",
    "booking",
    "orders",
    "members",
    "membership",
    "team",
    "sales",
    "admin",
];

/// Whether an address is a team's, by the name before the @ (D-GM-207). A tag
/// after a `+`, such as `support+au`, and a dot or dash between the words,
/// such as `customer.care`, still count.
pub(crate) fn is_team_address(address: &str) -> bool {
    let local = address.split('@').next().unwrap_or("").to_ascii_lowercase();
    let base = local.split('+').next().unwrap_or("");
    let joined: String = base
        .chars()
        .filter(|c| !matches!(c, '.' | '-' | '_'))
        .collect();
    let head = base.split(['.', '-', '_']).next().unwrap_or("");
    TEAM_NAMES.contains(&joined.as_str()) || TEAM_NAMES.contains(&head)
}

/// The organizations one message names, whether the user sent it, and the
/// ones it went to at a team address.
fn organizations(headers: &[(String, String)]) -> (BTreeSet<String>, bool, BTreeSet<String>) {
    if is_sent(headers) {
        // Who I wrote to is every recipient, and my own address is no one
        // (GM-13).
        let mine: BTreeSet<String> = headers_named(headers, "from")
            .flat_map(mailboxes)
            .map(|(address, _)| address)
            .collect();
        let mut keys = BTreeSet::new();
        let mut team = BTreeSet::new();
        for name in RECIPIENTS {
            for value in headers_named(headers, name) {
                for (address, host) in mailboxes(value) {
                    if mine.contains(&address) {
                        continue;
                    }
                    if let Some(key) = org_key(&host) {
                        if is_team_address(&address) {
                            team.insert(key.clone());
                        }
                        keys.insert(key);
                    }
                }
            }
        }
        return (keys, true, team);
    }
    for name in ["from", "reply-to"] {
        for value in headers_named(headers, name) {
            for domain in domains_in(value) {
                if let Some(key) = org_key(&domain) {
                    return (BTreeSet::from([key]), false, BTreeSet::new());
                }
            }
        }
    }
    for value in headers_named(headers, "list-id") {
        if let Some(host) = list_host(value) {
            if let Some(key) = org_key(&host) {
                return (BTreeSet::from([key]), false, BTreeSet::new());
            }
        }
    }
    (BTreeSet::new(), false, BTreeSet::new())
}

/// The headers that name who a sent mail went to.
const RECIPIENTS: [&str; 3] = ["to", "cc", "bcc"];

/// List headers (RFC 2369, RFC 2919): any one of them marks a list.
const LIST_HEADERS: [&str; 3] = ["list-id", "list-unsubscribe", "list-post"];

fn add_kinds(kinds: &mut BTreeSet<String>, headers: &[(String, String)], wrote: bool) {
    if wrote {
        kinds.insert(crate::services::placement::kind::WROTE.into());
    }
    let listed = LIST_HEADERS
        .iter()
        .any(|name| headers_named(headers, name).next().is_some());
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
    for name in ["from", "reply-to", "sender"].into_iter().chain(RECIPIENTS) {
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
    // An international name and its `xn--` form are one row, keyed by the
    // `xn--` form, as a browser reads it.
    let host = match url::Host::parse(host.trim_end_matches('.')) {
        Ok(url::Host::Domain(ascii)) => ascii,
        _ => return None,
    };
    let key = registrable(&host)?;
    let brand = key.split('.').next().unwrap_or_default();
    if is_listed(&key, PERSONAL) || is_listed(&key, PLATFORM) || PERSONAL_BRANDS.contains(&brand) {
        return None;
    }
    // A service's catalog domains are one row, named by its first (D-GM-105).
    match crate::services::catalog::shipped().first_domain(&host) {
        Some(first) => registrable(first),
        None => Some(key),
    }
}

/// A host's registrable domain, so two services under `.co.uk` stay two rows.
fn registrable(host: &str) -> Option<String> {
    if host.split('.').filter(|label| !label.is_empty()).count() < 2 {
        return None;
    }
    Some(with_generic_suffix(
        host,
        crate::services::web_address::site(host),
    ))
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
        // SEC-128: a WEB.DE or GMX mailbox is a person, not a service.
        assert_eq!(org_key("web.de"), None);
        assert_eq!(org_key("gmx.net"), None);
    }
}

fn is_listed(host: &str, roots: &[&str]) -> bool {
    roots.iter().any(|root| under_domain(host, root))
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
mod tests;
