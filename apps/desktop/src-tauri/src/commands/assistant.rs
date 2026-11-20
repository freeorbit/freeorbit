//! The assistant panel (APP-15, APP-29, APP-30, APP-31). Each command names the
//! plugin that is open, so one plugin's conversation stays its own.

use crate::commands::blocking;
use freeorbit_core::ai::panel::AssistantPanel;
use freeorbit_core::ai::tool_server::ToolServer;
use freeorbit_core::ai::tool_uses::{ToolChoice, ToolPermission, ToolUseState};
use freeorbit_core::ai::types::{ChatState, DraftState};
use tauri::AppHandle;

use super::CommandError;

/// What the panel draws for a plugin. It may ask Ollama for its models.
#[tauri::command]
#[specta::specta]
pub async fn assistant_panel(
    app: AppHandle,
    plugin_id: String,
) -> Result<AssistantPanel, CommandError> {
    blocking(app, move |core| Ok(core.assistant_panel(&plugin_id)?)).await
}

/// A plugin's conversation so far, with a reply as far as it has come.
#[tauri::command]
#[specta::specta]
pub async fn chat_state(app: AppHandle, plugin_id: String) -> Result<ChatState, CommandError> {
    blocking(app, move |core| Ok(core.chat_state(&plugin_id)?)).await
}

/// Ask the plugin's helper. The reply arrives in `chat_state`.
#[tauri::command]
#[specta::specta]
pub async fn send_chat(
    app: AppHandle,
    plugin_id: String,
    text: String,
) -> Result<(), CommandError> {
    blocking(app, move |core| {
        core.send_chat(&plugin_id, &text)?;
        Ok(())
    })
    .await
}

/// The actions this plugin can offer now. Empty with the assistant off.
#[tauri::command]
#[specta::specta]
pub async fn assistant_actions(
    app: AppHandle,
    plugin_id: String,
) -> Result<Vec<String>, CommandError> {
    blocking(app, move |core| Ok(core.assistant_actions(&plugin_id)?)).await
}

/// A control asked about something: set the topic, and send its question.
#[tauri::command]
#[specta::specta]
pub async fn ask_assistant_about(
    app: AppHandle,
    plugin_id: String,
    action_id: String,
    subject: String,
    question: Option<String>,
) -> Result<(), CommandError> {
    blocking(app, move |core| {
        core.ask_about(&plugin_id, &action_id, &subject, question.as_deref())?;
        Ok(())
    })
    .await
}

/// The user left what the topic was about.
#[tauri::command]
#[specta::specta]
pub async fn clear_assistant_topic(app: AppHandle, plugin_id: String) -> Result<(), CommandError> {
    blocking(app, move |core| {
        core.clear_assistant_topic(&plugin_id)?;
        Ok(())
    })
    .await
}

/// Ask the model to write an action's text. It arrives in `assistant_draft`.
#[tauri::command]
#[specta::specta]
pub async fn start_assistant_draft(
    app: AppHandle,
    plugin_id: String,
    action_id: String,
) -> Result<(), CommandError> {
    blocking(app, move |core| {
        core.start_draft(&plugin_id, &action_id, "", None)?;
        Ok(())
    })
    .await
}

/// Ask for the topic's text rewritten in the user's words, from the panel's box.
#[tauri::command]
#[specta::specta]
pub async fn rewrite_assistant_topic(
    app: AppHandle,
    plugin_id: String,
    words: String,
) -> Result<(), CommandError> {
    blocking(app, move |core| {
        core.rewrite_topic(&plugin_id, &words)?;
        Ok(())
    })
    .await
}

/// How the plugin's draft stands.
#[tauri::command]
#[specta::specta]
pub async fn assistant_draft(
    app: AppHandle,
    plugin_id: String,
) -> Result<DraftState, CommandError> {
    blocking(app, move |core| Ok(core.draft_state(&plugin_id)?)).await
}

/// Forget a finished draft, once the page has it.
#[tauri::command]
#[specta::specta]
pub async fn clear_assistant_draft(app: AppHandle, plugin_id: String) -> Result<(), CommandError> {
    blocking(app, move |core| {
        core.clear_draft(&plugin_id)?;
        Ok(())
    })
    .await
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
    blocking(app, move |core| {
        Ok(core.start_proposal(&plugin_id, &action_id, &subject)?)
    })
    .await
}

/// Store the proposal in the panel. `replace` is the user's yes to replacing
/// what they wrote.
#[tauri::command]
#[specta::specta]
pub async fn save_assistant_proposal(
    app: AppHandle,
    plugin_id: String,
    replace: bool,
) -> Result<(), CommandError> {
    blocking(app, move |core| {
        core.save_proposal(&plugin_id, replace)?;
        Ok(())
    })
    .await
}

/// The saved tool servers, and what each offers now (APP-32).
#[tauri::command]
#[specta::specta]
pub async fn tool_servers(app: AppHandle) -> Result<Vec<ToolServer>, CommandError> {
    blocking(app, move |core| Ok(core.tool_servers()?)).await
}

/// Connect to a server the user runs. Saved only if it answers.
#[tauri::command]
#[specta::specta]
pub async fn connect_tool_server(
    app: AppHandle,
    address: String,
) -> Result<Vec<ToolServer>, CommandError> {
    blocking(app, move |core| Ok(core.connect_tool_server(&address)?)).await
}

/// Forget one tool server.
#[tauri::command]
#[specta::specta]
pub async fn remove_tool_server(app: AppHandle, address: String) -> Result<(), CommandError> {
    blocking(app, move |core| {
        core.remove_tool_server(&address)?;
        Ok(())
    })
    .await
}

/// What a plugin may use, and what each line uses now (APP-33).
#[tauri::command]
#[specta::specta]
pub async fn plugin_tool_uses(
    app: AppHandle,
    plugin_id: String,
) -> Result<Vec<ToolUseState>, CommandError> {
    blocking(app, move |core| Ok(core.tool_uses(&plugin_id)?)).await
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
    blocking(app, move |core| {
        Ok(core.set_tool_use(&plugin_id, &use_id, permission, choice)?)
    })
    .await
}

/// The user's answer to a step on Ask each time.
#[tauri::command]
#[specta::specta]
pub async fn answer_tool_ask(
    app: AppHandle,
    plugin_id: String,
    send: bool,
) -> Result<(), CommandError> {
    blocking(app, move |core| {
        core.answer_tool_ask(&plugin_id, send)?;
        Ok(())
    })
    .await
}

/// Change the model for this plugin only (APP-31).
#[tauri::command]
#[specta::specta]
pub async fn set_plugin_model(
    app: AppHandle,
    plugin_id: String,
    model: String,
) -> Result<(), CommandError> {
    blocking(app, move |core| {
        core.set_plugin_model(&plugin_id, &model)?;
        Ok(())
    })
    .await
}

/// Stop suggesting a model for this plugin (APP-30).
#[tauri::command]
#[specta::specta]
pub async fn dismiss_model_tip(app: AppHandle, plugin_id: String) -> Result<(), CommandError> {
    blocking(app, move |core| {
        core.dismiss_model_tip(&plugin_id)?;
        Ok(())
    })
    .await
}
