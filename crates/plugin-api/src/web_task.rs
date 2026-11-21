//! A plugin's fixed request to Claude with its web tools (APP-44, D-APP-041,
//! D-APP-042). The plugin gives what is fixed and its data; core holds the key,
//! adds the tools within these limits, and returns what Claude said. A plugin
//! never sees the key, and nothing it gets back is stored by core.

use std::fmt;
use std::num::NonZeroU64;

/// One fixed request. Every field but `data` is the plugin's own, never typed
/// by the user, so the request stays what the plugin's tool line says it sends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebTask {
    /// The manifest's tool line for Claude's web tools, whose Ask each time,
    /// Allow, or Off decides whether the task may run (APP-33).
    pub tool_use: String,
    /// The fixed instructions, cached between tasks.
    pub system: String,
    /// The plugin's data, sent as one marked block.
    pub data: String,
    /// The JSON Schema the reply must follow, as JSON text.
    pub schema: String,
    pub max_searches: u32,
    pub max_fetches: u32,
    /// The only domains a page may be read from. Empty means no page is read.
    pub fetch_domains: Vec<String>,
    /// The most this task may cost, in millionths of a dollar: each round's
    /// reply is held to what is left, and the task stops before a round that
    /// could pass it (SEC-098). Never zero, so no task runs uncapped (SEC-105).
    pub max_cost_micros: NonZeroU64,
}

/// What came back. The plugin checks `reply` before it keeps any of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebTaskReply {
    /// JSON text that follows the task's schema.
    pub reply: String,
    /// Every address Claude read, in order.
    pub fetched: Vec<String>,
    /// The model that answered: the fallback's when Claude's own declined.
    pub model: String,
    pub searches: u64,
    /// What the task cost, in millionths of a dollar, from the app's price table.
    pub cost_micros: u64,
}

/// Why a web task gave no reply, so a run of many knows whether to go on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WebTaskError {
    /// Claude cannot be used now: not connected, the assistant off, or the
    /// plugin's line Off or not said yes to. No task can run; the run ends.
    Unavailable(String),
    /// Claude refused the account, such as a wrong key or no credit left. The
    /// run ends, with Claude's words and no part of the key (GM-37.8).
    Account(String),
    /// This one task failed: a timeout, an overload, a refusal of the request,
    /// or a reply cut off. The next may still run (GM-37.9).
    Service(String),
    /// Core sent nothing, since even the first round could pass the task's
    /// share of the cap (SEC-098). Nothing was spent, and the run is at its cap.
    OverShare(String),
}

impl fmt::Display for WebTaskError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (Self::Unavailable(text)
        | Self::Account(text)
        | Self::Service(text)
        | Self::OverShare(text)) = self;
        f.write_str(text)
    }
}

impl std::error::Error for WebTaskError {}

/// A task that gave no reply, and what it cost before it stopped, so a run's
/// cap counts money already spent (SEC-097).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebTaskFailed {
    pub error: WebTaskError,
    /// In millionths of a dollar, an estimate included when no usage came.
    pub cost_micros: u64,
}

impl From<WebTaskError> for WebTaskFailed {
    fn from(error: WebTaskError) -> Self {
        Self {
            error,
            cost_micros: 0,
        }
    }
}

/// Core's side of a web task.
pub trait WebTasks: Send + Sync {
    /// Run the task, ending early once `stop` is set, as a job's pause does.
    /// A task stopped mid-round counts all that was left of its share, as one
    /// with no reply does (PERF-044, SEC-104).
    fn run(
        &self,
        plugin_id: &str,
        task: &WebTask,
        stop: &std::sync::atomic::AtomicBool,
    ) -> Result<WebTaskReply, WebTaskFailed>;
}
