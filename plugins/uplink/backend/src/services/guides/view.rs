//! What the Guides tab shows and what its controls do, for the shell's
//! commands (GM-35 to GM-38, GM-40).

use std::collections::BTreeMap;

use freeorbit_plugin_api::{PluginContext, PluginError};
use serde::{Deserialize, Serialize};
use specta::Type;

use super::check::{check_rows, GuideCheckRow};
use super::list::{apply_ticks, lists, GuideLists, Reads};
use super::store::{self, RunKind, RunState, ServiceState};
use crate::services::catalog::{shipped, TaskId};
use crate::services::guide_store::flags::{self, GuideWhich};
use crate::services::guide_store::found::{self, StoredGuide};
use crate::services::guide_store::today;

/// One service in the latest run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RunRow {
    pub organization: String,
    pub name: String,
    /// Its checklist category, as Find new shows it (gm-guides-run).
    pub category: String,
    pub state: ServiceState,
    pub reason: Option<String>,
    #[specta(type = specta_typescript::Number)]
    pub cost_cents: u32,
    /// For a service done: how many tasks and sources it found.
    pub found: Option<String>,
}

/// The latest run, for its progress and summary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RunView {
    #[specta(type = specta_typescript::Number)]
    pub id: i64,
    pub kind: RunKind,
    /// The user saw its summary and went back to the list.
    pub seen: bool,
    pub started: String,
    #[specta(type = specta_typescript::Number)]
    pub cap_cents: u32,
    #[specta(type = specta_typescript::Number)]
    pub spent_cents: u32,
    pub state: RunState,
    /// Claude's words when it refused the account, without the key.
    pub said: Option<String>,
    pub services: Vec<RunRow>,
}

/// Everything the tab draws.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct GuidesView {
    pub lists: GuideLists,
    /// Check existing's rows, in the checklist's order (GM-39).
    pub check: Vec<GuideCheckRow>,
    pub run: Option<RunView>,
}

fn cents(micros: u64) -> u32 {
    u32::try_from(micros.div_ceil(10_000)).unwrap_or(u32::MAX)
}

/// The tab's lists and its latest run.
pub fn guides(ctx: &PluginContext) -> Result<GuidesView, PluginError> {
    guides_from(ctx, &Reads::read(ctx)?)
}

/// The view, from the checklist and found guides read once (MOD-201).
fn guides_from(ctx: &PluginContext, reads: &Reads) -> Result<GuidesView, PluginError> {
    let lists = lists(ctx, shipped(), reads)?;
    let check = check_list(ctx, reads)?;
    view_of(ctx, reads, lists, check)
}

/// Check existing's rows, without what each would send.
fn check_list(ctx: &PluginContext, reads: &Reads) -> Result<Vec<GuideCheckRow>, PluginError> {
    Ok(check_rows(ctx, shipped(), reads)?
        .into_iter()
        .map(|(row, _)| row)
        .collect())
}

/// The view from lists already built, with the latest run.
fn view_of(
    ctx: &PluginContext,
    reads: &Reads,
    lists: GuideLists,
    check: Vec<GuideCheckRow>,
) -> Result<GuidesView, PluginError> {
    let names: BTreeMap<&str, (&str, &str)> = reads
        .services
        .iter()
        .map(|r| {
            (
                r.organization.as_str(),
                (r.name.as_str(), r.category.as_str()),
            )
        })
        .collect();
    let run = ctx.with_db(|conn| store::run(conn, None))?;
    // Each service's tasks and sources found in the latest run, gathered in
    // one pass over the found guides (PERF-036).
    let mut found_in_run: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    if let Some(run) = &run {
        for guide in reads.found.values().filter(|g| g.run == run.id) {
            let sources = match &guide.guide {
                StoredGuide::Covered { sources, .. } => sources.len(),
                StoredGuide::NotCovered => 0,
            };
            let entry = found_in_run.entry(guide.organization.as_str()).or_default();
            entry.0 += 1;
            entry.1 += sources;
        }
    }
    let summary = |organization: &str| -> Option<String> {
        let &(tasks, sources) = found_in_run.get(organization)?;
        // As the ui-kit's counted: the noun for one and for many (MOD-247).
        let counted =
            |n: usize, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
        Some(format!(
            "{}, {}",
            counted(tasks, "task", "tasks"),
            counted(sources, "source", "sources")
        ))
    };
    let run = run.map(|run| RunView {
        id: run.id,
        kind: run.kind,
        seen: run.seen,
        started: run.started,
        cap_cents: run.cap_cents,
        spent_cents: cents(run.spent_micros),
        state: run.state,
        said: run.said,
        services: run
            .services
            .into_iter()
            .map(|s| {
                let (name, category) = names
                    .get(s.organization.as_str())
                    .copied()
                    .unwrap_or((&s.organization, ""));
                RunRow {
                    found: summary(&s.organization),
                    name: name.to_owned(),
                    category: category.to_owned(),
                    organization: s.organization,
                    state: s.state,
                    reason: s.reason,
                    cost_cents: cents(s.cost_micros),
                }
            })
            .collect(),
    });
    Ok(GuidesView { lists, check, run })
}

/// Tick or untick services in Find new or Check existing. The first change
/// keeps the default ticks it started from, and from then on the user's ticks
/// stay (GM-36.3, GM-39.3).
pub fn set_ticks(
    ctx: &PluginContext,
    kind: RunKind,
    changes: &BTreeMap<String, bool>,
) -> Result<GuidesView, PluginError> {
    let reads = Reads::read(ctx)?;
    // Both lists are built once, ticked in place, and drawn (PERF-042).
    let mut lists = lists(ctx, shipped(), &reads)?;
    let mut check = check_list(ctx, &reads)?;
    let ticks = match kind {
        RunKind::Find => apply_ticks(&mut lists.find_new, changes),
        RunKind::Check => apply_ticks(&mut check, changes),
    };
    ctx.with_tx(|conn| store::set_ticks(conn, kind, &ticks))?;
    view_of(ctx, &reads, lists, check)
}

/// Ask Delete account for one service from its Find new row, or stop asking
/// it (GM-36.4).
pub fn ask_delete_account(
    ctx: &PluginContext,
    organization: &str,
    on: bool,
) -> Result<GuidesView, PluginError> {
    ctx.with_db(|conn| store::set_delete_asked(conn, organization, on))?;
    guides(ctx)
}

/// Pick a task for every ticked service in the next Find new run, or leave
/// it out (GM-36.12, D-GM-223). Unsubscribe is never a run's task.
pub fn pick_task(ctx: &PluginContext, task: TaskId, on: bool) -> Result<GuidesView, PluginError> {
    if task == TaskId::Unsubscribe {
        return Err(PluginError::Other(
            "Unsubscribe is not a run's task.".into(),
        ));
    }
    ctx.with_db(|conn| store::set_task_pick(conn, task, on))?;
    guides(ctx)
}

/// Flag our guide or a found guide on a task as wrong, with an optional
/// reason that stays on this machine (GM-39.2, GM-39.10).
pub fn flag_guide(
    ctx: &PluginContext,
    organization: &str,
    task: TaskId,
    which: GuideWhich,
    reason: Option<&str>,
) -> Result<(), PluginError> {
    flags::flag(ctx, organization, task, which, reason)
}

/// Take a flag off a task's guide.
pub fn unflag_guide(
    ctx: &PluginContext,
    organization: &str,
    task: TaskId,
) -> Result<(), PluginError> {
    ctx.with_db(|conn| flags::unflag(conn, organization, task))
}

/// One found guide, by service and task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct GuidePick {
    pub organization: String,
    /// The tab's id: a built-in task's, or `own-<n>` (GM-36.4).
    pub task: String,
}

fn keys(picks: &[GuidePick]) -> Vec<(String, String)> {
    picks
        .iter()
        .map(|p| (p.organization.clone(), p.task.clone()))
        .collect()
}

/// Mark found guides checked today (GM-38.2, GM-40.3).
pub fn mark_checked(ctx: &PluginContext, picks: &[GuidePick]) -> Result<GuidesView, PluginError> {
    let today = today(ctx);
    ctx.with_tx(|conn| found::mark_checked(conn, &keys(picks), &today))?;
    guides(ctx)
}

/// Discard found guides, and only them (GM-38.12, GM-40.3). Their services
/// are back in Find new (GM-40.7).
pub fn discard(ctx: &PluginContext, picks: &[GuidePick]) -> Result<GuidesView, PluginError> {
    let flagged = flags::flags(ctx)?;
    ctx.with_tx(|conn| {
        for (organization, task) in keys(picks) {
            let Some(task) = TaskId::parse(&task) else {
                continue;
            };
            let key = (organization, task);
            if flagged
                .get(&key)
                .is_some_and(|f| f.which == GuideWhich::Found)
            {
                flags::unflag(conn, &key.0, key.1)?;
            }
        }
        found::discard(conn, &keys(picks))
    })?;
    guides(ctx)
}

/// A run the app's exit cut short is marked stopped, and keeps what it
/// found (GM-37.12). The shell calls this when no Guides job is running.
pub fn stop_cut_run(ctx: &PluginContext) -> Result<(), PluginError> {
    ctx.with_db(store::stop_cut_runs)
}

/// Stop the run: start nothing more, and let what started finish (GM-37).
pub fn stop(ctx: &PluginContext) -> Result<GuidesView, PluginError> {
    if let Some(run) = ctx.with_db(|conn| store::run(conn, None))? {
        ctx.with_db(|conn| store::ask_stop(conn, run.id))?;
    }
    guides(ctx)
}

/// Save an edited found guide as the user's own: its sources stay as the first
/// version's, and the found copy goes, so the edits are never sent (GM-38.2).
pub fn save_found_as_own(
    ctx: &PluginContext,
    organization: &str,
    task: &str,
    guide: crate::services::guide::OwnGuide,
) -> Result<GuidesView, PluginError> {
    crate::services::guide::save_guide(ctx, organization, task, guide)?;
    ctx.with_db(|conn| found::discard(conn, &[(organization.to_owned(), task.to_owned())]))?;
    guides(ctx)
}

/// The user saw how the run ended and went back to the list (ERR-069).
pub fn mark_run_seen(ctx: &PluginContext, run: i64) -> Result<GuidesView, PluginError> {
    ctx.with_db(|conn| store::mark_seen(conn, run))?;
    guides(ctx)
}

/// Whether a run is going, so Fetch is not offered twice (GM-37.13).
pub fn running(ctx: &PluginContext) -> Result<bool, PluginError> {
    Ok(ctx
        .with_db(|conn| store::run(conn, None))?
        .is_some_and(|run| run.state == RunState::Running))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spend_rounds_up_to_a_cent() {
        assert_eq!(cents(0), 0);
        assert_eq!(cents(1), 1);
        assert_eq!(cents(45_724), 5);
    }

    #[test]
    fn a_run_state_reads_as_the_tab_names_it() {
        assert_eq!(
            serde_json::to_string(&ServiceState::LeftOut).unwrap(),
            "\"left-out\""
        );
        assert_eq!(
            serde_json::to_string(&RunState::AtCap).unwrap(),
            "\"at-cap\""
        );
    }
}
