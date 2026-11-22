//! Which guide goes into a service's file for each task, and how the file
//! takes it (GM-41): a checked found guide from a Guides run, or the user's
//! own guide saved from a side-panel proposal, which wins on its task
//! (D-GM-174).

use std::collections::BTreeSet;

use freeorbit_plugin_api::PluginError;
use serde::Serialize;
use specta::Type;

use crate::services::catalog::{Category, GuideBody, GuideSection, GuideSource, TaskGuide, TaskId};
use crate::services::guide::OwnGuide;
use crate::services::guide_store::found::{FoundGuide, StoredGuide};
use crate::services::scan::FoundService;
use crate::services::web_address::{site, under_domain};

use super::GuideFile;

/// Where a file's guides came from (D-GM-162).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum ShipSource {
    /// Found guides from a Guides run, marked checked.
    Run,
    /// The user's own guides saved from a side-panel proposal.
    Panel,
    Both,
}

/// An own guide saved from a side-panel proposal, with the day it was
/// saved in the user's zone (D-GM-160).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelPick {
    pub task: String,
    pub guide: OwnGuide,
    /// `YYYY-MM-DD`, the day of Save: the file's checked date.
    pub saved: String,
    pub is_edited: bool,
}

/// One task's guide, as it goes into the file.
pub(super) struct Pick {
    pub task: TaskId,
    pub guide: StoredGuide,
    pub day: String,
    pub from_panel: bool,
    pub is_edited: bool,
}

/// What the file takes from a service's guides, and what stays here.
pub(super) struct Picked {
    pub picks: Vec<Pick>,
    /// Task names that stay on this computer: Delete account and the user's
    /// own tasks (GM-41.4, GM-41.9).
    pub left_out: Vec<String>,
}

impl Picked {
    /// Where the picks came from: the run, the side panel, or both. `None` with no picks.
    pub fn source(&self) -> Option<ShipSource> {
        let panel = self.picks.iter().any(|pick| pick.from_panel);
        let run = self.picks.iter().any(|pick| !pick.from_panel);
        match (run, panel) {
            (true, true) => Some(ShipSource::Both),
            (true, false) => Some(ShipSource::Run),
            (false, true) => Some(ShipSource::Panel),
            (false, false) => None,
        }
    }

    pub fn is_edited(&self) -> bool {
        self.picks.iter().any(|pick| pick.is_edited)
    }

    /// The newest checked or saved date among the guides written.
    pub fn newest(&self) -> String {
        self.picks
            .iter()
            .map(|pick| pick.day.clone())
            .max()
            .unwrap_or_default()
    }
}

/// The guide for each task: the side-panel guide where there is one with a
/// source (D-GM-162, D-GM-174), else a checked found guide.
pub(super) fn pick(found: &[FoundGuide], panel: &[PanelPick]) -> Picked {
    let mut picks: Vec<Pick> = Vec::new();
    let mut left_out = BTreeSet::new();
    for own in panel {
        let OwnGuide::Sections { sections, sources } = &own.guide else {
            continue;
        };
        // A guide written by hand, or with every source removed, is not
        // offered (GM-41.19).
        if sources.is_empty() {
            continue;
        }
        match TaskId::parse(&own.task) {
            Some(TaskId::DeleteAccount) => {
                left_out.insert(TaskId::DeleteAccount.label().to_owned());
            }
            Some(task) => picks.push(Pick {
                task,
                guide: StoredGuide::Covered {
                    sections: sections.clone(),
                    sources: sources.clone(),
                },
                day: own.saved.clone(),
                from_panel: true,
                is_edited: own.is_edited,
            }),
            None => {}
        }
    }
    for guide in found {
        let Some(day) = guide.checked.clone() else {
            continue;
        };
        match TaskId::parse(&guide.task) {
            // Our guides never cover Delete account (GM-16, GM-41.4).
            Some(TaskId::DeleteAccount) | None => {
                left_out.insert(guide.label.clone());
            }
            Some(task) if picks.iter().any(|pick| pick.task == task) => {}
            Some(task) => picks.push(Pick {
                task,
                guide: guide.guide.clone(),
                day,
                from_panel: false,
                is_edited: false,
            }),
        }
    }
    picks.sort_by_key(|pick| pick.task);
    Picked {
        picks,
        left_out: left_out.into_iter().collect(),
    }
}

/// A file for a service the catalog lacks: the user's category, and only the
/// domains of the guides' own links and sources, never one seen only in mail
/// (GM-41.11). A side-panel guide's link or source off the service's mail
/// domains is marked there, and is not written as a domain (D-GM-175).
pub(super) fn new_file(row: &FoundService, picks: &[Pick]) -> Result<GuideFile, PluginError> {
    let category = Category::parse(&row.category_id)
        .filter(|category| *category != Category::Unsorted)
        .ok_or_else(|| {
            PluginError::Other(format!("Put {} in a category before adding it.", row.name))
        })?;
    let mail_sites: BTreeSet<String> = row.domains.iter().map(|domain| site(domain)).collect();
    let mut domains = BTreeSet::new();
    for pick in picks {
        let StoredGuide::Covered { sections, sources } = &pick.guide else {
            continue;
        };
        let links = sections
            .iter()
            .flat_map(|s| s.links.iter().map(|l| &l.address));
        for address in links.chain(sources.iter().map(|s| &s.address)) {
            let Some(host) = host_of(address) else {
                continue;
            };
            if pick.from_panel && !mail_sites.contains(&site(&host)) {
                continue;
            }
            domains.insert(host);
        }
    }
    if domains.is_empty() {
        return Err(PluginError::Other(format!(
            "{}'s guides link no page, so no domain can be written.",
            row.name
        )));
    }
    Ok(GuideFile {
        id: file_id(&row.name),
        name: row.name.clone(),
        category: category.id().to_owned(),
        domains: domains.into_iter().collect(),
        addresses: Vec::new(),
        checked: None,
        sources: Vec::new(),
        sections: Vec::new(),
        tasks: Vec::new(),
        suggested: None,
        help: None,
    })
}

/// The host of an https address, without a leading `www.`.
pub(super) fn host_of(address: &str) -> Option<String> {
    let url = url::Url::parse(address).ok()?;
    let host = url.host_str()?.to_ascii_lowercase();
    Some(host.strip_prefix("www.").unwrap_or(&host).to_owned())
}

/// A file id from a service name: lowercase words joined by dashes.
pub(super) fn file_id(name: &str) -> String {
    let words: Vec<String> = name
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    if words.is_empty() {
        "service".to_owned()
    } else {
        words.join("-")
    }
}

/// Whether `host` is on one of the file's domains.
pub(super) fn on_domains(host: &str, domains: &[String]) -> bool {
    domains.iter().any(|domain| under_domain(host, domain))
}

/// The file's sources off its own domains, which the preview marks
/// (D-GM-175).
pub(super) fn off_site_sources(file: &GuideFile) -> Vec<String> {
    let task_sources = file.tasks.iter().flat_map(|(_, guide)| match guide {
        TaskGuide::Covered { sources, .. } => sources.iter().collect::<Vec<_>>(),
        TaskGuide::NotCovered => Vec::new(),
    });
    let mut off: Vec<String> = file
        .sources
        .iter()
        .chain(task_sources)
        .filter(|source| host_of(&source.address).is_none_or(|h| !on_domains(&h, &file.domains)))
        .map(|source| source.address.clone())
        .collect();
    off.sort();
    off.dedup();
    off
}

/// A file fails its check when a link or source is not https, or a guide's
/// link is off the service's own domains (D-GM-177). Sources may be off
/// them, marked (D-GM-175).
pub(super) fn check_links(file: &GuideFile) -> Result<(), PluginError> {
    let mut sections: Vec<&GuideSection> = file.sections.iter().collect();
    let mut sources: Vec<&GuideSource> = file.sources.iter().collect();
    for (_, guide) in &file.tasks {
        if let TaskGuide::Covered {
            sections: more,
            sources: also,
            ..
        } = guide
        {
            sections.extend(more);
            sources.extend(also);
        }
    }
    for link in sections.iter().flat_map(|s| s.links.iter()) {
        let https = link.address.starts_with("https://");
        let own = host_of(&link.address).is_some_and(|h| on_domains(&h, &file.domains));
        if !https || !own {
            return Err(PluginError::Other(format!(
                "{}'s link \"{}\" is not an https page on {}.",
                file.name,
                link.label,
                file.domains.join(", ")
            )));
        }
    }
    if let Some(source) = sources.iter().find(|s| !s.address.starts_with("https://")) {
        return Err(PluginError::Other(format!(
            "{}'s source \"{}\" is not an https page.",
            file.name, source.label
        )));
    }
    Ok(())
}

/// Put one guide into the file. One that still matches ours changes only
/// the date and sources (GM-41.6).
pub(super) fn apply(file: &mut GuideFile, pick: &Pick) {
    let day = Some(pick.day.clone());
    if pick.task == TaskId::ChangeEmail {
        // The file's top-level guide is Change email.
        if let StoredGuide::Covered { sections, sources } = &pick.guide {
            if !matches(&file.sections, sections) {
                file.sections = sections.clone();
            }
            file.sources = sources.clone();
            file.checked = day;
        }
        return;
    }
    let next = match &pick.guide {
        StoredGuide::Covered { sections, sources } => {
            let kept = file.tasks.iter().find_map(|(id, old)| match old {
                TaskGuide::Covered { sections: old, .. }
                    if *id == pick.task && matches(old, sections) =>
                {
                    Some(old.clone())
                }
                _ => None,
            });
            TaskGuide::Covered {
                sections: kept.unwrap_or_else(|| sections.clone()),
                sources: sources.clone(),
                checked: day,
            }
        }
        StoredGuide::NotCovered => TaskGuide::NotCovered,
    };
    match file.tasks.iter_mut().find(|(id, _)| *id == pick.task) {
        Some((_, old)) => *old = next,
        None => {
            file.tasks.push((pick.task, next));
            file.tasks.sort_by_key(|(id, _)| *id);
        }
    }
}

/// The file with its checked dates and sources taken out, so two files that
/// differ only there compare equal (GM-41.15).
pub(super) fn without_dates(file: &GuideFile) -> GuideFile {
    let mut file = file.clone();
    file.checked = None;
    file.sources.clear();
    for (_, guide) in &mut file.tasks {
        if let TaskGuide::Covered {
            sources, checked, ..
        } = guide
        {
            sources.clear();
            *checked = None;
        }
    }
    file
}

/// Whether two guides are the same after trimming spaces; case counts
/// (GM-41.10).
pub(super) fn matches(a: &[GuideSection], b: &[GuideSection]) -> bool {
    fn trimmed(sections: &[GuideSection]) -> Vec<GuideSection> {
        sections
            .iter()
            .map(|section| {
                let mut section = section.clone();
                section.heading = section.heading.trim().to_owned();
                section.body = match section.body {
                    GuideBody::Paragraph { text } => GuideBody::Paragraph {
                        text: text.trim().to_owned(),
                    },
                    GuideBody::Steps { steps } => GuideBody::Steps {
                        steps: steps.iter().map(|s| s.trim().to_owned()).collect(),
                    },
                };
                for link in &mut section.links {
                    link.label = link.label.trim().to_owned();
                    link.address = link.address.trim().to_owned();
                }
                section
            })
            .collect()
    }
    trimmed(a) == trimmed(b)
}
