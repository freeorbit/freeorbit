//! Types for long jobs. The runner is built with the pause and resume stories
//! (APP-10, APP-11).

use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Type)]
pub struct JobId(pub String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum JobState {
    Queued,
    Running,
    Paused,
    Failed,
    Done,
}

/// Progress on one unit of a job (a folder, a calendar). A failed unit is
/// retried on its own; finished units stay finished.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct Checkpoint {
    pub job: JobId,
    pub unit: String,
    pub state: JobState,
    pub detail: Option<String>,
}
