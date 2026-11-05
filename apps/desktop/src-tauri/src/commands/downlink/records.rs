//! Records: the export, and removing a request or a company (DR-16, DR-17).

use std::path::Path;

use freeorbit_core::Core;
use freeorbit_downlink::{Date, Removal, Target, EXPORT_FILE};
use tauri::State;

use super::{CommandError, DOWNLINK};

/// Write the requests as CSV to a file the user picked (DR-16). No target is every request.
#[tauri::command]
#[specta::specta]
pub fn downlink_export(
    core: State<'_, Core>,
    target: Option<Target>,
    path: String,
    today: Date,
) -> Result<(), CommandError> {
    core.note_save_target(DOWNLINK, EXPORT_FILE, Path::new(&path), false)?;
    let ctx = core.context(DOWNLINK)?;
    Ok(freeorbit_downlink::write_export(&ctx, target, today)?)
}

/// What removing a request or a company takes, for the dialog (DR-04, DR-17).
#[tauri::command]
#[specta::specta]
pub fn downlink_removal(core: State<'_, Core>, target: Target) -> Result<Removal, CommandError> {
    let ctx = core.context(DOWNLINK)?;
    Ok(freeorbit_downlink::removal(&ctx, target)?)
}

/// Remove a request, or a company with all its requests, from this computer (DR-04, DR-17).
#[tauri::command]
#[specta::specta]
pub fn downlink_remove(core: State<'_, Core>, target: Target) -> Result<(), CommandError> {
    let ctx = core.context(DOWNLINK)?;
    Ok(freeorbit_downlink::remove(&ctx, target)?)
}
