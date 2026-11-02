//! The checks in `apply`, from `catalog-tool.md`. The shape is checked first,
//! so a bad response costs no page reads.

use std::collections::BTreeSet;

use dealphabet_degoogle_gmail::{Category, GuideBody, GuideSection, GuideSource};
use reqwest::Url;

use crate::error::{CatalogError, Result};
use crate::pages::{PageAnswer, Pages};
use crate::response::{guide_section, Response, SignInEmail, WireLink, WireSection};
use crate::service_file::GuideFile;
use crate::state::SourceEntry;

const MAX_SECTIONS: usize = 12;
const MAX_STEPS: usize = 20;
const MAX_LINKS: usize = 6;
const MAX_SOURCES: usize = 10;
const MAX_TEXT: usize = 2_000;

/// What a response is checked against.
#[derive(Debug, Clone, Copy)]
pub struct Subject<'a> {
    pub id: &'a str,
    pub domains: &'a [String],
    /// The guide as it stands. None for a new service.
    pub current: Option<&'a GuideFile>,
}

/// A response that passed: the guide it leaves, and its pages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedResponse {
    pub category: String,
    pub sections: Vec<GuideSection>,
    pub sources: Vec<GuideSource>,
    pub hashes: Vec<SourceEntry>,
}

fn refuse<T>(reason: impl Into<String>) -> Result<T> {
    Err(CatalogError::new(reason))
}

/// Run every check on one response. Pages are read last.
pub fn check_response(
    response: &Response,
    subject: Subject<'_>,
    pages: &dyn Pages,
) -> Result<CheckedResponse> {
    if response.id != subject.id {
        return refuse(format!(
            "It answers `{}`, and the file is for `{}`.",
            response.id, subject.id
        ));
    }
    let category = category(response, subject)?;
    let sections = sections(response, subject)?;
    check_sign_in_email(response, &sections)?;
    check_sources(response, subject.domains)?;
    let sources: Vec<GuideSource> = response
        .sources
        .iter()
        .map(|source| GuideSource {
            label: source.label.trim().to_owned(),
            address: source.address.trim().to_owned(),
        })
        .collect();
    let hashes = read_pages(&sources, &sections, pages)?;
    Ok(CheckedResponse {
        category,
        sections,
        sources,
        hashes,
    })
}

fn category(response: &Response, subject: Subject<'_>) -> Result<String> {
    let given = response.category.as_deref();
    let known = |id: &str| Category::parse(id).is_some_and(|c| c != Category::Unsorted);
    if let Some(id) = given.filter(|id| !known(id)) {
        return refuse(format!("`{id}` is not a known category."));
    }
    match (subject.current, given) {
        (Some(current), Some(id)) if id != current.category => {
            refuse("A refresh keeps its category, so leave it out.")
        }
        (Some(current), _) => Ok(current.category.clone()),
        (None, Some(id)) => Ok(id.to_owned()),
        (None, None) => refuse("A new service needs a category."),
    }
}

fn sections(response: &Response, subject: Subject<'_>) -> Result<Vec<GuideSection>> {
    if response.unchanged {
        if !response.sections.is_empty() {
            return refuse("An unchanged guide has no sections in its response.");
        }
        return match subject.current {
            Some(current) if !current.sections.is_empty() => Ok(current.sections.clone()),
            _ => refuse("There is no guide to leave unchanged."),
        };
    }
    if response.sections.is_empty() || response.sections.len() > MAX_SECTIONS {
        return refuse(format!("A guide needs 1 to {MAX_SECTIONS} sections."));
    }
    response.sections.iter().map(section).collect()
}

fn section(section: &WireSection) -> Result<GuideSection> {
    let heading = section.heading.trim();
    if heading.is_empty() || heading.len() > MAX_TEXT {
        return refuse("Every section needs a heading.");
    }
    let Some(checked) = guide_section(section) else {
        return refuse(format!(
            "Section `{heading}` needs text or steps, not both."
        ));
    };
    let filled = |text: &String| !text.is_empty() && text.len() <= MAX_TEXT;
    let body_fits = match &checked.body {
        GuideBody::Paragraph { text } => filled(text),
        GuideBody::Steps { steps } => {
            !steps.is_empty() && steps.len() <= MAX_STEPS && steps.iter().all(filled)
        }
    };
    if !body_fits {
        return refuse(format!("Section `{heading}` has empty or oversized text."));
    }
    if section.links.len() > MAX_LINKS {
        return refuse(format!("Section `{heading}` has too many links."));
    }
    for link in &section.links {
        check_link(link)?;
    }
    Ok(checked)
}

fn check_link(link: &WireLink) -> Result<Url> {
    let address = link.address.trim();
    if link.label.trim().is_empty() || link.label.len() > MAX_TEXT {
        return refuse(format!("`{address}` needs a label."));
    }
    public_https(address)
        .ok_or_else(|| CatalogError::new(format!("`{address}` is not a public https address.")))
}

/// An `https` address on a named host, with no user part to hide the real
/// host behind. This reads only the text: a name can still resolve to this
/// computer, where the check of the certificate is what stops it.
fn public_https(address: &str) -> Option<Url> {
    let url = Url::parse(address).ok()?;
    let named = url.domain().is_some_and(|host| host != "localhost");
    let plain = url.username().is_empty() && url.password().is_none();
    (url.scheme() == "https" && named && plain).then_some(url)
}

fn check_sign_in_email(response: &Response, sections: &[GuideSection]) -> Result<()> {
    match response.sign_in_email {
        SignInEmail::NoSetting => Ok(()),
        SignInEmail::NotInSources if response.notes.trim().is_empty() => {
            refuse("Say in notes that the sources do not cover the sign-in email.")
        }
        SignInEmail::NotInSources => Ok(()),
        SignInEmail::Covered if sections.iter().any(names_email) => Ok(()),
        SignInEmail::Covered => refuse("The guide does not say how to change the sign-in email."),
    }
}

fn names_email(section: &GuideSection) -> bool {
    let names = |text: &str| {
        let lower = text.to_lowercase();
        lower.contains("email") || lower.contains("e-mail")
    };
    names(&section.heading)
        || match &section.body {
            GuideBody::Paragraph { text } => names(text),
            GuideBody::Steps { steps } => steps.iter().any(|step| names(step)),
        }
}

fn check_sources(response: &Response, domains: &[String]) -> Result<()> {
    if response.sources.is_empty() || response.sources.len() > MAX_SOURCES {
        return refuse(format!("A guide needs 1 to {MAX_SOURCES} sources."));
    }
    let mut on_domain = false;
    for source in &response.sources {
        let url = check_link(source)?;
        let host = url.domain().unwrap_or_default().to_ascii_lowercase();
        on_domain |= domains
            .iter()
            .any(|domain| host == *domain || host.ends_with(&format!(".{domain}")));
    }
    let explained = response
        .off_domain_reason
        .as_deref()
        .is_some_and(|reason| !reason.trim().is_empty());
    if on_domain || explained {
        Ok(())
    } else {
        refuse("No source is on a domain of the service, and the response does not say why.")
    }
}

/// Every link and source must answer. A page that blocks the tool passes with
/// an empty hash, and one that is gone or moved off its host does not.
fn read_pages(
    sources: &[GuideSource],
    sections: &[GuideSection],
    pages: &dyn Pages,
) -> Result<Vec<SourceEntry>> {
    let source_addresses = sources.iter().map(|source| source.address.as_str());
    let link_addresses = sections
        .iter()
        .flat_map(|section| section.links.iter().map(|link| link.address.as_str()));
    let mut hashes = Vec::with_capacity(sources.len());
    let mut seen = BTreeSet::new();
    for address in source_addresses.clone().chain(link_addresses) {
        if !seen.insert(address) {
            continue;
        }
        let answer = pages.fetch(address);
        if let PageAnswer::Failed(why) = &answer {
            return refuse(format!("`{address}` does not answer: {why}."));
        }
        if source_addresses.clone().any(|source| source == address) {
            hashes.push(SourceEntry {
                address: address.to_owned(),
                hash: answer.hash(),
                changed: false,
            });
        }
    }
    Ok(hashes)
}
