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

/// One job as the shell's Activity box shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct JobSnapshot {
    pub id: String,
    pub plugin_id: String,
    pub kind: String,
    pub title: String,
    pub part: String,
    pub state: JobState,
    /// Byte or message progress. A JavaScript number holds these sizes exactly.
    #[specta(type = specta_typescript::Number)]
    pub done: u64,
    /// Byte or message progress. A JavaScript number holds these sizes exactly.
    #[specta(type = specta_typescript::Number)]
    pub total: u64,
    pub message: String,
}

/// What a plugin's job run returned. `Paused` means it stopped at a checkpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobRun {
    Finished,
    Paused,
}

/// Reports progress into the shell while a job runs. The plugin does not
/// choose where that row is stored.
pub trait JobProgress: Send + Sync {
    fn report(&self, done: u64, total: u64, message: &str);
}

/// A progress sink that keeps nothing. Used for calls that are not a job.
pub struct SilentProgress;

impl JobProgress for SilentProgress {
    fn report(&self, _done: u64, _total: u64, _message: &str) {}
}
