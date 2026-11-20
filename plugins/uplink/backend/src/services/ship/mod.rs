//! Add to shipped catalog (GM-41), in a developer build only: the
//! `dev-catalog` feature, which only `pnpm dev` turns on (D-GM-074, D-GM-136).
//! It writes one service file into the repository copy's
//! `plugins/uplink/data/services`, from the service's checked found guides.
//!
//! The plugin never sees where that folder is. The app reads the folder's
//! service files and passes them in, and the write goes through the folder
//! the user picked (D-GM-135). What is written comes from the catalog and the
//! found guides only: never a count, a kind, a mail date, an address, an
//! unsubscribe link, or a flag from the archive (GM-41.3).

#[cfg(not(debug_assertions))]
compile_error!("dev-catalog writes into a repository copy and is for developer builds only");

mod file;

use std::collections::BTreeSet;

use freeorbit_plugin_api::{PluginContext, PluginError};
use serde::Serialize;
use specta::Type;

use crate::services::catalog::{Category, GuideBody, GuideSection, TaskGuide, TaskId};
use crate::services::guide::shipped_for;
use crate::services::guide_store::found::{found_guides, FoundGuide, StoredGuide};
use crate::services::scan::{load_visible, FoundService};
pub use file::{load_catalog, GuideFile};

/// The save-folder key for the repository copy's services folder.
pub const SHIP_TARGET: &str = "dev-catalog-services";

/// The folder, under the repository copy, that holds the service files.
pub const SERVICES_FOLDER: &str = "plugins/uplink/data/services";

/// What the dialog shows before anything is written (gm-guides-ship).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShipPreview {
    pub name: String,
    /// Such as `chase.toml`.
    pub file_name: String,
    /// The file under the repository copy, such as
    /// `plugins/uplink/data/services/chase.toml`.
    pub path: String,
    /// The file in the repository copy now, if there is one.
    pub before: Option<String>,
    /// The file as it will be written.
    pub after: String,
    /// The newest checked date among the guides written.
    pub checked: String,
    /// Found guides that stay on this computer, by task name: Delete account
    /// and the user's own tasks (GM-41.4, GM-41.9).
    pub left_out: Vec<String>,
}

/// The file Add to shipped catalog would write for `organization`, beside
/// the repository copy's service files (`files`, by file name).
pub fn ship_preview(
    ctx: &PluginContext,
    organization: &str,
    files: &[(String, String)],
) -> Result<ShipPreview, PluginError> {
    let (rows, _) = load_visible(ctx)?;
    let row = rows
        .into_iter()
        .find(|row| row.organization == organization)
        .ok_or_else(|| PluginError::Other("That service is not on the checklist.".into()))?;
    let found: Vec<FoundGuide> = found_guides(ctx)?
        .into_values()
        .filter(|guide| guide.organization == organization)
        .collect();
    preview(&row, &found, files)
}

/// Write the file the preview shows, into the folder picked as the
/// repository copy's services folder. Nothing is committed (GM-41.5).
pub fn ship_write(
    ctx: &PluginContext,
    organization: &str,
    files: &[(String, String)],
) -> Result<ShipPreview, PluginError> {
    let shown = ship_preview(ctx, organization, files)?;
    write(ctx, &shown)?;
    Ok(shown)
}

/// Write only the previewed service's file; every other file in the folder
/// stays as it was (GM-41.13).
fn write(ctx: &PluginContext, shown: &ShipPreview) -> Result<(), PluginError> {
    ctx.save_in_folder(SHIP_TARGET, &shown.file_name, |out| {
        std::io::Write::write_all(out, shown.after.as_bytes())?;
        Ok(())
    })
}

fn preview(
    row: &FoundService,
    found: &[FoundGuide],
    files: &[(String, String)],
) -> Result<ShipPreview, PluginError> {
    let catalog = load_catalog(files)?;
    let mut left_out = Vec::new();
    let mut checked: Vec<(TaskId, &FoundGuide, String)> = Vec::new();
    for guide in found {
        let Some(day) = guide.checked.clone() else {
            continue;
        };
        match TaskId::parse(&guide.task) {
            // Our guides never cover Delete account (GM-16, GM-41.4).
            Some(TaskId::DeleteAccount) | None => left_out.push(guide.label.clone()),
            Some(task) => checked.push((task, guide, day)),
        }
    }
    left_out.sort();
    if checked.is_empty() {
        return Err(PluginError::Other(format!(
            "{} has no checked found guide to add.",
            row.name
        )));
    }
    checked.sort_by_key(|(task, _, _)| *task);
    let mut file = match shipped_for(row, &catalog) {
        // A service the catalog has keeps its own category (GM-41.8).
        Some(service) => GuideFile::from_catalog(&catalog, &service.id)
            .ok_or_else(|| PluginError::Other("The catalog lost that service.".into()))?,
        None => new_file(row, checked.iter().map(|(_, guide, _)| *guide))?,
    };
    for (task, guide, day) in &checked {
        apply(&mut file, *task, &guide.guide, day);
    }
    let file_name = format!("{}.toml", file.id);
    let before = files
        .iter()
        .find(|(name, _)| *name == file_name)
        .map(|(_, text)| text.clone());
    let after = file.render(before.as_deref())?;
    file.prove_loads(&after, files)?;
    let newest = checked
        .iter()
        .map(|(_, _, day)| day.clone())
        .max()
        .unwrap_or_default();
    Ok(ShipPreview {
        name: file.name.clone(),
        path: format!("{SERVICES_FOLDER}/{file_name}"),
        file_name,
        before,
        after,
        checked: newest,
        left_out,
    })
}

/// A file for a service the catalog lacks: the user's category, and only the
/// domains of the guide's own links and sources, never one seen only in mail
/// (GM-41.11).
fn new_file<'a>(
    row: &FoundService,
    guides: impl Iterator<Item = &'a FoundGuide>,
) -> Result<GuideFile, PluginError> {
    let category = Category::parse(&row.category_id)
        .filter(|category| *category != Category::Unsorted)
        .ok_or_else(|| {
            PluginError::Other(format!("Put {} in a category before adding it.", row.name))
        })?;
    let mut domains = BTreeSet::new();
    for guide in guides {
        if let StoredGuide::Covered { sections, sources } = &guide.guide {
            let links = sections
                .iter()
                .flat_map(|s| s.links.iter().map(|l| &l.address));
            for address in links.chain(sources.iter().map(|s| &s.address)) {
                if let Some(host) = host_of(address) {
                    domains.insert(host);
                }
            }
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
fn host_of(address: &str) -> Option<String> {
    let url = url::Url::parse(address).ok()?;
    let host = url.host_str()?.to_ascii_lowercase();
    Some(host.strip_prefix("www.").unwrap_or(&host).to_owned())
}

/// A file id from a service name: lowercase words joined by dashes.
fn file_id(name: &str) -> String {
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

/// Put one checked found guide into the file. One that still matches ours
/// changes only the date and sources (GM-41.6).
fn apply(file: &mut GuideFile, task: TaskId, guide: &StoredGuide, day: &str) {
    let day = Some(day.to_owned());
    if task == TaskId::ChangeEmail {
        // The file's top-level guide is Change email.
        if let StoredGuide::Covered { sections, sources } = guide {
            if !matches(&file.sections, sections) {
                file.sections = sections.clone();
            }
            file.sources = sources.clone();
            file.checked = day;
        }
        return;
    }
    let next = match guide {
        StoredGuide::Covered { sections, sources } => {
            let kept = file.tasks.iter().find_map(|(id, old)| match old {
                TaskGuide::Covered { sections: old, .. }
                    if *id == task && matches(old, sections) =>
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
    match file.tasks.iter_mut().find(|(id, _)| *id == task) {
        Some((_, old)) => *old = next,
        None => {
            file.tasks.push((task, next));
            file.tasks.sort_by_key(|(id, _)| *id);
        }
    }
}

/// Whether two guides are the same after trimming spaces; case counts
/// (GM-41.10).
fn matches(a: &[GuideSection], b: &[GuideSection]) -> bool {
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

#[cfg(test)]
mod tests;
