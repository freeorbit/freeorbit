//! Backup, restore, and the data folder (APP-18, APP-21). A restore and a move
//! finish on the next launch, so both restart the app.

use std::path::{Path, PathBuf};

use freeorbit_core::data_folder::location;
use freeorbit_core::Core;
use tauri::{AppHandle, Manager, State};

use super::{restart, CommandError};

/// What launch found. With a missing folder, no `Core` is managed, and the UI
/// calls nothing but the commands in this file that take `Startup` alone.
pub struct Startup {
    pub default_dir: PathBuf,
    pub missing: Option<String>,
}

/// The data folder the app expected and could not find, if any (APP-18).
#[tauri::command]
#[specta::specta]
pub fn missing_data_folder(startup: State<'_, Startup>) -> Option<String> {
    startup.missing.clone()
}

/// Look for the missing folder again.
#[tauri::command]
#[specta::specta]
pub fn retry_data_folder(app: AppHandle) {
    restart(&app);
}

/// Use a folder the user found, if it holds Freeorbit data (APP-18).
#[tauri::command]
#[specta::specta]
pub fn choose_data_folder(
    app: AppHandle,
    startup: State<'_, Startup>,
    path: String,
) -> Result<(), CommandError> {
    location::use_folder(&startup.default_dir, Path::new(&path))?;
    restart(&app);
}

/// Whether a passphrase can lock a backup, before the user picks where to save
/// it. The core owns the rule (APP-21.5, D-APP-064).
#[tauri::command]
#[specta::specta]
pub fn check_passphrase(passphrase: String) -> Result<(), CommandError> {
    freeorbit_core::data_folder::backup::backup_passphrase(&passphrase)?;
    Ok(())
}

/// Write an encrypted backup to the file the user picked (APP-21).
#[tauri::command]
#[specta::specta]
pub async fn back_up(app: AppHandle, path: String, passphrase: String) -> Result<(), CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<Core>()
            .back_up(&passphrase, Path::new(&path))
            .map_err(CommandError::from)
    })
    .await?
}

/// Check a backup and restart, and the next launch swaps it in (APP-21). A
/// wrong passphrase or a bad file comes back here with nothing changed.
#[tauri::command]
#[specta::specta]
pub async fn restore_backup(
    app: AppHandle,
    path: String,
    passphrase: String,
) -> Result<(), CommandError> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        handle
            .state::<Core>()
            .stage_restore(Path::new(&path), &passphrase)
            .map_err(CommandError::from)
    })
    .await??;
    restart(&app);
}

/// The restore that just finished, once, for the dialog after the restart.
#[tauri::command]
#[specta::specta]
pub fn take_restored(
    core: State<'_, Core>,
) -> Result<Option<freeorbit_core::data_folder::backup::Restored>, CommandError> {
    Ok(core.take_restored()?)
}

/// Whether the data can move to the folder the user picked, before anything
/// is copied: refused with why, ready, or a Freeorbit folder to use (APP-18.7).
#[tauri::command]
#[specta::specta]
pub fn check_move_target(
    core: State<'_, Core>,
    startup: State<'_, Startup>,
    path: String,
) -> Result<location::MoveTarget, CommandError> {
    Ok(core.move_target(&startup.default_dir, Path::new(&path))?)
}

/// Move the data to the folder the user picked, then restart (APP-18).
#[tauri::command]
#[specta::specta]
pub async fn move_data_folder(app: AppHandle, path: String) -> Result<(), CommandError> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let default_dir = handle.state::<Startup>().default_dir.clone();
        handle
            .state::<Core>()
            .move_folder(&default_dir, Path::new(&path))
            .map_err(CommandError::from)
    })
    .await??;
    restart(&app);
}
