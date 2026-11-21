//! Add to shipped catalog (GM-41), in a developer build only: the
//! `dev-catalog` feature, which only `pnpm dev` turns on (D-GM-074, D-GM-136).
//! It writes service files into the repository copy's
//! `plugins/uplink/data/services`, one or several at once (D-GM-156 to
//! D-GM-159), from checked found guides and own guides saved from a
//! side-panel proposal (D-GM-160 to D-GM-163).
//!
//! The plugin never sees where that folder is. The app reads the folder's
//! service files and passes them in, and the write goes through the folder
//! the user picked (D-GM-135). What is written comes from the catalog and the
//! found guides only: never a count, a kind, a mail date, an address, an
//! unsubscribe link, or a flag from the archive (GM-41.3).

#[cfg(not(debug_assertions))]
compile_error!("dev-catalog writes into a repository copy and is for developer builds only");

mod file;
mod pick;

use std::collections::{BTreeMap, BTreeSet};

use freeorbit_plugin_api::{PluginContext, PluginError};
use serde::Serialize;
use specta::Type;

use crate::mail::day::Clock;
use crate::services::catalog::Catalog;
use crate::services::guide::{shipped_for, OwnGuide};
use crate::services::guide_store::found::{found_guides, FoundGuide};
use crate::services::scan::{load_visible, FoundService};
use crate::services::store::{panel_guides, PanelGuide};
pub use file::{load_catalog, GuideFile};
use pick::{apply, check_links, new_file, off_site_sources, without_dates};
pub use pick::{PanelPick, ShipSource};

/// The save-folder key for the repository copy's services folder.
pub const SHIP_TARGET: &str = "dev-catalog-services";

/// The folder, under the repository copy, that holds the service files.
pub const SERVICES_FOLDER: &str = "plugins/uplink/data/services";

/// What a write does to a service's file (D-GM-157).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum ShipChange {
    New,
    Changed,
    /// The guides still match ours: only checked dates and sources change
    /// (D-GM-158).
    DateOnly,
}

/// What the dialog shows before anything is written (gm-guides-ship).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShipPreview {
    pub organization: String,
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
    pub change: ShipChange,
    /// The newest checked or saved date among the guides written.
    pub checked: String,
    pub source: ShipSource,
    /// A side-panel guide was edited after Save (D-GM-163).
    pub edited: bool,
    /// Task names that stay on this computer: Delete account and the user's
    /// own tasks (GM-41.4, GM-41.9).
    pub left_out: Vec<String>,
    /// Sources off the service's domains, marked (D-GM-175).
    pub off_site: Vec<String>,
}

/// One service on the Shipping list (gm-guides-shiplist): its preview, or
/// why it cannot be written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShipRow {
    pub organization: String,
    pub name: String,
    pub category: String,
    /// The tasks whose guides go in, by name.
    pub tasks: Vec<String>,
    pub preview: Option<ShipPreview>,
    pub problem: Option<String>,
}

/// What a write did for one service: written, or why not (D-GM-159).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShipWritten {
    pub organization: String,
    pub name: String,
    pub file_name: Option<String>,
    pub problem: Option<String>,
}

/// One service the user is writing, with the file the preview showed it
/// replacing, so a change since is caught (D-GM-177).
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShipShown {
    pub organization: String,
    pub before: Option<String>,
}

/// Everything a preview reads, once for every service.
struct Sources {
    rows: Vec<FoundService>,
    found: BTreeMap<String, Vec<FoundGuide>>,
    panel: BTreeMap<String, Vec<PanelPick>>,
}

fn read(ctx: &PluginContext) -> Result<Sources, PluginError> {
    let (rows, _) = load_visible(ctx)?;
    let mut found: BTreeMap<String, Vec<FoundGuide>> = BTreeMap::new();
    for guide in found_guides(ctx)?.into_values() {
        found
            .entry(guide.organization.clone())
            .or_default()
            .push(guide);
    }
    let clock = Clock::of(ctx);
    let mut panel: BTreeMap<String, Vec<PanelPick>> = BTreeMap::new();
    for own in ctx.with_db(|conn| Ok(panel_guides(conn)?))? {
        if let Some(pick) = panel_pick(&own, &clock) {
            panel
                .entry(own.organization.clone())
                .or_default()
                .push(pick);
        }
    }
    Ok(Sources { rows, found, panel })
}

/// A side-panel guide with its Save day in the user's zone. One that no
/// longer parses is skipped.
fn panel_pick(own: &PanelGuide, clock: &Clock) -> Option<PanelPick> {
    let guide: OwnGuide = serde_json::from_str(&own.guide).ok()?;
    let at: jiff::Timestamp = own.saved_at.parse().ok()?;
    Some(PanelPick {
        task: own.task.clone(),
        guide,
        saved: at.to_zoned_datetime(clock.zone.clone()).date().to_string(),
        is_edited: own.is_edited,
    })
}

impl Sources {
    /// One service's found guides and side-panel guides.
    fn for_org(&self, organization: &str) -> (&[FoundGuide], &[PanelPick]) {
        (
            self.found.get(organization).map_or(&[], Vec::as_slice),
            self.panel.get(organization).map_or(&[], Vec::as_slice),
        )
    }

    fn row(&self, organization: &str) -> Result<&FoundService, PluginError> {
        self.rows
            .iter()
            .find(|row| row.organization == organization)
            .ok_or_else(|| PluginError::Other("That service is not on the checklist.".into()))
    }

    /// One service's preview, checked as fully as a write checks it.
    fn preview(
        &self,
        row: &FoundService,
        catalog: &Catalog,
        files: &[(String, String)],
    ) -> Result<ShipPreview, PluginError> {
        let (found, panel) = self.for_org(&row.organization);
        preview_in(row, found, panel, catalog, files, Proof::Whole)
    }
}

/// The file Add to shipped catalog would write for `organization`, beside
/// the repository copy's service files (`files`, by file name).
pub fn ship_preview(
    ctx: &PluginContext,
    organization: &str,
    files: &[(String, String)],
) -> Result<ShipPreview, PluginError> {
    let sources = read(ctx)?;
    let catalog = load_catalog(files)?;
    sources.preview(sources.row(organization)?, &catalog, files)
}

/// The tabs whose own guide, saved from a side-panel proposal, Add to
/// shipped catalog would take, so the button shows only there (GM-41.19).
pub fn ship_panel_tasks(
    ctx: &PluginContext,
    organization: &str,
) -> Result<Vec<String>, PluginError> {
    let sources = read(ctx)?;
    let (_, panel) = sources.for_org(organization);
    Ok(pick::pick(&[], panel)
        .picks
        .iter()
        .map(|pick| pick.task.id().to_owned())
        .collect())
}

/// The Shipping list: each service with a guide to add whose file would
/// differ from the repository copy's (D-GM-156), in name order. Those whose
/// guides still match ours are in it as date only, for the list to count
/// (D-GM-158).
pub fn ship_list(
    ctx: &PluginContext,
    files: &[(String, String)],
) -> Result<Vec<ShipRow>, PluginError> {
    let sources = read(ctx)?;
    // Parsed once for every row (PERF-060); each row's file is proved
    // beside the others only when it is written.
    let catalog = load_catalog(files)?;
    let mut list = Vec::new();
    for row in &sources.rows {
        let (found, panel) = sources.for_org(&row.organization);
        let picked = pick::pick(found, panel);
        if picked.picks.is_empty() {
            continue;
        }
        let tasks = picked
            .picks
            .iter()
            .map(|p| p.task.label().to_owned())
            .collect();
        let (preview, problem) = match preview_in(row, found, panel, &catalog, files, Proof::Own) {
            // Writing it would change nothing.
            Ok(shown) if shown.before.as_deref() == Some(shown.after.as_str()) => continue,
            Ok(shown) => (Some(shown), None),
            Err(err) => (None, Some(err.to_string())),
        };
        list.push(ShipRow {
            organization: row.organization.clone(),
            name: row.name.clone(),
            category: row.category.clone(),
            tasks,
            preview,
            problem,
        });
    }
    list.sort_by_key(|row| row.name.to_lowercase());
    Ok(list)
}

/// Write the files the preview showed, into the folder picked as the
/// repository copy's services folder. Nothing is committed (GM-41.5).
///
/// Every file is checked before any is written; those that pass are written
/// one by one, whole, and each that fails is named with why (D-GM-159). A
/// file fails when it does not load, a link fails its checks, it is in
/// `locked` (read-only in the copy), or it changed since the preview showed
/// it (D-GM-177).
pub fn ship_write(
    ctx: &PluginContext,
    shown: &[ShipShown],
    files: &[(String, String)],
    locked: &BTreeSet<String>,
) -> Result<Vec<ShipWritten>, PluginError> {
    let sources = read(ctx)?;
    let catalog = load_catalog(files)?;
    let mut checked = Vec::new();
    for item in shown {
        let row = sources.row(&item.organization)?;
        let result = sources.preview(row, &catalog, files).and_then(|preview| {
            if preview.before != item.before {
                Err(PluginError::Other(format!(
                    "{} changed in your copy after the preview showed it. Open the preview again.",
                    preview.file_name
                )))
            } else if locked.contains(&preview.file_name) {
                Err(PluginError::Other(format!(
                    "{} is read-only in your copy.",
                    preview.file_name
                )))
            } else {
                Ok(preview)
            }
        });
        checked.push((row, result));
    }
    let mut written = Vec::new();
    for (row, result) in checked {
        let done = result.and_then(|preview| write(ctx, &preview).map(|()| preview.file_name));
        written.push(match done {
            Ok(file_name) => ShipWritten {
                organization: row.organization.clone(),
                name: row.name.clone(),
                file_name: Some(file_name),
                problem: None,
            },
            Err(err) => ShipWritten {
                organization: row.organization.clone(),
                name: row.name.clone(),
                file_name: None,
                problem: Some(err.to_string()),
            },
        });
    }
    Ok(written)
}

/// Write only the previewed service's file; every other file in the folder
/// stays as it was (GM-41.13). The write is whole or not at all.
fn write(ctx: &PluginContext, shown: &ShipPreview) -> Result<(), PluginError> {
    ctx.save_in_folder(SHIP_TARGET, &shown.file_name, |out| {
        std::io::Write::write_all(out, shown.after.as_bytes())?;
        Ok(())
    })
}

/// How far a preview proves its file loads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Proof {
    /// Beside every other service file, as a write needs (D-GM-177).
    Whole,
    /// Its own text only, for the list (PERF-060).
    Own,
}

/// A preview for one service, with the catalog parsed for it.
#[cfg(test)]
fn preview(
    row: &FoundService,
    found: &[FoundGuide],
    panel: &[PanelPick],
    files: &[(String, String)],
) -> Result<ShipPreview, PluginError> {
    preview_in(
        row,
        found,
        panel,
        &load_catalog(files)?,
        files,
        Proof::Whole,
    )
}

fn preview_in(
    row: &FoundService,
    found: &[FoundGuide],
    panel: &[PanelPick],
    catalog: &Catalog,
    files: &[(String, String)],
    proof: Proof,
) -> Result<ShipPreview, PluginError> {
    let picked = pick::pick(found, panel);
    let left_out = picked.left_out.clone();
    let source = picked.source().ok_or_else(|| {
        PluginError::Other(format!("{} has no checked found guide to add.", row.name))
    })?;
    let old =
        shipped_for(row, catalog).and_then(|service| GuideFile::from_catalog(catalog, &service.id));
    let mut file = match &old {
        // A service the catalog has keeps its own category (GM-41.8).
        Some(old) => old.clone(),
        None => new_file(row, &picked.picks)?,
    };
    for pick in &picked.picks {
        apply(&mut file, pick);
    }
    check_links(&file)?;
    let file_name = format!("{}.toml", file.id);
    let before = files
        .iter()
        .find(|(name, _)| *name == file_name)
        .map(|(_, text)| text.clone());
    let after = file.render(before.as_deref())?;
    match proof {
        Proof::Whole => file.prove_loads(&after, files)?,
        Proof::Own => file.prove_loads(&after, &[])?,
    }
    let change = match &old {
        None => ShipChange::New,
        Some(old) if without_dates(old) == without_dates(&file) => ShipChange::DateOnly,
        Some(_) => ShipChange::Changed,
    };
    Ok(ShipPreview {
        organization: row.organization.clone(),
        name: file.name.clone(),
        path: format!("{SERVICES_FOLDER}/{file_name}"),
        file_name,
        before,
        after,
        change,
        checked: picked.newest(),
        source,
        edited: picked.is_edited(),
        left_out,
        off_site: off_site_sources(&file),
    })
}

#[cfg(test)]
mod tests;
