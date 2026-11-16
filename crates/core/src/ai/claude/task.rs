//! A plugin's web task (D-APP-041, D-APP-042): core checks the plugin's tool
//! line, adds Claude's web tools within the task's limits, asks for its schema,
//! and counts what it cost. It retries nothing that costs money, and keeps no
//! part of the reply.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use freeorbit_plugin_api::{
    PluginError, SecretStore, ToolKind, ToolUse, WebTask, WebTaskReply, WebTasks,
};
use rusqlite::Connection;
use serde_json::{json, Value};

use super::client::{send, Failure};
use super::messages::{
    cap_web_tools, read_reply, read_usage, task_body, Reply, Usage, MAX_WEB_USES,
};
use super::price::{cost_micros, estimate_micros};
use super::spend::SpendLog;
use super::{saved_key, CONFIRMED};
use crate::ai::marked::marked_data;
use crate::ai::tool_uses::{saved_use, ToolPermission};
use crate::app::settings;

/// At most this many tasks run at once for one plugin.
const MAX_RUNNING: u32 = 3;
/// A paused tool turn is sent back at most this many times.
const MAX_ROUNDS: usize = 4;
const TASK_LIMIT: Duration = Duration::from_secs(300);
/// The reply room a task asks for, for an estimate.
const MAX_TOKENS: u32 = 16_000;

/// Core's side of every plugin's web tasks. Made once, and shared by core and
/// the job thread.
pub struct ClaudeTasks {
    app_db: Arc<Mutex<Connection>>,
    secrets: Arc<dyn SecretStore>,
    /// Each plugin's tool lines for Claude's web tools, from its manifest.
    lines: HashMap<String, Vec<String>>,
    running: Mutex<HashMap<String, u32>>,
    /// Tool lines on Ask each time that the user just said yes to, once each.
    asked: Mutex<HashSet<(String, String)>>,
}

/// Frees a plugin's place among its running tasks when a task ends.
struct Running<'a> {
    tasks: &'a ClaudeTasks,
    plugin_id: String,
}

impl Drop for Running<'_> {
    fn drop(&mut self) {
        if let Ok(mut running) = self.tasks.running.lock() {
            if let Some(count) = running.get_mut(&self.plugin_id) {
                *count = count.saturating_sub(1);
            }
        }
    }
}

fn refused(text: &str) -> PluginError {
    PluginError::Other(text.to_owned())
}

impl ClaudeTasks {
    /// `manifests` is each plugin's id and tool lines.
    pub fn new(
        app_db: Arc<Mutex<Connection>>,
        secrets: Arc<dyn SecretStore>,
        manifests: impl IntoIterator<Item = (String, Vec<ToolUse>)>,
    ) -> Self {
        let lines = manifests
            .into_iter()
            .map(|(id, uses)| {
                let claude = uses
                    .into_iter()
                    .filter(|line| line.kind == ToolKind::ClaudeWeb)
                    .map(|line| line.id)
                    .collect();
                (id, claude)
            })
            .collect();
        Self {
            app_db,
            secrets,
            lines,
            running: Mutex::new(HashMap::new()),
            asked: Mutex::new(HashSet::new()),
        }
    }

    /// The user said yes on Ask each time: the next task on this line may run.
    pub(crate) fn allow_once(&self, plugin_id: &str, line: &str) {
        if let Ok(mut asked) = self.asked.lock() {
            asked.insert((plugin_id.to_owned(), line.to_owned()));
        }
    }

    /// Whether the plugin's line lets this task run now.
    fn line_allows(&self, plugin_id: &str, line: &str) -> Result<(), PluginError> {
        let declared = self
            .lines
            .get(plugin_id)
            .is_some_and(|lines| lines.iter().any(|l| l == line));
        if !declared {
            return Err(refused("This plugin does not list Claude's web search."));
        }
        let db = self.app_db.lock().map_err(|_| PluginError::StorageLock)?;
        let (permission, _) =
            saved_use(&db, plugin_id, line).map_err(|err| refused(&err.to_string()))?;
        drop(db);
        match permission {
            ToolPermission::Allow => Ok(()),
            ToolPermission::Off => Err(refused(
                "Claude's web search is Off for this plugin. Change it on its page in the Catalog.",
            )),
            ToolPermission::Ask => {
                let mut asked = self.asked.lock().map_err(|_| PluginError::StorageLock)?;
                match asked.remove(&(plugin_id.to_owned(), line.to_owned())) {
                    true => Ok(()),
                    false => Err(refused("Say yes to Claude's web search first.")),
                }
            }
        }
    }

    /// The saved key, once the user has confirmed Claude.
    fn key(&self) -> Result<String, PluginError> {
        let not_connected = || refused("Claude is not connected. Connect it in Settings.");
        let db = self.app_db.lock().map_err(|_| PluginError::StorageLock)?;
        let confirmed =
            settings::get_flag(&db, CONFIRMED).map_err(|err| refused(&err.to_string()))?;
        drop(db);
        if !confirmed {
            return Err(not_connected());
        }
        saved_key(self.secrets.as_ref())
            .map_err(|_| refused("The system keychain could not be reached."))?
            .ok_or_else(not_connected)
    }

    /// Take a place among the plugin's running tasks, or refuse.
    fn start(&self, plugin_id: &str) -> Result<Running<'_>, PluginError> {
        let mut running = self.running.lock().map_err(|_| PluginError::StorageLock)?;
        let count = running.entry(plugin_id.to_owned()).or_default();
        if *count >= MAX_RUNNING {
            return Err(refused(
                "Three Claude tasks are already running. Try again when one ends.",
            ));
        }
        *count += 1;
        Ok(Running {
            tasks: self,
            plugin_id: plugin_id.to_owned(),
        })
    }

    /// Where this app's Claude spend is counted, for chat too.
    pub(crate) fn spend(&self) -> SpendLog {
        SpendLog(self.app_db.clone())
    }

    fn count(&self, micros: u64, estimated: bool) {
        self.spend().count(micros, estimated);
    }
}

impl WebTasks for ClaudeTasks {
    fn run(&self, plugin_id: &str, task: &WebTask) -> Result<WebTaskReply, PluginError> {
        self.line_allows(plugin_id, &task.tool_use)?;
        let key = self.key()?;
        let _running = self.start(plugin_id)?;
        let schema: Value = serde_json::from_str(&task.schema)
            .map_err(|_| refused("The plugin's reply shape could not be read."))?;
        let mut body = task_body(task, &marked_data(&task.data), &schema);
        let mut usage = Usage::default();
        for _ in 0..MAX_ROUNDS {
            let reply = match send(&key, &body, true, TASK_LIMIT) {
                Ok(reply) => reply,
                Err(Failure::NoReply) => {
                    let sent = body.to_string().chars().count();
                    self.count(estimate_micros(sent, task.max_searches, MAX_TOKENS), true);
                    return Err(refused("Claude did not answer. Try again later."));
                }
                Err(Failure::Said { words, .. }) => {
                    return Err(PluginError::Other(format!("Claude said: {words}")));
                }
            };
            let round = read_usage(&reply).unwrap_or_default();
            self.count(cost_micros(&round), false);
            usage = usage.add(round);
            match read_reply(&reply) {
                Reply::Done {
                    json,
                    fetched,
                    model,
                } => {
                    return Ok(WebTaskReply {
                        reply: json,
                        fetched,
                        model,
                        searches: usage.server_tool_use.web_search_requests,
                        cost_micros: cost_micros(&usage),
                    })
                }
                Reply::Paused { content } => {
                    // The task's caps hold across rounds, not per round (SEC-095).
                    let left = |cap: u32, used: u64| {
                        u32::try_from(u64::from(cap.min(MAX_WEB_USES)).saturating_sub(used))
                            .unwrap_or(0)
                    };
                    let used = usage.server_tool_use;
                    let searches = left(task.max_searches, used.web_search_requests);
                    let fetches = left(task.max_fetches, used.web_fetch_requests);
                    cap_web_tools(&mut body, task, searches, fetches);
                    let Some(messages) = body["messages"].as_array_mut() else {
                        return Err(refused("Claude's task could not go on."));
                    };
                    messages.push(json!({ "role": "assistant", "content": content }));
                }
                Reply::Refused(words) => {
                    return Err(PluginError::Other(format!("Claude said: {words}")))
                }
                Reply::Unfinished(why) => return Err(PluginError::Other(why)),
            }
        }
        Err(refused(
            "Claude's task took too many steps. Try again with fewer services.",
        ))
    }
}
