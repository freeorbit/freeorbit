//! Commands the UI calls. Each one that touches a plugin goes through
//! `Core::context` or `Core::check`, so the permission check cannot be skipped.
//! Each command only maps to a core or plugin call. The rules live there,
//! but for `app_menu`, which is desktop-only (ARCH-016).

pub mod app;
pub mod app_menu;
pub mod assistant;
pub mod claude;
pub mod crosslink;
pub mod data;
pub mod downlink;
pub mod update;
pub mod uplink;
pub mod window;

use freeorbit_core::Core;
use serde::Serialize;
use specta::Type;
use tauri::{AppHandle, Manager};

/// Restart the app, closing core first. A restart skips the app's normal
/// exit, so the model runner and the databases would otherwise be left open
/// (D-APP-157).
pub fn restart(app: &AppHandle) -> ! {
    if let Some(core) = app.try_state::<Core>() {
        core.close();
    }
    app.restart()
}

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

/// Run a command's body on the blocking pool with the app's core, so neither
/// the main thread nor the async runtime's workers wait on storage, files, a
/// lock a job holds, or the gate (PERF-001, D-APP-078). Every command that
/// reads app state goes through here or [`blocking_app`];
/// `tools/check/commands-async.test.mjs` holds the rule.
pub async fn blocking<T, F>(app: AppHandle, body: F) -> Result<T, CommandError>
where
    T: Send + 'static,
    F: FnOnce(&Core) -> Result<T, CommandError> + Send + 'static,
{
    blocking_app(app, move |app| body(&app.state::<Core>())).await
}

/// [`blocking`] for a body that needs the app itself: another state, a
/// restart, or a window. A failed join is one sentence, not task internals
/// (ERR-075).
pub async fn blocking_app<T, F>(app: AppHandle, body: F) -> Result<T, CommandError>
where
    T: Send + 'static,
    F: FnOnce(AppHandle) -> Result<T, CommandError> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(move || body(app))
        .await
        .map_err(|_| CommandError {
            message: "The app stopped that action. Try again.".into(),
        })?
}
