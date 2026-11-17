//! Finish: watch for missed services, the final backup, and retiring Gmail
//! (GM-21, GM-22, GM-23).

use crate::commands::blocking;
use std::path::Path;
use tauri::AppHandle;

use freeorbit_core::Core;
use freeorbit_uplink::{BackupState, Finish, RetireChoice, WATCH_FILE_KEY};

use super::{jobs, CommandError, UPLINK};

fn finish_view(core: &Core) -> Result<Finish, CommandError> {
    let ctx = core.context(UPLINK)?;
    Ok(freeorbit_uplink::finish_view(&ctx, &jobs(core)?)?)
}

/// The Finish part page (GM-21, GM-22, GM-23).
#[tauri::command]
#[specta::specta]
pub async fn uplink_finish(app: AppHandle) -> Result<Finish, CommandError> {
    blocking(app, finish_view).await
}

/// Check the new mailbox now (GM-21).
#[tauri::command]
#[specta::specta]
pub async fn uplink_watch_check(app: AppHandle) -> Result<Finish, CommandError> {
    blocking(app, move |core| {
        core.apply(UPLINK, &freeorbit_uplink::watch_check_steps(&jobs(core)?))?;
        finish_view(core)
    })
    .await
}

/// Read a newer Takeout for new senders only. The Prepare archive and the
/// move stay as they are (GM-21).
#[tauri::command]
#[specta::specta]
pub async fn uplink_watch_takeout(app: AppHandle, path: String) -> Result<Finish, CommandError> {
    blocking(app, move |core| {
        core.note_file(UPLINK, WATCH_FILE_KEY, Path::new(&path))?;
        core.apply(UPLINK, &freeorbit_uplink::watch_takeout_steps())?;
        finish_view(core)
    })
    .await
}

/// Add a proposed service to Accounts, or dismiss it (GM-21).
#[tauri::command]
#[specta::specta]
pub async fn uplink_watch_decide(
    app: AppHandle,
    organization: String,
    accept: bool,
) -> Result<Finish, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        freeorbit_uplink::watch_decide(&ctx, &organization, accept)?;
        finish_view(core)
    })
    .await
}

/// Stop or start watching. Waiting senders stay (GM-21).
#[tauri::command]
#[specta::specta]
pub async fn uplink_watch_stop(app: AppHandle, stopped: bool) -> Result<Finish, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        let steps = freeorbit_uplink::watch_set_stopped(&ctx, stopped, &jobs(core)?)?;
        core.apply(UPLINK, &steps)?;
        finish_view(core)
    })
    .await
}

/// Mark the final backup done, skip it, or undo either (GM-22).
#[tauri::command]
#[specta::specta]
pub async fn uplink_finish_backup(
    app: AppHandle,
    state: BackupState,
) -> Result<Finish, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        freeorbit_uplink::set_backup(&ctx, state)?;
        finish_view(core)
    })
    .await
}

/// Keep Gmail dormant, or record that deletion was started on Google's page.
/// Either finishes the journey (GM-23).
#[tauri::command]
#[specta::specta]
pub async fn uplink_retire(app: AppHandle, choice: RetireChoice) -> Result<Finish, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        freeorbit_uplink::retire(&ctx, choice)?;
        finish_view(core)
    })
    .await
}
