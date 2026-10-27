//! Commands the UI calls. Each one that touches a plugin goes through
//! `Core::context` or `Core::check`, so the permission check cannot be skipped.

use dealphabet_core::{AppState, Core, PluginSummary};
use dealphabet_degoogle_gmail::JourneyStatus;
use serde::Serialize;
use specta::Type;
use tauri::State;

#[derive(Debug, Serialize, Type)]
pub struct CommandError {
    pub message: String,
}

impl<E: std::fmt::Display> From<E> for CommandError {
    fn from(err: E) -> Self {
        Self {
            message: err.to_string(),
        }
    }
}

#[derive(Debug, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    pub data_dir: String,
}

#[tauri::command]
#[specta::specta]
pub fn app_info(core: State<'_, Core>) -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION").to_string(),
        data_dir: core.data_dir().display().to_string(),
    }
}

#[tauri::command]
#[specta::specta]
pub fn app_state(core: State<'_, Core>) -> Result<AppState, CommandError> {
    Ok(core.app_state()?)
}

#[tauri::command]
#[specta::specta]
pub fn accept_privacy(core: State<'_, Core>) -> Result<AppState, CommandError> {
    core.accept_privacy()?;
    Ok(core.app_state()?)
}

#[tauri::command]
#[specta::specta]
pub fn list_plugins(core: State<'_, Core>) -> Result<Vec<PluginSummary>, CommandError> {
    Ok(core.plugins()?)
}

#[tauri::command]
#[specta::specta]
pub fn gmail_journey_status(core: State<'_, Core>) -> Result<JourneyStatus, CommandError> {
    let ctx = core.context("degoogle-gmail")?;
    Ok(dealphabet_degoogle_gmail::journey_status(&ctx)?)
}
