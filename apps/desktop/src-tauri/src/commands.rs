//! Commands the UI calls. Each one that touches a plugin goes through
//! `Core::context` or `Core::check`, so the permission check cannot be skipped.

use dealphabet_core::{AppState, Core, JourneyPlace, PluginSummary};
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

/// Approve a plugin's manifest (APP-04). `declinedLines` are catalog line ids.
/// A required line cancels the install. Declined optional AI tools are kept.
#[tauri::command]
#[specta::specta]
pub fn install_plugin(
    core: State<'_, Core>,
    plugin_id: String,
    declined_lines: Vec<String>,
) -> Result<(), CommandError> {
    let lines: Vec<&str> = declined_lines.iter().map(String::as_str).collect();
    core.install(&plugin_id, &lines)?;
    Ok(())
}

/// Turn a plugin off or on (APP-06). Its data stays either way.
#[tauri::command]
#[specta::specta]
pub fn set_plugin_enabled(
    core: State<'_, Core>,
    plugin_id: String,
    enabled: bool,
) -> Result<(), CommandError> {
    core.set_enabled(&plugin_id, enabled)?;
    Ok(())
}

/// Hide the plugin and remove its keychain entries (APP-07).
/// `deleteData` also removes the plugin folder.
#[tauri::command]
#[specta::specta]
pub fn uninstall_plugin(
    core: State<'_, Core>,
    plugin_id: String,
    delete_data: bool,
) -> Result<(), CommandError> {
    core.uninstall(&plugin_id, delete_data)?;
    Ok(())
}

/// Delete the plugin folder and its keychain entries (APP-08).
/// The plugin can be installed, or already uninstalled with data kept.
#[tauri::command]
#[specta::specta]
pub fn delete_plugin_data(core: State<'_, Core>, plugin_id: String) -> Result<(), CommandError> {
    core.delete_data(&plugin_id)?;
    Ok(())
}

/// Where the user left a journey, if one is on and installed (APP-11).
#[tauri::command]
#[specta::specta]
pub fn journey_place(core: State<'_, Core>) -> Result<Option<JourneyPlace>, CommandError> {
    Ok(core.journey_place()?)
}

/// Save where the user is, as they move (APP-09, APP-10). Quitting leaves it.
#[tauri::command]
#[specta::specta]
pub fn set_journey_place(
    core: State<'_, Core>,
    plugin_id: String,
    part: String,
    item: String,
) -> Result<JourneyPlace, CommandError> {
    Ok(core.set_journey_place(&plugin_id, &part, &item)?)
}

#[tauri::command]
#[specta::specta]
pub fn gmail_journey_status(core: State<'_, Core>) -> Result<JourneyStatus, CommandError> {
    let ctx = core.context("degoogle-gmail")?;
    Ok(dealphabet_degoogle_gmail::journey_status(&ctx)?)
}

/// Record the Gmail journey as in progress (APP-09).
#[tauri::command]
#[specta::specta]
pub fn gmail_start_journey(core: State<'_, Core>) -> Result<JourneyStatus, CommandError> {
    let ctx = core.context("degoogle-gmail")?;
    Ok(dealphabet_degoogle_gmail::start_journey(&ctx)?)
}
