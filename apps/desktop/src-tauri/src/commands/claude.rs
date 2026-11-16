//! Claude in Settings (APP-44): its state, Connect, and Remove. The key goes
//! to core and never comes back.

use freeorbit_core::ai::claude::ClaudeState;
use freeorbit_core::Core;
use tauri::{AppHandle, Manager, State};

use super::CommandError;

/// Claude's group: connected or not, its model, and the spend by month.
#[tauri::command]
#[specta::specta]
pub fn claude_state(core: State<'_, Core>) -> Result<ClaudeState, CommandError> {
    Ok(core.claude()?)
}

/// Connect, after the confirmation: one test message to Anthropic, over the network.
#[tauri::command]
#[specta::specta]
pub async fn connect_claude(app: AppHandle, key: String) -> Result<ClaudeState, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<Core>()
            .connect_claude(&key)
            .map_err(CommandError::from)
    })
    .await?
}

/// Remove Claude's key from the keychain; the spend record stays.
#[tauri::command]
#[specta::specta]
pub fn remove_claude_key(core: State<'_, Core>) -> Result<ClaudeState, CommandError> {
    Ok(core.remove_claude_key()?)
}
