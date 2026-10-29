//! Find organizations from mail headers (GM-13).
//! Bodies are not read or stored. A row is one organization: a known subject
//! kind, list headers, mail the user sent to a non-personal domain, or more
//! than one message. Categories are applied when the list is read (GM-14),
//! so a newer catalog applies without a rescan, and a user's move is kept.

use std::collections::{BTreeMap, BTreeSet};

use dealphabet_plugin_api::rusqlite::{params, OptionalExtension};
use dealphabet_plugin_api::{JobRun, JobSnapshot, JobState, PluginContext, PluginError};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::archive;
use crate::mbox::sender_domain;
use crate::takeout::{self, FILE_KEY};

pub const JOB_KIND: &str = "service-scan";
pub const JOB_TITLE: &str = "Scanning mail";
pub const JOB_PART: &str = "accounts";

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum ScanPhase {
    /// No Takeout summary yet.
    NeedArchive,
    Idle,
    Running,
    Paused,
    Failed,
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FoundService {
    pub organization: String,
    pub name: String,
    #[specta(type = specta_typescript::Number)]
    pub count: u64,
    /// `YYYY-MM-DD`, when a Date header set it.
    pub earliest: Option<String>,
    pub latest: Option<String>,
    pub kinds: Vec<String>,
    /// The category label. The scan list shows this and not the domains.
    pub category: String,
    pub category_id: String,
    #[specta(type = specta_typescript::Number)]
    pub group_position: u32,
    #[specta(type = specta_typescript::Number)]
    pub position: u32,
    /// Seen hosts. The scan list does not render these.
    pub domains: Vec<String>,
    /// Seen addresses. The scan list does not render these.
    pub addresses: Vec<String>,
    /// To do until the user records one (GM-17).
    pub status: crate::checklist::ServiceStatus,
    /// The user added it by name (GM-32). It has no mail behind it.
    pub added: bool,
    pub guide: crate::guide::GuideState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ScanStatus {
    pub phase: ScanPhase,
    #[specta(type = specta_typescript::Number)]
    pub done: u64,
    #[specta(type = specta_typescript::Number)]
    pub total: u64,
    pub message: String,
    pub services: Vec<FoundService>,
    pub order: crate::placement::ListOrder,
    pub categories: Vec<crate::placement::CategoryOption>,
}

#[derive(Debug, Clone)]
struct Org {
    name: String,
    name_rank: i64,
    count: u64,
    earliest: Option<String>,
    latest: Option<String>,
    kinds: BTreeSet<String>,
    domains: BTreeSet<String>,
    addresses: BTreeSet<String>,
}

/// Drops the scan. A category the user set, and any reorder, stay so the
/// next scan of the same organizations keeps them.
pub fn clear(ctx: &PluginContext) -> Result<(), PluginError> {
    ctx.with_db(|conn| {
        conn.execute_batch(
            "DELETE FROM found_service;
             DELETE FROM scan_progress;",
        )?;
        Ok(())
    })
}

pub fn status(ctx: &PluginContext, job: Option<&JobSnapshot>) -> Result<ScanStatus, PluginError> {
    let summary = takeout::summary(ctx)?;
    let (services, order) = load_visible(ctx)?;
    let (done, total, message) = match job {
        Some(job) => (job.done, job.total, job.message.clone()),
        None => (
            0,
            summary.as_ref().map(|s| s.messages).unwrap_or(0),
            String::new(),
        ),
    };
    let finished = finished(ctx)?;
    let phase = if summary.is_none() {
        ScanPhase::NeedArchive
    } else if matches!(job.map(|job| job.state), Some(JobState::Running)) {
        ScanPhase::Running
    } else if matches!(job.map(|job| job.state), Some(JobState::Paused)) {
        ScanPhase::Paused
    } else if matches!(job.map(|job| job.state), Some(JobState::Failed)) {
        ScanPhase::Failed
    } else if finished {
        ScanPhase::Done
    } else {
        ScanPhase::Idle
    };
    Ok(ScanStatus {
        phase,
        done,
        total: if total == 0 {
            summary.as_ref().map(|s| s.messages).unwrap_or(0)
        } else {
            total
        },
        message,
        services,
        order,
        categories: crate::placement::category_options(),
    })
}

/// Scan the Takeout mailbox that was already read. A pause keeps the rows so far.
pub fn read(ctx: &PluginContext, pause: &mut dyn FnMut() -> bool) -> Result<JobRun, PluginError> {
    if finished(ctx)? {
        return Ok(JobRun::Finished);
    }
    let summary = takeout::summary(ctx)?
        .ok_or_else(|| PluginError::Other("Read the Takeout archive before scanning it.".into()))?;
    let total = summary.messages;
    let info = ctx
        .file(FILE_KEY)?
        .ok_or_else(|| PluginError::Other("Choose a Takeout archive first.".into()))?;
    let mut files = ctx.open_file(FILE_KEY)?;
    if files.is_empty() {
        return Err(PluginError::Other("Choose a Takeout archive first.".into()));
    }
    let kind = archive::kind_of(&info.name).map_err(PluginError::Other)?;
    let skip = progress_messages(ctx)?;
    let orgs = std::cell::RefCell::new(load_all(ctx)?);
    let seen = std::cell::Cell::new(skip);
    let failed: std::cell::RefCell<Option<PluginError>> = std::cell::RefCell::new(None);
    let (end, paused) = archive::scan_mail(
        &mut files,
        kind,
        skip,
        pause,
        &mut |n| {
            seen.set(n);
            ctx.report(n, total, "Scanning mail");
            if failed.borrow().is_none() && n % 32 == 0 {
                if let Err(err) = save(ctx, n, false, &orgs.borrow()) {
                    *failed.borrow_mut() = Some(err);
                }
            }
        },
        &mut |headers| {
            if failed.borrow().is_none() {
                absorb(&mut orgs.borrow_mut(), headers);
            }
        },
    )
    .map_err(PluginError::Other)?;
    if let Some(err) = failed.into_inner() {
        return Err(err);
    }
    seen.set(end);
    save(ctx, seen.get(), !paused, &orgs.borrow())?;
    ctx.report(seen.get(), total, "Scanning mail");
    if paused {
        Ok(JobRun::Paused)
    } else {
        Ok(JobRun::Finished)
    }
}

fn finished(ctx: &PluginContext) -> Result<bool, PluginError> {
    ctx.with_db(|conn| {
        let flag: Option<i64> = conn
            .query_row(
                "SELECT finished FROM scan_progress WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .optional()?;
        Ok(flag == Some(1))
    })
}

fn progress_messages(ctx: &PluginContext) -> Result<u64, PluginError> {
    ctx.with_db(|conn| {
        let n: Option<i64> = conn
            .query_row(
                "SELECT messages FROM scan_progress WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .optional()?;
        Ok(n.unwrap_or(0) as u64)
    })
}

fn save(
    ctx: &PluginContext,
    messages: u64,
    done: bool,
    orgs: &BTreeMap<String, Org>,
) -> Result<(), PluginError> {
    ctx.with_db(|conn| {
        let tx = conn.unchecked_transaction()?;
        tx.execute("DELETE FROM found_service", [])?;
        tx.execute("DELETE FROM scan_progress", [])?;
        tx.execute(
            "INSERT INTO scan_progress (id, messages, finished) VALUES (1, ?1, ?2)",
            params![messages as i64, if done { 1 } else { 0 }],
        )?;
        for (organization, org) in orgs {
            let kinds = crate::placement::join_list(&org.kinds);
            tx.execute(
                "INSERT INTO found_service
                    (organization, name, name_rank, count, earliest, latest, kinds, domains, addresses)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    organization,
                    org.name,
                    org.name_rank,
                    org.count as i64,
                    org.earliest,
                    org.latest,
                    kinds,
                    crate::placement::join_list(&org.domains),
                    crate::placement::join_list(&org.addresses),
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    })
}

fn load_all(ctx: &PluginContext) -> Result<BTreeMap<String, Org>, PluginError> {
    ctx.with_db(|conn| {
        let mut stmt = conn.prepare(
            "SELECT organization, name, name_rank, count, earliest, latest, kinds, domains, addresses
             FROM found_service",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                Org {
                    name: row.get(1)?,
                    name_rank: row.get(2)?,
                    count: row.get::<_, i64>(3)? as u64,
                    earliest: row.get(4)?,
                    latest: row.get(5)?,
                    kinds: crate::placement::split_list(&row.get::<_, String>(6)?),
                    domains: crate::placement::split_list(&row.get::<_, String>(7)?),
                    addresses: crate::placement::split_list(&row.get::<_, String>(8)?),
                },
            ))
        })?;
        let mut map = BTreeMap::new();
        for row in rows {
            let (key, org) = row?;
            map.insert(key, org);
        }
        Ok(map)
    })
}

pub(crate) fn load_visible(
    ctx: &PluginContext,
) -> Result<(Vec<FoundService>, crate::placement::ListOrder), PluginError> {
    let mut map = load_all(ctx)?;
    map.retain(|_, org| org.count >= 2 || !org.kinds.is_empty());
    let added = crate::checklist::added(ctx)?;
    for (organization, name) in &added {
        map.insert(
            organization.clone(),
            Org {
                name: name.clone(),
                name_rank: 0,
                count: 0,
                earliest: None,
                latest: None,
                kinds: BTreeSet::new(),
                domains: BTreeSet::new(),
                addresses: BTreeSet::new(),
            },
        );
    }
    let marked = crate::checklist::statuses(ctx)?;
    let bare: Vec<crate::placement::BareRow> = map
        .iter()
        .map(|(organization, org)| crate::placement::BareRow {
            organization: organization.clone(),
            name: org.name.clone(),
            kinds: org.kinds.clone(),
            domains: org.domains.clone(),
            addresses: org.addresses.clone(),
        })
        .collect();
    let (decorations, order) = crate::placement::decorate(ctx, &bare)?;
    let mut rows: Vec<FoundService> = decorations
        .into_iter()
        .filter_map(|decoration| {
            let org = map.get(&decoration.organization)?;
            let status = marked
                .get(&decoration.organization)
                .copied()
                .unwrap_or_default();
            let is_added = added.contains_key(&decoration.organization);
            Some(FoundService {
                organization: decoration.organization,
                name: decoration.name,
                count: org.count,
                earliest: org.earliest.clone(),
                latest: org.latest.clone(),
                kinds: crate::placement::labels_in_order(&org.kinds),
                category: decoration.category.label().to_owned(),
                category_id: decoration.category.id().to_owned(),
                group_position: decoration.group_position,
                position: decoration.position,
                domains: org.domains.iter().cloned().collect(),
                addresses: org.addresses.iter().cloned().collect(),
                status,
                added: is_added,
                guide: crate::guide::GuideState::None,
            })
        })
        .collect();
    crate::guide::mark_rows(ctx, &mut rows)?;
    rows.sort_by(|a, b| {
        b.latest
            .as_deref()
            .unwrap_or("")
            .cmp(a.latest.as_deref().unwrap_or(""))
            .then_with(|| a.name.cmp(&b.name))
    });
    Ok((rows, order))
}

/// Fold one message's headers into the organization map.
fn absorb(orgs: &mut BTreeMap<String, Org>, headers: &[(String, String)]) {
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
            org.domains.insert(host.clone());
            if !address.is_empty() {
                org.addresses.insert(address.clone());
            }
        }
        if let Some(name) = name.clone() {
            if rank > org.name_rank {
                org.name = name;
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

fn header<'a>(headers: &'a [(String, String)], name: &'a str) -> Option<&'a str> {
    headers_named(headers, name).next()
}

fn headers_named<'a>(
    headers: &'a [(String, String)],
    name: &'a str,
) -> impl Iterator<Item = &'a str> {
    headers
        .iter()
        .filter(move |(key, _)| key == name)
        .map(|(_, value)| value.as_str())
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

fn mailboxes(value: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = value;
    let mut saw_bracket = false;
    while let Some(start) = rest.find('<') {
        saw_bracket = true;
        let after = &rest[start + 1..];
        let Some(end) = after.find('>') else {
            break;
        };
        if let Some(pair) = mailbox(&after[..end]) {
            out.push(pair);
        }
        rest = &after[end + 1..];
    }
    if !saw_bracket {
        if let Some(pair) = mailbox(value) {
            out.push(pair);
        }
    }
    out
}

fn mailbox(value: &str) -> Option<(String, String)> {
    let addr = value
        .trim()
        .trim_matches(|c| c == '<' || c == '>' || c == '"');
    let at = addr.rfind('@')?;
    let local = addr[..at].trim().to_ascii_lowercase();
    let host = addr[at + 1..]
        .trim()
        .trim_matches(|c| c == '>' || c == '"')
        .trim_end_matches('.')
        .to_ascii_lowercase();
    if local.is_empty() || host.is_empty() || host.contains(' ') || local.contains(' ') {
        return None;
    }
    Some((format!("{local}@{host}"), host))
}

fn domains_in(value: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = value;
    while let Some(start) = rest.find('<') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('>') else {
            break;
        };
        if let Some(domain) = sender_domain(&format!("<{}>", &after[..end])) {
            out.push(domain);
        }
        rest = &after[end + 1..];
    }
    if out.is_empty() {
        if let Some(domain) = sender_domain(value) {
            out.push(domain);
        }
    }
    out
}

fn org_key(host: &str) -> Option<String> {
    let labels: Vec<&str> = host.split('.').filter(|label| !label.is_empty()).collect();
    if labels.len() < 2 {
        return None;
    }
    let key = format!("{}.{}", labels[labels.len() - 2], labels[labels.len() - 1]);
    if is_listed(&key, PERSONAL) || is_listed(&key, PLATFORM) {
        None
    } else {
        Some(key)
    }
}

fn is_listed(host: &str, roots: &[&str]) -> bool {
    roots
        .iter()
        .any(|root| host == *root || host.ends_with(&format!(".{root}")))
}

fn list_host(value: &str) -> Option<String> {
    let inside = if let Some(start) = value.rfind('<') {
        let rest = &value[start + 1..];
        let end = rest.find('>')?;
        rest[..end].trim()
    } else {
        value.trim()
    };
    let host = inside.rsplit('@').next()?.trim().trim_matches('.');
    if host.is_empty() || host.contains(' ') {
        None
    } else {
        Some(host.to_ascii_lowercase())
    }
}

fn list_phrase(value: &str) -> Option<String> {
    let rest = value.trim().strip_prefix('"')?;
    let end = rest.find('"')?;
    let phrase = rest[..end].trim();
    if phrase.is_empty() {
        None
    } else {
        Some(phrase.to_owned())
    }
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

fn decode_subject(raw: &str) -> String {
    let mut out = String::new();
    let mut rest = raw;
    while let Some(start) = rest.find("=?") {
        out.push_str(&rest[..start]);
        match take_encoded(&rest[start..]) {
            Some((text, used)) => {
                out.push_str(&text);
                rest = &rest[start + used..];
                let trimmed = rest.trim_start();
                if trimmed.starts_with("=?") && trimmed.len() != rest.len() {
                    rest = trimmed;
                }
            }
            None => {
                out.push_str("=?");
                rest = &rest[start + 2..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn take_encoded(value: &str) -> Option<(String, usize)> {
    let rest = value.strip_prefix("=?")?;
    let (charset, rest) = rest.split_once('?')?;
    let (encoding, rest) = rest.split_once('?')?;
    let (data, _) = rest.split_once("?=")?;
    let used = value.len() - rest.len() + data.len() + 2;
    let bytes = if encoding.eq_ignore_ascii_case("b") {
        decode_base64(data)?
    } else if encoding.eq_ignore_ascii_case("q") {
        decode_q(data)
    } else {
        return None;
    };
    Some((bytes_as_text(charset, &bytes), used))
}

fn decode_q(input: &str) -> Vec<u8> {
    let bytes = input.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'_' {
            out.push(b' ');
            i += 1;
        } else if bytes[i] == b'=' && i + 2 < bytes.len() {
            if let Ok(byte) = u8::from_str_radix(&input[i + 1..i + 3], 16) {
                out.push(byte);
                i += 3;
            } else {
                out.push(bytes[i]);
                i += 1;
            }
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    out
}

fn decode_base64(input: &str) -> Option<Vec<u8>> {
    fn val(byte: u8) -> Option<u8> {
        match byte {
            b'A'..=b'Z' => Some(byte - b'A'),
            b'a'..=b'z' => Some(byte - b'a' + 26),
            b'0'..=b'9' => Some(byte - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let mut out = Vec::new();
    let clean: Vec<u8> = input
        .bytes()
        .filter(|byte| !byte.is_ascii_whitespace() && *byte != b'=')
        .collect();
    let mut i = 0;
    while i + 1 < clean.len() {
        let a = val(clean[i])?;
        let b = val(clean[i + 1])?;
        out.push((a << 2) | (b >> 4));
        if i + 2 >= clean.len() {
            break;
        }
        let c = val(clean[i + 2])?;
        out.push((b << 4) | (c >> 2));
        if i + 3 >= clean.len() {
            break;
        }
        let d = val(clean[i + 3])?;
        out.push((c << 6) | d);
        i += 4;
    }
    Some(out)
}

fn bytes_as_text(charset: &str, bytes: &[u8]) -> String {
    if charset.eq_ignore_ascii_case("iso-8859-1") || charset.eq_ignore_ascii_case("latin1") {
        bytes.iter().map(|byte| char::from(*byte)).collect()
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    }
}

fn parse_date(value: &str) -> Option<String> {
    let bytes = value.as_bytes();
    let mut i = 0;
    while i + 10 <= bytes.len() {
        let slice = &value[i..i + 10];
        if slice.as_bytes()[4] == b'-' && slice.as_bytes()[7] == b'-' {
            let year: u32 = slice[0..4].parse().ok()?;
            let month: u32 = slice[5..7].parse().ok()?;
            let day: u32 = slice[8..10].parse().ok()?;
            if (1970..=2100).contains(&year) && (1..=12).contains(&month) && (1..=31).contains(&day)
            {
                return Some(slice.to_owned());
            }
        }
        i += 1;
    }
    const MONTHS: [&str; 12] = [
        "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
    ];
    let lower = value.to_ascii_lowercase();
    let (month, pos, len) = MONTHS.iter().enumerate().find_map(|(index, month)| {
        lower
            .find(month)
            .map(|pos| (index as u32 + 1, pos, month.len()))
    })?;
    let day: u32 = value[..pos]
        .split(|c: char| !c.is_ascii_digit())
        .rfind(|part| !part.is_empty())?
        .parse()
        .ok()?;
    let year: u32 = value[pos + len..]
        .split(|c: char| !c.is_ascii_digit())
        .find(|part| part.len() == 4)?
        .parse()
        .ok()?;
    if !(1..=31).contains(&day) || !(1970..=2100).contains(&year) {
        return None;
    }
    Some(format!("{year:04}-{month:02}-{day:02}"))
}
