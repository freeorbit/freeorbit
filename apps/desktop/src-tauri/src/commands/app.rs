//! The app's own commands: privacy, settings, plugins, the journey place,
//! jobs, and help.

use crate::commands::blocking;
use freeorbit_core::ai::cloud::CloudService;
use freeorbit_core::ai::local::models::ModelStatus;
use freeorbit_core::{
    Accent, AppState, Appearance, AssistantSettings, Core, DataFolder, FoundModels,
    HandoverApproved, HandoverOffer, HandoverSent, HandoverTarget, JourneyPlace, LaunchWhenPaused,
    Look, PausedJourney, PluginSummary, SetupStep, SupportState,
};
use freeorbit_plugin_api::JobSnapshot;
use serde::Serialize;
use specta::Type;
use tauri::{AppHandle, State};

use super::CommandError;

#[derive(Debug, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    pub data_dir: String,
}

/// The app's version and data folder, for Settings. Reads memory only, so it
/// stays a plain command (PERF-001).
#[tauri::command]
#[specta::specta]
pub fn app_info(core: State<'_, Core>) -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION").to_string(),
        data_dir: core.data_dir().display().to_string(),
    }
}

/// What the app needs at launch: the privacy answer, the look, and the AI
/// settings (APP-01).
#[tauri::command]
#[specta::specta]
pub async fn app_state(app: AppHandle) -> Result<AppState, CommandError> {
    blocking(app, move |core| Ok(core.app_state()?)).await
}

/// Record that the user read the privacy note and went on (APP-01).
#[tauri::command]
#[specta::specta]
pub async fn accept_privacy(app: AppHandle) -> Result<AppState, CommandError> {
    blocking(app, move |core| {
        core.accept_privacy()?;
        Ok(core.app_state()?)
    })
    .await
}

/// Save where the first-run setup is (APP-46).
#[tauri::command]
#[specta::specta]
pub async fn set_setup_step(app: AppHandle, step: SetupStep) -> Result<AppState, CommandError> {
    blocking(app, move |core| Ok(core.set_setup_step(step)?)).await
}

/// Whether the yearly support card shows, and its choices (APP-47).
#[tauri::command]
#[specta::specta]
pub async fn support_state(app: AppHandle) -> Result<SupportState, CommandError> {
    blocking(app, move |core| Ok(core.support_state()?)).await
}

/// Not now on the support card: it waits a year (APP-47).
#[tauri::command]
#[specta::specta]
pub async fn support_not_now(app: AppHandle) -> Result<SupportState, CommandError> {
    blocking(app, move |core| Ok(core.support_not_now()?)).await
}

/// I already gave, or its Undo (APP-47).
#[tauri::command]
#[specta::specta]
pub async fn set_support_given(app: AppHandle, given: bool) -> Result<SupportState, CommandError> {
    blocking(app, move |core| Ok(core.set_support_given(given)?)).await
}

/// Ask once a year, on or off (APP-47).
#[tauri::command]
#[specta::specta]
pub async fn set_support_ask_yearly(
    app: AppHandle,
    on: bool,
) -> Result<SupportState, CommandError> {
    blocking(app, move |core| Ok(core.set_support_ask_yearly(on)?)).await
}

/// The data folder, how much of it is used, and the last backup (APP-18, APP-21).
#[tauri::command]
#[specta::specta]
pub async fn data_folder(app: AppHandle) -> Result<DataFolder, CommandError> {
    blocking(app, move |core| Ok(core.data_folder()?)).await
}

/// The assistant setting, where Ollama is, and the default model (APP-17).
#[tauri::command]
#[specta::specta]
pub async fn assistant_settings(app: AppHandle) -> Result<AssistantSettings, CommandError> {
    blocking(app, move |core| Ok(core.assistant_settings()?)).await
}

/// Turn the assistant on or off (APP-12). Plugin progress does not change.
#[tauri::command]
#[specta::specta]
pub async fn set_assistant_on(app: AppHandle, on: bool) -> Result<AppState, CommandError> {
    blocking(app, move |core| Ok(core.set_assistant_on(on)?)).await
}

/// Store where Ollama is. A public address must use https (APP-17).
#[tauri::command]
#[specta::specta]
pub async fn set_ollama_address(app: AppHandle, address: String) -> Result<AppState, CommandError> {
    blocking(app, move |core| Ok(core.set_ollama_address(&address)?)).await
}

/// Store the default model (APP-17).
#[tauri::command]
#[specta::specta]
pub async fn set_default_model(app: AppHandle, model: String) -> Result<AppState, CommandError> {
    blocking(app, move |core| Ok(core.set_default_model(&model)?)).await
}

/// The cloud service, without its key.
#[tauri::command]
#[specta::specta]
pub async fn cloud_service(app: AppHandle) -> Result<CloudService, CommandError> {
    blocking(app, move |core| Ok(core.cloud_service()?)).await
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
    blocking(app, move |core| {
        Ok(core.connect_cloud(&address, &model, &key)?)
    })
    .await
}

/// Ask the saved cloud service again. It is reached over the network.
#[tauri::command]
#[specta::specta]
pub async fn check_cloud(app: AppHandle) -> Result<CloudService, CommandError> {
    blocking(app, move |core| Ok(core.check_cloud()?)).await
}

/// The user agreed to send to the saved cloud address.
#[tauri::command]
#[specta::specta]
pub async fn confirm_cloud(app: AppHandle) -> Result<CloudService, CommandError> {
    blocking(app, move |core| Ok(core.confirm_cloud()?)).await
}

/// Remove the cloud key from the keychain.
#[tauri::command]
#[specta::specta]
pub async fn remove_cloud_key(app: AppHandle) -> Result<CloudService, CommandError> {
    blocking(app, move |core| Ok(core.remove_cloud_key()?)).await
}

/// Downloaded models, and those Ollama has (APP-13, APP-17).
#[tauri::command]
#[specta::specta]
pub async fn find_models(app: AppHandle) -> Result<FoundModels, CommandError> {
    blocking(app, move |core| Ok(core.find_models()?)).await
}

/// The vetted models, and any download under way (APP-13).
#[tauri::command]
#[specta::specta]
pub async fn model_status(app: AppHandle) -> Result<ModelStatus, CommandError> {
    blocking(app, move |core| Ok(core.model_status()?)).await
}

/// Start downloading a listed model, because the user pressed Download.
#[tauri::command]
#[specta::specta]
pub async fn start_model_download(app: AppHandle, model_id: String) -> Result<(), CommandError> {
    blocking(app, move |core| {
        core.start_model_download(&model_id)?;
        Ok(())
    })
    .await
}

/// Stop the download and remove what it fetched of the model (APP-13).
#[tauri::command]
#[specta::specta]
pub async fn cancel_model_download(app: AppHandle) -> Result<(), CommandError> {
    blocking(app, move |core| {
        core.cancel_model_download()?;
        Ok(())
    })
    .await
}

/// Delete a downloaded model to get the space back (APP-13).
#[tauri::command]
#[specta::specta]
pub async fn remove_model(app: AppHandle, model_id: String) -> Result<AppState, CommandError> {
    blocking(app, move |core| Ok(core.remove_model(&model_id)?)).await
}

/// Store the scheme, density, font, text size, and corners (APP-26).
#[tauri::command]
#[specta::specta]
pub async fn set_look(app: AppHandle, look: Look) -> Result<AppState, CommandError> {
    blocking(app, move |core| Ok(core.set_look(&look)?)).await
}

/// Put Light or Dark, the accent, and the look back to their defaults (APP-26).
#[tauri::command]
#[specta::specta]
pub async fn reset_appearance(app: AppHandle) -> Result<AppState, CommandError> {
    blocking(app, move |core| Ok(core.reset_appearance()?)).await
}

/// Store Light or Dark, and one accent (APP-22). Plugin data and the assistant stay as they are.
#[tauri::command]
#[specta::specta]
pub async fn set_appearance(
    app: AppHandle,
    appearance: Appearance,
    accent: Accent,
) -> Result<AppState, CommandError> {
    blocking(
        app,
        move |core| Ok(core.set_appearance(appearance, accent)?),
    )
    .await
}

/// Store what launch does with a paused move (APP-11.6). Paused moves are kept.
#[tauri::command]
#[specta::specta]
pub async fn set_launch_when_paused(
    app: AppHandle,
    choice: LaunchWhenPaused,
) -> Result<AppState, CommandError> {
    blocking(app, move |core| Ok(core.set_launch_when_paused(choice)?)).await
}

/// The catalog: every plugin, installed or not, with what it would use (APP-03).
#[tauri::command]
#[specta::specta]
pub async fn list_plugins(app: AppHandle) -> Result<Vec<PluginSummary>, CommandError> {
    blocking(app, move |core| Ok(core.plugins()?)).await
}

/// Approve a plugin's manifest (APP-04). `declinedLines` are catalog line ids.
/// A required line cancels the install. Declined optional AI actions are kept.
#[tauri::command]
#[specta::specta]
pub async fn install_plugin(
    app: AppHandle,
    plugin_id: String,
    declined_lines: Vec<String>,
) -> Result<(), CommandError> {
    blocking(app, move |core| {
        let lines: Vec<&str> = declined_lines.iter().map(String::as_str).collect();
        core.install(&plugin_id, &lines)?;
        Ok(())
    })
    .await
}

/// Turn a plugin off or on (APP-06). Its data stays either way.
#[tauri::command]
#[specta::specta]
pub async fn set_plugin_enabled(
    app: AppHandle,
    plugin_id: String,
    enabled: bool,
) -> Result<(), CommandError> {
    blocking(app, move |core| {
        core.set_enabled(&plugin_id, enabled)?;
        Ok(())
    })
    .await
}

/// Hide the plugin and remove its keychain entries (APP-07).
/// `deleteData` also removes the plugin folder.
#[tauri::command]
#[specta::specta]
pub async fn uninstall_plugin(
    app: AppHandle,
    plugin_id: String,
    delete_data: bool,
) -> Result<(), CommandError> {
    blocking(app, move |core| {
        core.uninstall(&plugin_id, delete_data)?;
        Ok(())
    })
    .await
}

/// Accept what an updated plugin newly asks for, and turn it on (APP-05).
#[tauri::command]
#[specta::specta]
pub async fn accept_plugin_lines(app: AppHandle, plugin_id: String) -> Result<(), CommandError> {
    blocking(app, move |core| {
        core.accept_new_lines(&plugin_id)?;
        Ok(())
    })
    .await
}

/// Delete the plugin folder and its keychain entries (APP-08).
/// The plugin can be installed, or already uninstalled with data kept.
#[tauri::command]
#[specta::specta]
pub async fn delete_plugin_data(app: AppHandle, plugin_id: String) -> Result<(), CommandError> {
    blocking(app, move |core| {
        core.delete_data(&plugin_id)?;
        Ok(())
    })
    .await
}

/// Where the user left a journey, if one is on and installed (APP-11).
#[tauri::command]
#[specta::specta]
pub async fn journey_place(app: AppHandle) -> Result<Option<JourneyPlace>, CommandError> {
    blocking(app, move |core| Ok(core.journey_place()?)).await
}

/// Every journey launch can offer, the last used first, with whether its
/// plugin is on, off, or waiting on a new line (APP-11.4, APP-11.5).
#[tauri::command]
#[specta::specta]
pub async fn paused_journeys(app: AppHandle) -> Result<Vec<PausedJourney>, CommandError> {
    blocking(app, move |core| Ok(core.paused_journeys()?)).await
}

/// Save where the user is, as they move (APP-09, APP-10). Quitting leaves it.
#[tauri::command]
#[specta::specta]
pub async fn set_journey_place(
    app: AppHandle,
    plugin_id: String,
    part: String,
    item: String,
) -> Result<JourneyPlace, CommandError> {
    blocking(app, move |core| {
        Ok(core.set_journey_place(&plugin_id, &part, &item)?)
    })
    .await
}

/// Jobs the shell's status bar shows (GM-01, and later long jobs).
#[tauri::command]
#[specta::specta]
pub async fn list_jobs(app: AppHandle) -> Result<Vec<JobSnapshot>, CommandError> {
    blocking(app, move |core| Ok(core.jobs()?)).await
}

/// Continue paused jobs for one plugin (APP-11).
#[tauri::command]
#[specta::specta]
pub async fn resume_jobs(app: AppHandle, plugin_id: String) -> Result<(), CommandError> {
    blocking(app, move |core| {
        core.resume_jobs(&plugin_id)?;
        Ok(())
    })
    .await
}

/// Pause this plugin's running jobs at their next checkpoint (APP-10, GM-13).
#[tauri::command]
#[specta::specta]
pub async fn pause_jobs(app: AppHandle, plugin_id: String) -> Result<(), CommandError> {
    blocking(app, move |core| {
        core.pause_plugin_jobs(&plugin_id)?;
        Ok(())
    })
    .await
}

/// Steps whose explanation is hidden (APP-23).
#[tauri::command]
#[specta::specta]
pub async fn hidden_help_steps(
    app: AppHandle,
    plugin_id: String,
) -> Result<Vec<String>, CommandError> {
    blocking(app, move |core| Ok(core.hidden_help(&plugin_id)?)).await
}

/// Hide or show one step's explanation. It stays hidden across a restart (APP-23).
#[tauri::command]
#[specta::specta]
pub async fn set_help_hidden(
    app: AppHandle,
    plugin_id: String,
    step_id: String,
    hidden: bool,
) -> Result<Vec<String>, CommandError> {
    blocking(app, move |core| {
        core.set_help_hidden(&plugin_id, &step_id, hidden)?;
        Ok(core.hidden_help(&plugin_id)?)
    })
    .await
}

/// The plugins `from` can hand a list to now, each installed and on (APP-37).
#[tauri::command]
#[specta::specta]
pub async fn handover_targets(
    app: AppHandle,
    from: String,
) -> Result<Vec<HandoverTarget>, CommandError> {
    blocking(app, move |core| Ok(core.handover_targets(&from)?)).await
}

/// What the hand-over dialog shows: each item, with only the fields that go.
#[tauri::command]
#[specta::specta]
pub async fn handover_offer(
    app: AppHandle,
    from: String,
    to: String,
    kind: String,
) -> Result<HandoverOffer, CommandError> {
    blocking(app, move |core| Ok(core.handover_offer(&from, &to, &kind)?)).await
}

/// Pass a copy of the approved items, once, if they are still as shown. `day` is the page's today.
#[tauri::command]
#[specta::specta]
pub async fn handover_send(
    app: AppHandle,
    from: String,
    to: String,
    kind: String,
    approved: Vec<HandoverApproved>,
    day: String,
) -> Result<HandoverSent, CommandError> {
    blocking(app, move |core| {
        Ok(core.handover_send(&from, &to, &kind, &approved, &day)?)
    })
    .await
}
