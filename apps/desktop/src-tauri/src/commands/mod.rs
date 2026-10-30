//! Commands the UI calls. Each one that touches a plugin goes through
//! `Core::context` or `Core::check`, so the permission check cannot be skipped.
//! Each command only maps to a core or plugin call. The rules live there.

pub mod app;
pub mod data;
pub mod gmail;
pub mod update;

use serde::Serialize;
use specta::Type;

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
