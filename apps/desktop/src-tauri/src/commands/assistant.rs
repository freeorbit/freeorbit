//! The assistant panel (APP-15, APP-29, APP-30, APP-31). Each command names the
//! plugin that is open, so one plugin's conversation stays its own.

use freeorbit_core::ai::panel::AssistantPanel;
use freeorbit_core::ai::tool_server::ToolServer;
use freeorbit_core::ai::tool_uses::{ToolChoice, ToolPermission, ToolUseState};
use freeorbit_core::ai::types::{ChatState, DraftState};
use freeorbit_core::Core;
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

/// The actions this plugin can offer now. Empty with the assistant off.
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

/// Ask the model to write an action's text. It arrives in `assistant_draft`.
#[tauri::command]
#[specta::specta]
pub fn start_assistant_draft(
    core: State<'_, Core>,
    plugin_id: String,
    action_id: String,
) -> Result<(), CommandError> {
    core.start_draft(&plugin_id, &action_id, "", None)?;
    Ok(())
}

/// Ask for the topic's text rewritten in the user's words, from the panel's box.
#[tauri::command]
#[specta::specta]
pub fn rewrite_assistant_topic(
    core: State<'_, Core>,
    plugin_id: String,
    ask: String,
) -> Result<(), CommandError> {
    core.rewrite_topic(&plugin_id, &ask)?;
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
pub async fn start_assistant_proposal(
    app: AppHandle,
    plugin_id: String,
    action_id: String,
    subject: String,
) -> Result<(), CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<Core>()
            .start_proposal(&plugin_id, &action_id, &subject)
            .map_err(CommandError::from)
    })
    .await?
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

/// The saved tool servers, and what each offers now (APP-32).
#[tauri::command]
#[specta::specta]
pub async fn tool_servers(app: AppHandle) -> Result<Vec<ToolServer>, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<Core>()
            .tool_servers()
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
) -> Result<Vec<ToolServer>, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<Core>()
            .connect_tool_server(&address)
            .map_err(CommandError::from)
    })
    .await?
}

/// Forget one tool server.
#[tauri::command]
#[specta::specta]
pub fn remove_tool_server(core: State<'_, Core>, address: String) -> Result<(), CommandError> {
    core.remove_tool_server(&address)?;
    Ok(())
}

/// What a plugin may use, and what each line uses now (APP-33).
#[tauri::command]
#[specta::specta]
pub async fn plugin_tool_uses(
    app: AppHandle,
    plugin_id: String,
) -> Result<Vec<ToolUseState>, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<Core>()
            .tool_uses(&plugin_id)
            .map_err(CommandError::from)
    })
    .await?
}

/// Change one line for this plugin only.
#[tauri::command]
#[specta::specta]
pub async fn set_plugin_tool_use(
    app: AppHandle,
    plugin_id: String,
    use_id: String,
    permission: ToolPermission,
    choice: Option<ToolChoice>,
) -> Result<Vec<ToolUseState>, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<Core>()
            .set_tool_use(&plugin_id, &use_id, permission, choice)
            .map_err(CommandError::from)
    })
    .await?
}

/// The user's answer to a step on Ask each time.
#[tauri::command]
#[specta::specta]
pub fn answer_tool_ask(
    core: State<'_, Core>,
    plugin_id: String,
    send: bool,
) -> Result<(), CommandError> {
    core.answer_tool_ask(&plugin_id, send)?;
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
