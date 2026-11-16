//! Commands the UI calls. Each one that touches a plugin goes through
//! `Core::context` or `Core::check`, so the permission check cannot be skipped.
//! Each command only maps to a core or plugin call. The rules live there.

pub mod app;
pub mod assistant;
pub mod claude;
pub mod data;
pub mod downlink;
pub mod update;
pub mod uplink;

use freeorbit_core::Core;
use serde::Serialize;
use specta::Type;
use tauri::{AppHandle, Manager};

/// Restart the app, stopping the model runner first. A restart skips the app's
/// normal exit, so the runner would otherwise be left behind.
pub fn restart(app: &AppHandle) -> ! {
    if let Some(core) = app.try_state::<Core>() {
        core.stop_model_runner();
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
