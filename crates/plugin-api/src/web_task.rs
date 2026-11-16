//! A plugin's fixed request to Claude with its web tools (APP-44, D-APP-041,
//! D-APP-042). The plugin gives what is fixed and its data; core holds the key,
//! adds the tools within these limits, and returns what Claude said. A plugin
//! never sees the key, and nothing it gets back is stored by core.

use crate::error::PluginError;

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

/// Core's side of a web task.
pub trait WebTasks: Send + Sync {
    fn run(&self, plugin_id: &str, task: &WebTask) -> Result<WebTaskReply, PluginError>;
}

/// For a context with no Claude, such as a test: every task is refused.
pub struct NoWebTasks;

impl WebTasks for NoWebTasks {
    fn run(&self, _plugin_id: &str, _task: &WebTask) -> Result<WebTaskReply, PluginError> {
        Err(PluginError::Other(
            "Claude is not connected. Connect it in Settings.".into(),
        ))
    }
}
