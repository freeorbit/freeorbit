//! The Guides tab (GM-35 to GM-38, GM-40): its lists, ticks, a run through
//! core's Claude web task, and the found guides it keeps.

use std::collections::BTreeMap;
use std::sync::Mutex;

use freeorbit_core::Core;
use freeorbit_uplink::{
    GuidePick, GuidesView, OwnGuide, TaskId, GUIDES_JOB_KIND, GUIDES_TOOL_LINE,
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
    let _starting = STARTING
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let ctx = core.context(UPLINK)?;
    if job(core, GUIDES_JOB_KIND)?.is_none() {
        freeorbit_uplink::stop_cut_guides_run(&ctx)?;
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

/// Fetch, after the confirmation: the user's one yes covers this run's
/// services (D-GM-119), and the run is a plugin job (GM-37).
#[tauri::command]
#[specta::specta]
pub fn uplink_fetch_guides(
    core: State<'_, Core>,
    cap_cents: u32,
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
        let started = freeorbit_uplink::start_guides_run(&ctx, cap_cents)?;
        core.allow_claude_tasks(UPLINK, GUIDES_TOOL_LINE, started.tasks)?;
        core.start_job(UPLINK, GUIDES_JOB_KIND, "Fetching guides", "accounts")?;
    }
    view(&core)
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
    task: TaskId,
    guide: OwnGuide,
) -> Result<GuidesView, CommandError> {
    let ctx = core.context(UPLINK)?;
    Ok(freeorbit_uplink::save_found_as_own(
        &ctx,
        &organization,
        task,
        guide,
    )?)
}
