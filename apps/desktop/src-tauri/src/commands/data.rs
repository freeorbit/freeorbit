//! Backup, restore, and the data folder (APP-18, APP-21). A restore and a move
//! finish on the next launch, so both restart the app.

use std::path::{Path, PathBuf};

use dealphabet_core::data_folder::location;
use dealphabet_core::Core;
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

/// Use a folder the user found, if it holds Dealphabet data (APP-18).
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

/// When the backup just restored was made, once, for the dialog after the restart.
#[tauri::command]
#[specta::specta]
pub fn take_restored_from(core: State<'_, Core>) -> Result<Option<u32>, CommandError> {
    Ok(core.take_restored_from()?)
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
