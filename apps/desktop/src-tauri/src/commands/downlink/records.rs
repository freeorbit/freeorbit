//! Records: the export, and removing a request or a company (DR-16, DR-17).

use crate::commands::blocking;
use std::path::Path;
use tauri::AppHandle;

use freeorbit_downlink::{Date, Removal, Target, EXPORT_FILE};

use super::{CommandError, DOWNLINK};

/// Write the requests as CSV to a file the user picked (DR-16). No target is every request.
#[tauri::command]
#[specta::specta]
pub async fn downlink_export(
    app: AppHandle,
    target: Option<Target>,
    path: String,
    today: Date,
) -> Result<(), CommandError> {
    blocking(app, move |core| {
        core.note_save_target(DOWNLINK, EXPORT_FILE, Path::new(&path), false)?;
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::write_export(&ctx, target, today)?)
    })
    .await
}

/// What removing a request or a company takes, for the dialog (DR-04, DR-17).
#[tauri::command]
#[specta::specta]
pub async fn downlink_removal(app: AppHandle, target: Target) -> Result<Removal, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::removal(&ctx, target)?)
    })
    .await
}

/// Remove a request, or a company with all its requests, from this computer (DR-04, DR-17).
#[tauri::command]
#[specta::specta]
pub async fn downlink_remove(app: AppHandle, target: Target) -> Result<(), CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::remove(&ctx, target)?)
    })
    .await
}
