//! Backup, restore, and the data folder (APP-18, APP-21). A restore and a move
//! finish on the next launch, so both restart the app.

use crate::commands::{blocking, blocking_app};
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
/// Reads memory only, so it stays a plain command (PERF-001).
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
pub async fn choose_data_folder(app: AppHandle, path: String) -> Result<(), CommandError> {
    blocking_app(app, move |app| {
        let startup = app.state::<Startup>();
        location::use_folder(&startup.default_dir, Path::new(&path))?;
        restart(&app);
    })
    .await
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
    blocking(app, move |core| {
        Ok(core.back_up(&passphrase, Path::new(&path))?)
    })
    .await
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
    blocking(app.clone(), move |core| {
        Ok(core.stage_restore(Path::new(&path), &passphrase)?)
    })
    .await?;
    restart(&app);
}

/// The restore that just finished, once, for the dialog after the restart.
#[tauri::command]
#[specta::specta]
pub async fn take_restored(
    app: AppHandle,
) -> Result<Option<freeorbit_core::data_folder::backup::Restored>, CommandError> {
    blocking(app, move |core| Ok(core.take_restored()?)).await
}

/// Whether the data can move to the folder the user picked, before anything
/// is copied: refused with why, ready, or a Freeorbit folder to use (APP-18.7).
#[tauri::command]
#[specta::specta]
pub async fn check_move_target(
    app: AppHandle,
    path: String,
) -> Result<location::MoveTarget, CommandError> {
    blocking_app(app, move |app| {
        let core = app.state::<Core>();
        let startup = app.state::<Startup>();
        Ok(core.move_target(&startup.default_dir, Path::new(&path))?)
    })
    .await
}

/// Move the data to the folder the user picked, then restart (APP-18).
#[tauri::command]
#[specta::specta]
pub async fn move_data_folder(app: AppHandle, path: String) -> Result<(), CommandError> {
    blocking_app(app.clone(), move |handle| {
        let default_dir = handle.state::<Startup>().default_dir.clone();
        Ok(handle
            .state::<Core>()
            .move_folder(&default_dir, Path::new(&path))?)
    })
    .await?;
    restart(&app);
}

/// Every sign-in the app saved in the keychain, named (APP-49).
#[tauri::command]
#[specta::specta]
pub async fn sign_ins(app: AppHandle) -> Result<freeorbit_core::SignIns, CommandError> {
    blocking(app, move |core| Ok(core.sign_ins()?)).await
}

/// Remove every sign-in the app saved; one the keychain keeps is named (APP-49).
#[tauri::command]
#[specta::specta]
pub async fn remove_sign_ins(
    app: AppHandle,
) -> Result<freeorbit_core::SignInsRemoved, CommandError> {
    blocking(app, move |core| Ok(core.remove_sign_ins()?)).await
}
