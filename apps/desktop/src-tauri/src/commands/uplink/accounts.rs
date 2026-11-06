//! Accounts: the services the scan found, their order and status, the
//! export, and the guides (GM-13 to GM-17, GM-27, GM-31, GM-32).

use std::path::Path;

use freeorbit_core::Core;
use freeorbit_uplink::{OwnGuide, ScanStatus, ServiceGuide, EXPORT_TARGET, SCAN_JOB_KIND};
use serde::Serialize;
use specta::Type;
use tauri::State;

use super::{job, CommandError, UPLINK};

fn scan_view(core: &Core) -> Result<ScanStatus, CommandError> {
    let ctx = core.context(UPLINK)?;
    let job = job(core, SCAN_JOB_KIND)?;
    Ok(freeorbit_uplink::scan_status(&ctx, job.as_ref())?)
}

/// Organizations found so far, and whether the scan is running (GM-13).
#[tauri::command]
#[specta::specta]
pub fn uplink_scan_status(core: State<'_, Core>) -> Result<ScanStatus, CommandError> {
    scan_view(&core)
}

/// Scan the Takeout mailbox that was already read. Headers only (GM-13).
#[tauri::command]
#[specta::specta]
pub fn uplink_start_scan(core: State<'_, Core>) -> Result<ScanStatus, CommandError> {
    core.apply(UPLINK, &freeorbit_uplink::start_scan_steps())?;
    scan_view(&core)
}

/// Move a service into a category. The move sticks across a plugin update (GM-14).
#[tauri::command]
#[specta::specta]
pub fn uplink_set_service_category(
    core: State<'_, Core>,
    organization: String,
    category_id: String,
) -> Result<ScanStatus, CommandError> {
    let ctx = core.context(UPLINK)?;
    freeorbit_uplink::set_category(&ctx, &organization, &category_id)?;
    scan_view(&core)
}

/// Move a service earlier or later inside its category (GM-15).
#[tauri::command]
#[specta::specta]
pub fn uplink_move_service(
    core: State<'_, Core>,
    organization: String,
    direction: String,
) -> Result<ScanStatus, CommandError> {
    let ctx = core.context(UPLINK)?;
    freeorbit_uplink::move_service(&ctx, &organization, &direction)?;
    scan_view(&core)
}

/// Move a category earlier or later. This leaves the suggestion (GM-15).
#[tauri::command]
#[specta::specta]
pub fn uplink_move_category(
    core: State<'_, Core>,
    category_id: String,
    direction: String,
) -> Result<ScanStatus, CommandError> {
    let ctx = core.context(UPLINK)?;
    freeorbit_uplink::move_category(&ctx, &category_id, &direction)?;
    scan_view(&core)
}

/// Put the groups and the rows back on the suggested order (GM-15).
#[tauri::command]
#[specta::specta]
pub fn uplink_reset_service_order(core: State<'_, Core>) -> Result<ScanStatus, CommandError> {
    let ctx = core.context(UPLINK)?;
    freeorbit_uplink::reset_order(&ctx)?;
    scan_view(&core)
}

/// Record what the user did with one service. This does not log in or send mail (GM-17).
#[tauri::command]
#[specta::specta]
pub fn uplink_set_service_status(
    core: State<'_, Core>,
    organization: String,
    status: String,
) -> Result<ScanStatus, CommandError> {
    let ctx = core.context(UPLINK)?;
    freeorbit_uplink::set_status(&ctx, &organization, &status)?;
    scan_view(&core)
}

#[derive(Debug, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct GmailServiceAdded {
    /// The row to open: the new one, or the one already on the list.
    pub organization: String,
    pub already_listed: bool,
    pub scan: ScanStatus,
}

/// Add a service the scan missed, by name (GM-32).
#[tauri::command]
#[specta::specta]
pub fn uplink_add_service(
    core: State<'_, Core>,
    name: String,
) -> Result<GmailServiceAdded, CommandError> {
    let ctx = core.context(UPLINK)?;
    let added = freeorbit_uplink::add_service(&ctx, &name)?;
    Ok(GmailServiceAdded {
        organization: added.organization,
        already_listed: added.already_listed,
        scan: scan_view(&core)?,
    })
}

/// Remove a service the user added, with its status (GM-32).
#[tauri::command]
#[specta::specta]
pub fn uplink_remove_service(
    core: State<'_, Core>,
    organization: String,
) -> Result<ScanStatus, CommandError> {
    let ctx = core.context(UPLINK)?;
    freeorbit_uplink::remove_service(&ctx, &organization)?;
    scan_view(&core)
}

/// Write the whole checklist to a file the user chose (GM-27), through a save
/// target like the move's files. `format` is `markdown` or `csv`.
#[tauri::command]
#[specta::specta]
pub fn uplink_export_checklist(
    core: State<'_, Core>,
    format: String,
    path: String,
) -> Result<(), CommandError> {
    core.note_save_target(UPLINK, EXPORT_TARGET, Path::new(&path), false)?;
    let ctx = core.context(UPLINK)?;
    freeorbit_uplink::write_checklist(&ctx, &format)?;
    Ok(())
}

/// The guide on an open service: ours, the user's, and whether ours was
/// updated since they saved theirs (GM-16, GM-31).
#[tauri::command]
#[specta::specta]
pub fn uplink_service_guide(
    core: State<'_, Core>,
    organization: String,
) -> Result<ServiceGuide, CommandError> {
    let ctx = core.context(UPLINK)?;
    Ok(freeorbit_uplink::service_guide(&ctx, &organization)?)
}

/// Save the user's own guide on one tab. With nothing in it, it works like
/// Clear (GM-31).
#[tauri::command]
#[specta::specta]
pub fn uplink_save_guide(
    core: State<'_, Core>,
    organization: String,
    tab: String,
    guide: OwnGuide,
) -> Result<ServiceGuide, CommandError> {
    let ctx = core.context(UPLINK)?;
    Ok(freeorbit_uplink::save_guide(
        &ctx,
        &organization,
        &tab,
        guide,
    )?)
}

/// Clear, or "Use our guide": remove the user's own guide on one tab (GM-31).
#[tauri::command]
#[specta::specta]
pub fn uplink_clear_guide(
    core: State<'_, Core>,
    organization: String,
    tab: String,
) -> Result<ServiceGuide, CommandError> {
    let ctx = core.context(UPLINK)?;
    Ok(freeorbit_uplink::clear_guide(&ctx, &organization, &tab)?)
}

/// Add a task of the user's own to a service (GM-31).
#[tauri::command]
#[specta::specta]
pub fn uplink_add_task(
    core: State<'_, Core>,
    organization: String,
    name: String,
) -> Result<ServiceGuide, CommandError> {
    let ctx = core.context(UPLINK)?;
    Ok(freeorbit_uplink::add_task(&ctx, &organization, &name)?)
}

/// Rename a task the user added (GM-31).
#[tauri::command]
#[specta::specta]
pub fn uplink_rename_task(
    core: State<'_, Core>,
    organization: String,
    tab: String,
    name: String,
) -> Result<ServiceGuide, CommandError> {
    let ctx = core.context(UPLINK)?;
    Ok(freeorbit_uplink::rename_task(
        &ctx,
        &organization,
        &tab,
        &name,
    )?)
}

/// Remove a task the user added, and its guide (GM-31).
#[tauri::command]
#[specta::specta]
pub fn uplink_remove_task(
    core: State<'_, Core>,
    organization: String,
    tab: String,
) -> Result<ServiceGuide, CommandError> {
    let ctx = core.context(UPLINK)?;
    Ok(freeorbit_uplink::remove_task(&ctx, &organization, &tab)?)
}

/// The subject the assistant gets for a tab of a row (GM-29).
#[tauri::command]
#[specta::specta]
pub fn uplink_guide_subject(organization: String, tab: String) -> String {
    freeorbit_uplink::guide_subject(&organization, &tab)
}
