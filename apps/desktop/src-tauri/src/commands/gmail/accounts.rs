//! Accounts: the services the scan found, their order and status, the
//! export, and the guides (GM-13 to GM-17, GM-27, GM-31, GM-32).

use std::path::Path;

use dealphabet_core::Core;
use dealphabet_degoogle_gmail::{
    OwnGuide, ScanStatus, ServiceGuide, EXPORT_TARGET, SCAN_JOB_KIND, SCAN_JOB_PART, SCAN_JOB_TITLE,
};
use serde::Serialize;
use specta::Type;
use tauri::State;

use super::{job, CommandError, GMAIL};

fn gmail_scan(core: &Core) -> Result<ScanStatus, CommandError> {
    let ctx = core.context(GMAIL)?;
    let job = job(core, SCAN_JOB_KIND)?;
    Ok(dealphabet_degoogle_gmail::scan_status(&ctx, job.as_ref())?)
}

/// Organizations found so far, and whether the scan is running (GM-13).
#[tauri::command]
#[specta::specta]
pub fn gmail_scan_status(core: State<'_, Core>) -> Result<ScanStatus, CommandError> {
    gmail_scan(&core)
}

/// Scan the Takeout mailbox that was already read. Headers only (GM-13).
#[tauri::command]
#[specta::specta]
pub fn gmail_start_scan(core: State<'_, Core>) -> Result<ScanStatus, CommandError> {
    core.delete_job(GMAIL, SCAN_JOB_KIND)?;
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::clear_scan(&ctx)?;
    core.start_job(GMAIL, SCAN_JOB_KIND, SCAN_JOB_TITLE, SCAN_JOB_PART)?;
    gmail_scan(&core)
}

/// Move a service into a category. The move sticks across a plugin update (GM-14).
#[tauri::command]
#[specta::specta]
pub fn gmail_set_service_category(
    core: State<'_, Core>,
    organization: String,
    category_id: String,
) -> Result<ScanStatus, CommandError> {
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::set_category(&ctx, &organization, &category_id)?;
    gmail_scan(&core)
}

/// Move a service earlier or later inside its category (GM-15).
#[tauri::command]
#[specta::specta]
pub fn gmail_move_service(
    core: State<'_, Core>,
    organization: String,
    direction: String,
) -> Result<ScanStatus, CommandError> {
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::move_service(&ctx, &organization, &direction)?;
    gmail_scan(&core)
}

/// Move a category earlier or later. This leaves the suggestion (GM-15).
#[tauri::command]
#[specta::specta]
pub fn gmail_move_category(
    core: State<'_, Core>,
    category_id: String,
    direction: String,
) -> Result<ScanStatus, CommandError> {
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::move_category(&ctx, &category_id, &direction)?;
    gmail_scan(&core)
}

/// Put the groups and the rows back on the suggested order (GM-15).
#[tauri::command]
#[specta::specta]
pub fn gmail_reset_service_order(core: State<'_, Core>) -> Result<ScanStatus, CommandError> {
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::reset_order(&ctx)?;
    gmail_scan(&core)
}

/// Record what the user did with one service. This does not log in or send mail (GM-17).
#[tauri::command]
#[specta::specta]
pub fn gmail_set_service_status(
    core: State<'_, Core>,
    organization: String,
    status: String,
) -> Result<ScanStatus, CommandError> {
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::set_status(&ctx, &organization, &status)?;
    gmail_scan(&core)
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
pub fn gmail_add_service(
    core: State<'_, Core>,
    name: String,
) -> Result<GmailServiceAdded, CommandError> {
    let ctx = core.context(GMAIL)?;
    let added = dealphabet_degoogle_gmail::add_service(&ctx, &name)?;
    Ok(GmailServiceAdded {
        organization: added.organization,
        already_listed: added.already_listed,
        scan: gmail_scan(&core)?,
    })
}

/// Remove a service the user added, with its status (GM-32).
#[tauri::command]
#[specta::specta]
pub fn gmail_remove_service(
    core: State<'_, Core>,
    organization: String,
) -> Result<ScanStatus, CommandError> {
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::remove_service(&ctx, &organization)?;
    gmail_scan(&core)
}

/// Write the whole checklist to a file the user chose (GM-27), through a save
/// target like the move's files. `format` is `markdown` or `csv`.
#[tauri::command]
#[specta::specta]
pub fn gmail_export_checklist(
    core: State<'_, Core>,
    format: String,
    path: String,
) -> Result<(), CommandError> {
    core.note_save_target(GMAIL, EXPORT_TARGET, Path::new(&path), false)?;
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::write_checklist(&ctx, &format)?;
    Ok(())
}

/// The guide on an open service: ours, the user's, and whether ours was
/// updated since they saved theirs (GM-16, GM-31).
#[tauri::command]
#[specta::specta]
pub fn gmail_service_guide(
    core: State<'_, Core>,
    organization: String,
) -> Result<ServiceGuide, CommandError> {
    let ctx = core.context(GMAIL)?;
    Ok(dealphabet_degoogle_gmail::service_guide(
        &ctx,
        &organization,
    )?)
}

/// Save the user's own guide. With nothing in it, it works like Clear (GM-31).
#[tauri::command]
#[specta::specta]
pub fn gmail_save_guide(
    core: State<'_, Core>,
    organization: String,
    guide: OwnGuide,
) -> Result<ServiceGuide, CommandError> {
    let ctx = core.context(GMAIL)?;
    Ok(dealphabet_degoogle_gmail::save_guide(
        &ctx,
        &organization,
        guide,
    )?)
}

/// Clear, or "Use our guide": remove the user's own guide (GM-31).
#[tauri::command]
#[specta::specta]
pub fn gmail_clear_guide(
    core: State<'_, Core>,
    organization: String,
) -> Result<ServiceGuide, CommandError> {
    let ctx = core.context(GMAIL)?;
    Ok(dealphabet_degoogle_gmail::clear_guide(&ctx, &organization)?)
}
