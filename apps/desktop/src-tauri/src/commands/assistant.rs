//! The assistant panel (APP-15, APP-29, APP-30, APP-31). Each command names the
//! plugin that is open, so one plugin's conversation stays its own.

use dealphabet_core::ai::chat::ChatState;
use dealphabet_core::ai::panel::AssistantPanel;
use dealphabet_core::Core;
use tauri::{AppHandle, Manager, State};

use super::CommandError;

/// What the panel draws for a plugin. It may ask Ollama for its models.
#[tauri::command]
#[specta::specta]
pub async fn assistant_panel(
    app: AppHandle,
    plugin_id: String,
) -> Result<AssistantPanel, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<Core>()
            .assistant_panel(&plugin_id)
            .map_err(CommandError::from)
    })
    .await?
}

/// A plugin's conversation so far, with a reply as far as it has come.
#[tauri::command]
#[specta::specta]
pub fn chat_state(core: State<'_, Core>, plugin_id: String) -> Result<ChatState, CommandError> {
    Ok(core.chat_state(&plugin_id)?)
}

/// Ask the plugin's helper. The reply arrives in `chat_state`.
#[tauri::command]
#[specta::specta]
pub fn send_chat(
    core: State<'_, Core>,
    plugin_id: String,
    text: String,
) -> Result<(), CommandError> {
    core.send_chat(&plugin_id, &text)?;
    Ok(())
}

/// Change the model for this plugin only (APP-31).
#[tauri::command]
#[specta::specta]
pub fn set_plugin_model(
    core: State<'_, Core>,
    plugin_id: String,
    model: String,
) -> Result<(), CommandError> {
    core.set_plugin_model(&plugin_id, &model)?;
    Ok(())
}

/// Stop suggesting a model for this plugin (APP-30).
#[tauri::command]
#[specta::specta]
pub fn dismiss_model_tip(core: State<'_, Core>, plugin_id: String) -> Result<(), CommandError> {
    core.dismiss_model_tip(&plugin_id)?;
    Ok(())
}
