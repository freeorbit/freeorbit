//! Add to shipped catalog (GM-41), in a developer build only: the
//! `dev-catalog` feature that `pnpm dev` turns on (D-GM-074, D-GM-136). These
//! commands are in `dev-bindings.ts`, never in `bindings.ts`.
//!
//! The app reads the repository copy's service files and hands them to the
//! plugin, which never sees the path (D-GM-135).

use crate::commands::blocking;
use std::path::{Path, PathBuf};
use tauri::AppHandle;

use freeorbit_core::Core;
use freeorbit_uplink::{ShipPreview, SERVICES_FOLDER, SHIP_TARGET};
use serde::Serialize;
use specta::Type;

use super::{CommandError, UPLINK};

/// The dialog: the repository copy picked, if any, and the file it would write.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShipDialog {
    /// The repository copy, such as `~/src/freeorbit`. None until one is picked.
    pub repo: Option<String>,
    pub preview: Option<ShipPreview>,
}

/// The services folder picked under the repository copy, if any.
fn services_folder(core: &Core) -> Result<Option<PathBuf>, CommandError> {
    Ok(core.save_target(UPLINK, SHIP_TARGET)?)
}

/// The repository copy's service files, by file name.
fn service_files(folder: &Path) -> Result<Vec<(String, String)>, CommandError> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if name.ends_with(".toml") && path.is_file() {
            files.push((name.to_owned(), std::fs::read_to_string(&path)?));
        }
    }
    files.sort();
    Ok(files)
}

/// The repository copy a services folder sits in, as the dialog names it.
fn repo_of(folder: &Path) -> String {
    let mut repo = folder.to_path_buf();
    for _ in Path::new(SERVICES_FOLDER).components() {
        repo.pop();
    }
    repo.display().to_string()
}

fn dialog(core: &Core, organization: &str) -> Result<ShipDialog, CommandError> {
    let Some(folder) = services_folder(core)? else {
        return Ok(ShipDialog {
            repo: None,
            preview: None,
        });
    };
    let ctx = core.context(UPLINK)?;
    let files = service_files(&folder)?;
    Ok(ShipDialog {
        repo: Some(repo_of(&folder)),
        preview: Some(freeorbit_uplink::ship_preview(&ctx, organization, &files)?),
    })
}

/// What Add to shipped catalog would write for a service (gm-guides-ship).
#[tauri::command]
#[specta::specta]
pub async fn uplink_ship_preview(
    app: AppHandle,
    organization: String,
) -> Result<ShipDialog, CommandError> {
    blocking(app, move |core| dialog(core, &organization)).await
}

/// Remember the repository copy the user picked. It must hold the plugin's
/// services folder (D-GM-135).
#[tauri::command]
#[specta::specta]
pub async fn uplink_ship_choose_repo(
    app: AppHandle,
    organization: String,
    path: String,
) -> Result<ShipDialog, CommandError> {
    blocking(app, move |core| {
        let folder = Path::new(&path).join(SERVICES_FOLDER);
        if !folder.is_dir() {
            return Err(CommandError::from(format!(
                "{path} has no {SERVICES_FOLDER} folder. Choose your copy of the Freeorbit repository."
            )));
        }
        core.note_save_target(UPLINK, SHIP_TARGET, &folder, true)?;
        dialog(core, &organization)
    })
    .await
}

/// Write the file the dialog showed. Nothing is committed (GM-41.5).
#[tauri::command]
#[specta::specta]
pub async fn uplink_ship_write(
    app: AppHandle,
    organization: String,
) -> Result<ShipPreview, CommandError> {
    blocking(app, move |core| {
        let folder = services_folder(core)?
            .ok_or_else(|| CommandError::from("Choose your repository copy first."))?;
        let ctx = core.context(UPLINK)?;
        let files = service_files(&folder)?;
        Ok(freeorbit_uplink::ship_write(&ctx, &organization, &files)?)
    })
    .await
}
