//! Claude in Settings (APP-44): its state, Connect, and Remove. The key goes
//! to core and never comes back.

use crate::commands::blocking;
use freeorbit_core::ai::claude::ClaudeState;
use tauri::AppHandle;

use super::CommandError;

/// Claude's group: connected or not, its model, and the spend by month.
#[tauri::command]
#[specta::specta]
pub async fn claude_state(app: AppHandle) -> Result<ClaudeState, CommandError> {
    blocking(app, move |core| Ok(core.claude()?)).await
}

/// Connect, after the confirmation: one test message to Anthropic, over the network.
#[tauri::command]
#[specta::specta]
pub async fn connect_claude(app: AppHandle, key: String) -> Result<ClaudeState, CommandError> {
    blocking(app, move |core| Ok(core.connect_claude(&key)?)).await
}

/// Remove Claude's key from the keychain; the spend record stays.
#[tauri::command]
#[specta::specta]
pub async fn remove_claude_key(app: AppHandle) -> Result<ClaudeState, CommandError> {
    blocking(app, move |core| Ok(core.remove_claude_key()?)).await
}
