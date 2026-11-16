//! The Guides tab (GM-35 to GM-38, GM-40): its lists, ticks, a run through
//! core's Claude web task, and the found guides it keeps.

use std::collections::BTreeMap;
use std::sync::Mutex;

use freeorbit_core::Core;
use freeorbit_uplink::{
    GuidePick, GuideWhich, GuidesView, OwnGuide, TaskId, GUIDES_JOB_KIND, GUIDES_TOOL_LINE,
};
use serde::Deserialize;
use specta::Type;
use tauri::State;

use super::{job, CommandError, UPLINK};

/// Held while a run starts, and while the view looks for a cut-off run, so a
/// refresh cannot stop a run whose job is about to start, and two Fetches
/// cannot both start one (ERR-066).
static STARTING: Mutex<()> = Mutex::new(());

/// The tab's view. A run whose job is gone, cut off by the app's exit, is
/// marked stopped first (GM-37.12).
fn view(core: &Core) -> Result<GuidesView, CommandError> {
    let ctx = core.context(UPLINK)?;
    {
        // Held only for the cut-off check, not while the view is built (ERR-068).
        let _starting = STARTING
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if job(core, GUIDES_JOB_KIND)?.is_none() {
            freeorbit_uplink::stop_cut_guides_run(&ctx)?;
        }
    }
    Ok(freeorbit_uplink::guides_view(&ctx)?)
}

/// Find new, Review, and the latest run (GM-35).
#[tauri::command]
#[specta::specta]
pub fn uplink_guides(core: State<'_, Core>) -> Result<GuidesView, CommandError> {
    view(&core)
}

/// One tick changed in Find new.
#[derive(Debug, Clone, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct GuideTick {
    pub organization: String,
    pub ticked: bool,
}

/// Tick or untick services in Find new; the user's ticks stay (GM-36.3).
#[tauri::command]
#[specta::specta]
pub fn uplink_set_guide_ticks(
    core: State<'_, Core>,
    ticks: Vec<GuideTick>,
) -> Result<GuidesView, CommandError> {
    let ctx = core.context(UPLINK)?;
    let changes: BTreeMap<String, bool> = ticks
        .into_iter()
        .map(|t| (t.organization, t.ticked))
        .collect();
    Ok(freeorbit_uplink::set_guide_ticks(&ctx, &changes)?)
}

/// Start a run of either kind after its confirmation: the user's one yes
/// covers its services (D-GM-119), and the run is a plugin job (GM-37).
fn start_run(
    core: &Core,
    start: fn(
        &freeorbit_plugin_api::PluginContext,
        u32,
    ) -> Result<freeorbit_uplink::GuidesStarted, freeorbit_plugin_api::PluginError>,
    cap_cents: u32,
    title: &str,
) -> Result<GuidesView, CommandError> {
    {
        let _starting = STARTING
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let ctx = core.context(UPLINK)?;
        if freeorbit_uplink::guides_running(&ctx)? {
            return Err(CommandError {
                message: "A Guides run is already going.".into(),
            });
        }
        let started = start(&ctx, cap_cents)?;
        core.allow_claude_tasks(UPLINK, GUIDES_TOOL_LINE, started.tasks)?;
        core.start_job(UPLINK, GUIDES_JOB_KIND, title, "accounts")?;
    }
    view(core)
}

/// Fetch, after the confirmation: the user's one yes covers this run's
/// services (D-GM-119), and the run is a plugin job (GM-37).
#[tauri::command]
#[specta::specta]
pub fn uplink_fetch_guides(
    core: State<'_, Core>,
    cap_cents: u32,
) -> Result<GuidesView, CommandError> {
    start_run(
        &core,
        freeorbit_uplink::start_guides_run,
        cap_cents,
        "Fetching guides",
    )
}

/// Tick or untick services in Check existing (GM-39.3).
#[tauri::command]
#[specta::specta]
pub fn uplink_set_guide_check_ticks(
    core: State<'_, Core>,
    ticks: Vec<GuideTick>,
) -> Result<GuidesView, CommandError> {
    let ctx = core.context(UPLINK)?;
    let changes: BTreeMap<String, bool> = ticks
        .into_iter()
        .map(|t| (t.organization, t.ticked))
        .collect();
    Ok(freeorbit_uplink::set_guide_check_ticks(&ctx, &changes)?)
}

/// Check, after the confirmation: as Fetch, for Check existing's ticked
/// guides (GM-39.3, D-GM-119).
#[tauri::command]
#[specta::specta]
pub fn uplink_check_guides(
    core: State<'_, Core>,
    cap_cents: u32,
) -> Result<GuidesView, CommandError> {
    start_run(
        &core,
        freeorbit_uplink::start_guide_check,
        cap_cents,
        "Checking guides",
    )
}

/// Flag our guide or a found guide on a task as wrong; the reason stays on
/// this machine (GM-39.2).
#[tauri::command]
#[specta::specta]
pub fn uplink_flag_guide(
    core: State<'_, Core>,
    organization: String,
    task: TaskId,
    which: GuideWhich,
    reason: Option<String>,
) -> Result<(), CommandError> {
    let ctx = core.context(UPLINK)?;
    Ok(freeorbit_uplink::flag_guide(
        &ctx,
        &organization,
        task,
        which,
        reason.as_deref(),
    )?)
}

/// Take a flag off a task's guide.
#[tauri::command]
#[specta::specta]
pub fn uplink_unflag_guide(
    core: State<'_, Core>,
    organization: String,
    task: TaskId,
) -> Result<(), CommandError> {
    let ctx = core.context(UPLINK)?;
    Ok(freeorbit_uplink::unflag_guide(&ctx, &organization, task)?)
}

/// Stop the run: start nothing more, and let what started finish.
#[tauri::command]
#[specta::specta]
pub fn uplink_stop_guides(core: State<'_, Core>) -> Result<GuidesView, CommandError> {
    let ctx = core.context(UPLINK)?;
    Ok(freeorbit_uplink::stop_guides_run(&ctx)?)
}

/// Mark found guides checked (GM-38.2, GM-40.3).
#[tauri::command]
#[specta::specta]
pub fn uplink_mark_guides_checked(
    core: State<'_, Core>,
    picks: Vec<GuidePick>,
) -> Result<GuidesView, CommandError> {
    let ctx = core.context(UPLINK)?;
    Ok(freeorbit_uplink::mark_guides_checked(&ctx, &picks)?)
}

/// Discard found guides, after the confirmation; ours and the user's own stay
/// (GM-38.12, GM-40.3).
#[tauri::command]
#[specta::specta]
pub fn uplink_discard_found_guides(
    core: State<'_, Core>,
    picks: Vec<GuidePick>,
) -> Result<GuidesView, CommandError> {
    let ctx = core.context(UPLINK)?;
    Ok(freeorbit_uplink::discard_found_guides(&ctx, &picks)?)
}

/// Save an edited found guide as the user's own; the found copy goes (GM-38.2).
#[tauri::command]
#[specta::specta]
pub fn uplink_save_found_guide(
    core: State<'_, Core>,
    organization: String,
    task: String,
    guide: OwnGuide,
) -> Result<GuidesView, CommandError> {
    let ctx = core.context(UPLINK)?;
    Ok(freeorbit_uplink::save_found_as_own(
        &ctx,
        &organization,
        &task,
        guide,
    )?)
}

/// The user saw how the run ended and went back to the list (ERR-069).
#[tauri::command]
#[specta::specta]
pub fn uplink_guides_run_seen(core: State<'_, Core>, run: u32) -> Result<GuidesView, CommandError> {
    let ctx = core.context(UPLINK)?;
    Ok(freeorbit_uplink::mark_guides_run_seen(
        &ctx,
        i64::from(run),
    )?)
}

/// Ask Delete account for one service from its Find new row (GM-36.4).
#[tauri::command]
#[specta::specta]
pub fn uplink_ask_guide_delete_account(
    core: State<'_, Core>,
    organization: String,
    on: bool,
) -> Result<GuidesView, CommandError> {
    let ctx = core.context(UPLINK)?;
    Ok(freeorbit_uplink::ask_guide_delete_account(
        &ctx,
        &organization,
        on,
    )?)
}
