//! `status`: every service, and why it is missing or outdated. `plan` reads the
//! same rows, so the two cannot disagree.

use std::collections::{BTreeMap, BTreeSet};

use freeorbit_uplink::{suggest_category, Catalog, Category, GuideSection};
use serde::Serialize;

use crate::cli::Report;
use crate::dates::older_than_a_year;
use crate::error::Result;
use crate::repo::{is_service_id, Repo};
use crate::scan::Candidate;
use crate::state::{CatalogState, EntryState, ServiceEntry, RULES};

/// Where a service stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ServiceState {
    Current,
    Missing,
    Outdated,
    Draft,
}

impl ServiceState {
    /// The word `status` prints, the same as in its JSON.
    pub fn word(self) -> &'static str {
        match self {
            Self::Current => "current",
            Self::Missing => "missing",
            Self::Outdated => "outdated",
            Self::Draft => "draft",
        }
    }
}

/// Why a service is missing or outdated, from the plan's table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reason {
    NoFile,
    NoGuide,
    Age,
    SourceChanged,
    Flagged(String),
    RulesChanged,
    NewDomain,
}

impl Reason {
    /// Every reason costs a model call but a new domain.
    pub fn needs_model(&self) -> bool {
        *self != Self::NewDomain
    }

    /// The reason as words, as `status` shows it and a request carries it.
    pub fn text(&self) -> String {
        match self {
            Self::NoFile => "no file".to_owned(),
            Self::NoGuide => "no guide".to_owned(),
            Self::Age => "checked more than 12 months ago".to_owned(),
            Self::SourceChanged => "a source page changed".to_owned(),
            Self::Flagged(reason) => format!("flagged: {reason}"),
            Self::RulesChanged => "the guide rules changed".to_owned(),
            Self::NewDomain => "new domain".to_owned(),
        }
    }
}

/// A reason as a first-time reader of the tool would follow it. `text` stays
/// the same, since requests carry it to the model.
pub fn for_people(reason: &str) -> String {
    let said = match reason {
        "no file" => "not in the catalog yet",
        "no guide" => "in the catalog, with no guide yet",
        "checked more than 12 months ago" => "its sources were checked more than 12 months ago",
        "a source page changed" => "a page its guide cites has changed",
        "the guide rules changed" => "written under older guide rules, so it is asked again",
        "new domain" => "mail came from a domain its file does not list. Press a on step 3 to add it, with no model",
        _ => return match reason.strip_prefix("flagged: ") {
            Some(why) => format!("you flagged it: {why}"),
            None => reason.to_owned(),
        },
    };
    said.to_owned()
}

/// One service's standing, with what an approved candidate adds to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assessment {
    pub id: String,
    pub name: String,
    pub state: ServiceState,
    pub reasons: Vec<Reason>,
    /// For a new service, its domains. For a known one, the ones it lacks.
    pub domains: Vec<String>,
    /// The role addresses a known service lacks.
    pub addresses: Vec<String>,
    /// A new service's mail kinds, for its category (GM-14). Empty otherwise.
    pub kinds: Vec<String>,
    /// The category, when it is known before the model: the catalog's, the
    /// one the mail kinds settle, or the one the categorise step picked.
    pub category: Option<Category>,
    /// Messages from it in the approved list. It only orders the queue, and
    /// never reaches a request, the state file, or a service file.
    pub messages: u64,
}

/// The tasks the model is asked for a service in this category (decided
/// 2026-11-07): Change email in full for all but Newsletters, Other emails as
/// one line where a service keeps other addresses, and nothing for a
/// newsletter, whose Unsubscribe link comes from the user's own mail. With no
/// category yet, the model picks it and writes Change email.
pub fn tasks_for(category: Option<Category>) -> Vec<&'static str> {
    match category {
        Some(Category::Newsletters) => Vec::new(),
        Some(Category::Shopping | Category::Unsorted) | None => vec!["change-email"],
        Some(_) => vec!["change-email", "other-emails"],
    }
}

/// One row of `status`.
#[derive(Debug, Serialize)]
pub struct StatusRow {
    pub id: String,
    pub state: ServiceState,
    pub reasons: Vec<String>,
}

/// What `status` prints.
#[derive(Debug, Serialize)]
pub struct StatusReport {
    pub services: Vec<StatusRow>,
}

impl Report for StatusReport {
    fn plain(&self) -> String {
        let mut out = String::new();
        for row in &self.services {
            out.push_str(&format!("{} {}", row.id, row.state.word()));
            if !row.reasons.is_empty() {
                out.push_str(&format!(" ({})", row.reasons.join("; ")));
            }
            out.push('\n');
        }
        out
    }
}

/// List every service with its state and reasons.
pub fn status(repo: &Repo, today: &str) -> Result<StatusReport> {
    let catalog = repo.catalog()?;
    let state = CatalogState::load(repo, &catalog)?;
    let candidates = repo.approved_candidates()?;
    let services = assess(repo, &catalog, &state, &candidates, today)
        .into_iter()
        .map(|row| StatusRow {
            id: row.id,
            state: row.state,
            reasons: row.reasons.iter().map(Reason::text).collect(),
        })
        .collect();
    Ok(StatusReport { services })
}

/// Stand every service and approved candidate against the plan's table.
pub fn assess(
    repo: &Repo,
    catalog: &Catalog,
    state: &CatalogState,
    candidates: &[Candidate],
    today: &str,
) -> Vec<Assessment> {
    let mut rows: BTreeMap<String, Assessment> = BTreeMap::new();
    for service in catalog.services() {
        let mut reasons = guide_reasons(
            &service.sections,
            service.checked.as_deref(),
            state.service.get(&service.id),
            today,
        );
        // A newsletter needs a file and no guide (decided 2026-11-07).
        if service.category == Category::Newsletters {
            reasons.retain(|reason| *reason != Reason::NoGuide);
        }
        let row = Assessment {
            id: service.id.clone(),
            name: service.name.clone(),
            state: ServiceState::Current,
            reasons,
            domains: Vec::new(),
            addresses: Vec::new(),
            kinds: Vec::new(),
            category: Some(service.category),
            messages: 0,
        };
        rows.insert(service.id.clone(), row);
    }
    let mut taken: BTreeSet<String> = rows.keys().cloned().collect();
    let picked = repo.picked_categories();
    for candidate in candidates {
        match known_service(catalog, candidate) {
            Some(id) => {
                if let Some(row) = rows.get_mut(&id) {
                    row.messages += candidate.messages;
                }
                add_lacking(rows.get_mut(&id), catalog, &id, candidate)
            }
            None => {
                if let Some(id) = new_service_id(&candidate.organization, &taken) {
                    taken.insert(id.clone());
                    let chosen = picked.get(&id).and_then(|name| Category::parse(name));
                    rows.insert(id.clone(), new_service(id, candidate, chosen));
                }
            }
        }
    }
    for (id, entry) in &state.service {
        if entry.state == EntryState::Draft && !rows.contains_key(id) {
            rows.insert(id.clone(), draft_only(id));
        }
    }
    let mut list: Vec<Assessment> = rows.into_values().collect();
    for row in &mut list {
        let entry = state.service.get(&row.id);
        let drafted = entry.is_some_and(|entry| entry.state == EntryState::Draft)
            && repo.draft_file(&row.id).is_file();
        row.state = standing(drafted, &row.reasons);
        if drafted {
            row.reasons.retain(|reason| !reason.needs_model());
        }
    }
    list
}

fn standing(drafted: bool, reasons: &[Reason]) -> ServiceState {
    let missing = |reason: &Reason| matches!(reason, Reason::NoFile | Reason::NoGuide);
    if drafted {
        ServiceState::Draft
    } else if reasons.iter().any(missing) {
        ServiceState::Missing
    } else if reasons.is_empty() {
        ServiceState::Current
    } else {
        ServiceState::Outdated
    }
}

fn guide_reasons(
    sections: &[GuideSection],
    checked: Option<&str>,
    entry: Option<&ServiceEntry>,
    today: &str,
) -> Vec<Reason> {
    let mut reasons = Vec::new();
    if sections.is_empty() {
        reasons.push(Reason::NoGuide);
    } else if checked.is_none_or(|day| older_than_a_year(day, today)) {
        reasons.push(Reason::Age);
    }
    let Some(entry) = entry else {
        return reasons;
    };
    // An empty hash is a page that could not be read, so only age and flags
    // apply to it.
    if entry
        .source
        .iter()
        .any(|source| source.changed && !source.hash.is_empty())
    {
        reasons.push(Reason::SourceChanged);
    }
    if !entry.flag.is_empty() {
        reasons.push(Reason::Flagged(entry.flag.clone()));
    }
    if entry.rules < RULES {
        reasons.push(Reason::RulesChanged);
    }
    reasons
}

/// The catalog service a candidate belongs to. A list older than the last
/// `accept` may not name one, so the catalog's own match has the last word.
fn known_service(catalog: &Catalog, candidate: &Candidate) -> Option<String> {
    let named = candidate
        .service
        .as_deref()
        .filter(|id| catalog.get(id).is_some());
    named.map(str::to_owned).or_else(|| {
        let domains: BTreeSet<String> = candidate.domains.iter().cloned().collect();
        let addresses: BTreeSet<String> = candidate.addresses.iter().cloned().collect();
        catalog
            .hit(&candidate.organization, &domains, &addresses)
            .map(|service| service.id.clone())
    })
}

fn add_lacking(row: Option<&mut Assessment>, catalog: &Catalog, id: &str, candidate: &Candidate) {
    let (Some(row), Some(service)) = (row, catalog.get(id)) else {
        return;
    };
    let covered = |host: &str| {
        service
            .domains
            .iter()
            .any(|domain| host == domain || host.ends_with(&format!(".{domain}")))
    };
    for domain in &candidate.domains {
        if !covered(domain) && !row.domains.contains(domain) {
            row.domains.push(domain.clone());
        }
    }
    for address in &candidate.addresses {
        let host = address.rsplit('@').next().unwrap_or(address);
        let lacking = !covered(host) && !service.addresses.contains(address);
        if lacking && !row.addresses.contains(address) {
            row.addresses.push(address.clone());
        }
    }
    let lacks = !row.domains.is_empty() || !row.addresses.is_empty();
    if lacks && !row.reasons.contains(&Reason::NewDomain) {
        row.reasons.push(Reason::NewDomain);
    }
}

fn new_service(id: String, candidate: &Candidate, picked: Option<Category>) -> Assessment {
    let kinds: BTreeSet<String> = candidate.kinds.iter().cloned().collect();
    // List headers come with nearly any marketing mail, so a newsletter by
    // the kinds alone goes to the categorise step to be sure (decided
    // 2026-11-07). The app keeps GM-14's rule.
    let from_kinds = suggest_category(&kinds)
        .filter(|category| !matches!(category, Category::Unsorted | Category::Newsletters));
    Assessment {
        id,
        name: candidate.name.clone(),
        state: ServiceState::Missing,
        reasons: vec![Reason::NoFile],
        domains: candidate.domains.clone(),
        addresses: Vec::new(),
        kinds: candidate.kinds.clone(),
        category: from_kinds.or(picked),
        messages: candidate.messages,
    }
}

/// A new service whose candidate has left the list, known only by its draft.
fn draft_only(id: &str) -> Assessment {
    Assessment {
        id: id.to_owned(),
        name: id.to_owned(),
        state: ServiceState::Draft,
        reasons: Vec::new(),
        domains: Vec::new(),
        addresses: Vec::new(),
        kinds: Vec::new(),
        category: None,
        messages: 0,
    }
}

/// The id a new service takes: the first word of its organization, or all of
/// it when another service holds that word, so no file is ever overwritten.
fn new_service_id(organization: &str, taken: &BTreeSet<String>) -> Option<String> {
    let slug = |text: &str| {
        let words = text.to_ascii_lowercase();
        let words = words.split(|c: char| !c.is_ascii_alphanumeric() && c != '-');
        words
            .filter(|word| !word.is_empty())
            .collect::<Vec<_>>()
            .join("-")
    };
    let first = slug(organization.split('.').next().unwrap_or(organization));
    let whole = slug(organization);
    [first, whole]
        .into_iter()
        .find(|id| is_service_id(id) && !taken.contains(id))
}
