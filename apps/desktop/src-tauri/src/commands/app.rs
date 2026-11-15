//! The app's own commands: privacy, settings, plugins, the journey place,
//! jobs, and help.

use freeorbit_core::ai::cloud::CloudService;
use freeorbit_core::ai::models::ModelStatus;
use freeorbit_core::{
    Accent, AppState, Appearance, AssistantSettings, Core, DataFolder, FoundModels,
    HandoverApproved, HandoverOffer, HandoverSent, HandoverTarget, JourneyPlace, Look,
    PausedJourney, PluginSummary,
};
use freeorbit_plugin_api::JobSnapshot;
use serde::Serialize;
use specta::Type;
use tauri::{AppHandle, Manager, State};

use super::CommandError;

#[derive(Debug, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    pub data_dir: String,
}

/// The app's version and data folder, for Settings.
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

/// The data folder, how much of it is used, and the last backup (APP-18, APP-21).
#[tauri::command]
#[specta::specta]
pub fn data_folder(core: State<'_, Core>) -> Result<DataFolder, CommandError> {
    Ok(core.data_folder()?)
}

/// The assistant setting, where Ollama is, and the default model (APP-17).
#[tauri::command]
#[specta::specta]
pub fn assistant_settings(core: State<'_, Core>) -> Result<AssistantSettings, CommandError> {
    Ok(core.assistant_settings()?)
}

/// Turn the assistant on or off (APP-12). Plugin progress does not change.
#[tauri::command]
#[specta::specta]
pub fn set_assistant_on(core: State<'_, Core>, on: bool) -> Result<AppState, CommandError> {
    Ok(core.set_assistant_on(on)?)
}

/// Store where Ollama is. A public address must use https (APP-17).
#[tauri::command]
#[specta::specta]
pub fn set_ollama_address(
    core: State<'_, Core>,
    address: String,
) -> Result<AppState, CommandError> {
    Ok(core.set_ollama_address(&address)?)
}

/// Store the default model (APP-17).
#[tauri::command]
#[specta::specta]
pub fn set_default_model(core: State<'_, Core>, model: String) -> Result<AppState, CommandError> {
    Ok(core.set_default_model(&model)?)
}

/// The cloud service, without its key.
#[tauri::command]
#[specta::specta]
pub fn cloud_service(core: State<'_, Core>) -> Result<CloudService, CommandError> {
    Ok(core.cloud_service()?)
}

/// Check a cloud service and save it (APP-14). It is reached over the network.
#[tauri::command]
#[specta::specta]
pub async fn connect_cloud(
    app: AppHandle,
    address: String,
    model: String,
    key: String,
) -> Result<CloudService, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<Core>()
            .connect_cloud(&address, &model, &key)
            .map_err(CommandError::from)
    })
    .await?
}

/// Ask the saved cloud service again. It is reached over the network.
#[tauri::command]
#[specta::specta]
pub async fn check_cloud(app: AppHandle) -> Result<CloudService, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<Core>()
            .check_cloud()
            .map_err(CommandError::from)
    })
    .await?
}

/// The user agreed to send to the saved cloud address.
#[tauri::command]
#[specta::specta]
pub fn confirm_cloud(core: State<'_, Core>) -> Result<CloudService, CommandError> {
    Ok(core.confirm_cloud()?)
}

/// Remove the cloud key from the keychain.
#[tauri::command]
#[specta::specta]
pub async fn remove_cloud_key(app: AppHandle) -> Result<CloudService, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<Core>()
            .remove_cloud_key()
            .map_err(CommandError::from)
    })
    .await?
}

/// Downloaded models, and those Ollama has (APP-13, APP-17).
#[tauri::command]
#[specta::specta]
pub async fn find_models(app: AppHandle) -> Result<FoundModels, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<Core>()
            .find_models()
            .map_err(CommandError::from)
    })
    .await?
}

/// The vetted models, and any download under way (APP-13).
#[tauri::command]
#[specta::specta]
pub fn model_status(core: State<'_, Core>) -> Result<ModelStatus, CommandError> {
    Ok(core.model_status()?)
}

/// Start downloading a listed model, because the user pressed Download.
#[tauri::command]
#[specta::specta]
pub fn start_model_download(core: State<'_, Core>, model_id: String) -> Result<(), CommandError> {
    core.start_model_download(&model_id)?;
    Ok(())
}

/// Stop the download and remove what it fetched of the model (APP-13).
#[tauri::command]
#[specta::specta]
pub fn cancel_model_download(core: State<'_, Core>) -> Result<(), CommandError> {
    core.cancel_model_download()?;
    Ok(())
}

/// Delete a downloaded model to get the space back (APP-13).
#[tauri::command]
#[specta::specta]
pub fn remove_model(core: State<'_, Core>, model_id: String) -> Result<AppState, CommandError> {
    Ok(core.remove_model(&model_id)?)
}

/// Store the scheme, density, font, text size, and corners (APP-26).
#[tauri::command]
#[specta::specta]
pub fn set_look(core: State<'_, Core>, look: Look) -> Result<AppState, CommandError> {
    Ok(core.set_look(&look)?)
}

/// Put Light or Dark, the accent, and the look back to their defaults (APP-26).
#[tauri::command]
#[specta::specta]
pub fn reset_appearance(core: State<'_, Core>) -> Result<AppState, CommandError> {
    Ok(core.reset_appearance()?)
}

/// Store Light or Dark, and one accent (APP-22). Plugin data and the assistant stay as they are.
#[tauri::command]
#[specta::specta]
pub fn set_appearance(
    core: State<'_, Core>,
    appearance: Appearance,
    accent: Accent,
) -> Result<AppState, CommandError> {
    Ok(core.set_appearance(appearance, accent)?)
}

#[tauri::command]
#[specta::specta]
pub fn list_plugins(core: State<'_, Core>) -> Result<Vec<PluginSummary>, CommandError> {
    Ok(core.plugins()?)
}

/// Approve a plugin's manifest (APP-04). `declinedLines` are catalog line ids.
/// A required line cancels the install. Declined optional AI actions are kept.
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

/// Accept what an updated plugin newly asks for, and turn it on (APP-05).
#[tauri::command]
#[specta::specta]
pub fn accept_plugin_lines(core: State<'_, Core>, plugin_id: String) -> Result<(), CommandError> {
    core.accept_new_lines(&plugin_id)?;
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

/// Every journey launch can offer, the last used first, with whether its
/// plugin is on, off, or waiting on a new line (APP-11.4, APP-11.5).
#[tauri::command]
#[specta::specta]
pub fn paused_journeys(core: State<'_, Core>) -> Result<Vec<PausedJourney>, CommandError> {
    Ok(core.paused_journeys()?)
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

/// Jobs the shell's status bar shows (GM-01, and later long jobs).
#[tauri::command]
#[specta::specta]
pub fn list_jobs(core: State<'_, Core>) -> Result<Vec<JobSnapshot>, CommandError> {
    Ok(core.jobs()?)
}

/// Continue paused jobs for one plugin (APP-11).
#[tauri::command]
#[specta::specta]
pub fn resume_jobs(core: State<'_, Core>, plugin_id: String) -> Result<(), CommandError> {
    core.resume_jobs(&plugin_id)?;
    Ok(())
}

/// Pause this plugin's running jobs at their next checkpoint (APP-10, GM-13).
#[tauri::command]
#[specta::specta]
pub fn pause_jobs(core: State<'_, Core>, plugin_id: String) -> Result<(), CommandError> {
    core.pause_plugin_jobs(&plugin_id)?;
    Ok(())
}

/// Steps whose explanation is hidden (APP-23).
#[tauri::command]
#[specta::specta]
pub fn hidden_help_steps(
    core: State<'_, Core>,
    plugin_id: String,
) -> Result<Vec<String>, CommandError> {
    Ok(core.hidden_help(&plugin_id)?)
}

/// Hide or show one step's explanation. It stays hidden across a restart (APP-23).
#[tauri::command]
#[specta::specta]
pub fn set_help_hidden(
    core: State<'_, Core>,
    plugin_id: String,
    step_id: String,
    hidden: bool,
) -> Result<Vec<String>, CommandError> {
    core.set_help_hidden(&plugin_id, &step_id, hidden)?;
    Ok(core.hidden_help(&plugin_id)?)
}

/// The plugins `from` can hand a list to now, each installed and on (APP-37).
#[tauri::command]
#[specta::specta]
pub fn handover_targets(
    core: State<'_, Core>,
    from: String,
) -> Result<Vec<HandoverTarget>, CommandError> {
    Ok(core.handover_targets(&from)?)
}

/// What the hand-over dialog shows: each item, with only the fields that go.
#[tauri::command]
#[specta::specta]
pub fn handover_offer(
    core: State<'_, Core>,
    from: String,
    to: String,
    kind: String,
) -> Result<HandoverOffer, CommandError> {
    Ok(core.handover_offer(&from, &to, &kind)?)
}

/// Pass a copy of the approved items, once, if they are still as shown. `day` is the page's today.
#[tauri::command]
#[specta::specta]
pub fn handover_send(
    core: State<'_, Core>,
    from: String,
    to: String,
    kind: String,
    approved: Vec<HandoverApproved>,
    day: String,
) -> Result<HandoverSent, CommandError> {
    Ok(core.handover_send(&from, &to, &kind, &approved, &day)?)
}
