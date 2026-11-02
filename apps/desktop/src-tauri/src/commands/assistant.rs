//! The assistant panel (APP-15, APP-29, APP-30, APP-31). Each command names the
//! plugin that is open, so one plugin's conversation stays its own.

use dealphabet_core::ai::panel::AssistantPanel;
use dealphabet_core::ai::tool_server::ToolServer;
use dealphabet_core::ai::types::{ChatState, DraftState};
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

/// The tools this plugin can offer now. Empty with the assistant off.
#[tauri::command]
#[specta::specta]
pub fn assistant_actions(
    core: State<'_, Core>,
    plugin_id: String,
) -> Result<Vec<String>, CommandError> {
    Ok(core.assistant_actions(&plugin_id)?)
}

/// A control asked about something: set the topic, and send its question.
#[tauri::command]
#[specta::specta]
pub fn ask_assistant_about(
    core: State<'_, Core>,
    plugin_id: String,
    action_id: String,
    subject: String,
    question: Option<String>,
) -> Result<(), CommandError> {
    core.ask_about(&plugin_id, &action_id, &subject, question.as_deref())?;
    Ok(())
}

/// The user left what the topic was about.
#[tauri::command]
#[specta::specta]
pub fn clear_assistant_topic(core: State<'_, Core>, plugin_id: String) -> Result<(), CommandError> {
    core.clear_assistant_topic(&plugin_id)?;
    Ok(())
}

/// Ask the model to write a tool's text. It arrives in `assistant_draft`.
#[tauri::command]
#[specta::specta]
pub fn start_assistant_draft(
    core: State<'_, Core>,
    plugin_id: String,
    action_id: String,
) -> Result<(), CommandError> {
    core.start_draft(&plugin_id, &action_id)?;
    Ok(())
}

/// How the plugin's draft stands.
#[tauri::command]
#[specta::specta]
pub fn assistant_draft(
    core: State<'_, Core>,
    plugin_id: String,
) -> Result<DraftState, CommandError> {
    Ok(core.draft_state(&plugin_id)?)
}

/// Forget a finished draft, once the page has it.
#[tauri::command]
#[specta::specta]
pub fn clear_assistant_draft(core: State<'_, Core>, plugin_id: String) -> Result<(), CommandError> {
    core.clear_draft(&plugin_id)?;
    Ok(())
}

/// A control asked for a proposal. It arrives in `chat_state`.
#[tauri::command]
#[specta::specta]
pub fn start_assistant_proposal(
    core: State<'_, Core>,
    plugin_id: String,
    action_id: String,
    subject: String,
) -> Result<(), CommandError> {
    core.start_proposal(&plugin_id, &action_id, &subject)?;
    Ok(())
}

/// Store the proposal in the panel. `replace` is the user's yes to replacing
/// what they wrote.
#[tauri::command]
#[specta::specta]
pub fn save_assistant_proposal(
    core: State<'_, Core>,
    plugin_id: String,
    replace: bool,
) -> Result<(), CommandError> {
    core.save_proposal(&plugin_id, replace)?;
    Ok(())
}

/// The saved tool server, and what it offers now (APP-32).
#[tauri::command]
#[specta::specta]
pub async fn tool_server(app: AppHandle) -> Result<ToolServer, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<Core>()
            .tool_server()
            .map_err(CommandError::from)
    })
    .await?
}

/// Connect to a server the user runs. Saved only if it answers.
#[tauri::command]
#[specta::specta]
pub async fn connect_tool_server(
    app: AppHandle,
    address: String,
) -> Result<ToolServer, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<Core>()
            .connect_tool_server(&address)
            .map_err(CommandError::from)
    })
    .await?
}

/// Pick the tool and the text to send.
#[tauri::command]
#[specta::specta]
pub async fn set_tool_choice(
    app: AppHandle,
    tool: String,
    text: String,
) -> Result<ToolServer, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<Core>()
            .set_tool_choice(&tool, &text)
            .map_err(CommandError::from)
    })
    .await?
}

/// Forget the tool server.
#[tauri::command]
#[specta::specta]
pub fn remove_tool_server(core: State<'_, Core>) -> Result<(), CommandError> {
    core.remove_tool_server()?;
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
