//! The user's own tool servers (APP-32), reached over MCP. The user gives only
//! an address. The app is the caller, in a plugin's fixed steps, so a model
//! cannot call a tool or choose what it reads. The app does not install or
//! start a server.

use std::future::Future;
use std::time::Duration;

use rmcp::model::{CallToolRequestParams, JsonObject, Tool};
use rmcp::service::RunningService;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::{RoleClient, ServiceExt};
use rusqlite::params;
use serde::Serialize;
use serde_json::{json, Value};
use specta::Type;

use crate::ai::assistant::{address_host, check_address, is_encrypted, is_this_computer};
use crate::net::no_redirect_async_client;
use crate::{Core, CoreError};

/// How long a listing may take. A tool runs for longer.
const LIST_LIMIT: Duration = Duration::from_secs(10);
const CALL_LIMIT: Duration = Duration::from_secs(60);
/// How long a hang-up may take. Nothing waits on its answer (PERF-021).
const CANCEL_LIMIT: Duration = Duration::from_secs(2);
/// Most of a tool's reply taken from the server: the transport limit. A caller
/// cuts it again to what it sends the model, as a proposal does (CMT-063).
const MAX_RESULT_CHARS: usize = 16_000;
/// Longest event read from the server. A reply sent as plain JSON is held by
/// rmcp itself, to 16 MiB, or 64 KiB for an error (3.9.0, RUSTSEC-2026-0462).
const MAX_EVENT_BYTES: usize = 4 * 1024 * 1024;
const NOT_ANSWERING: &str = "Your tool did not answer. Check that it is running, then try again.";

/// The Tool server rows in Settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ToolServer {
    pub address: String,
    /// True when the server answered this check.
    pub answering: bool,
    /// Tools the app can call: each takes one piece of text.
    pub tools: Vec<String>,
    pub found: u32,
    /// False for plain http off this computer.
    pub encrypted: bool,
}

/// One tool on one server, for a plugin's fixed steps to call.
#[derive(Debug, Clone)]
pub(crate) struct ToolCall {
    pub(crate) address: String,
    pub(crate) tool: String,
}

type Session = RunningService<RoleClient, ()>;

/// Run one exchange with the server on a runtime of its own. Core is blocking.
fn on_runtime<T>(work: impl Future<Output = Result<T, String>>) -> Result<T, String> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|_| NOT_ANSWERING.to_owned())?;
    runtime.block_on(work)
}

/// Connect and say hello. Redirects are refused, so a reply cannot move the
/// request to another host.
async fn connect(address: &str, limit: Duration) -> Result<Session, String> {
    let client =
        no_redirect_async_client(address, limit).ok_or_else(|| NOT_ANSWERING.to_owned())?;
    let config =
        StreamableHttpClientTransportConfig::with_uri(address).max_sse_event_size(MAX_EVENT_BYTES);
    let transport = StreamableHttpClientTransport::with_client(client, config);
    match tokio::time::timeout(limit, ().serve(transport)).await {
        Ok(Ok(session)) => Ok(session),
        _ => Err(NOT_ANSWERING.to_owned()),
    }
}

/// Hang up, waiting at most `CANCEL_LIMIT` for a server that stalls (PERF-021).
async fn hang_up(session: Session) {
    let _ = tokio::time::timeout(CANCEL_LIMIT, session.cancel()).await;
}

/// The server's tools.
async fn list(session: &Session, limit: Duration) -> Result<Vec<Tool>, String> {
    match tokio::time::timeout(limit, session.list_all_tools()).await {
        Ok(Ok(tools)) => Ok(tools),
        _ => Err(NOT_ANSWERING.to_owned()),
    }
}

/// The one text argument of a tool. A tool needing anything else cannot be
/// called with a fixed piece of text, so it has none.
fn text_argument(schema: &JsonObject) -> Option<String> {
    let properties = schema.get("properties")?.as_object()?;
    let is_text = |name: &str| {
        properties
            .get(name)
            .and_then(|property| property.get("type"))
            .and_then(Value::as_str)
            == Some("string")
    };
    let required: Vec<&str> = schema
        .get("required")
        .and_then(Value::as_array)
        .map(|names| names.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    match required.as_slice() {
        [name] => is_text(name).then(|| (*name).to_owned()),
        [] => {
            let mut texts = properties.keys().filter(|name| is_text(name));
            match (texts.next(), texts.next()) {
                (Some(name), None) => Some(name.clone()),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Keep what a tool returned as plain text, up to the limit. Anything else it
/// returned, such as an image, is left out.
fn result_text(texts: impl Iterator<Item = String>) -> String {
    let joined = texts.collect::<Vec<_>>().join("\n\n");
    match joined.char_indices().nth(MAX_RESULT_CHARS) {
        Some((end, _)) => joined[..end].to_owned(),
        None => joined,
    }
}

impl ToolCall {
    /// Call the tool once with this text, and return what it gave back.
    pub(crate) fn run(&self, query: &str) -> Result<String, String> {
        on_runtime(async {
            let session = connect(&self.address, LIST_LIMIT).await?;
            let result = self.call(&session, query).await;
            hang_up(session).await;
            result
        })
    }

    /// Call the picked tool with the query, and return its text.
    async fn call(&self, session: &Session, query: &str) -> Result<String, String> {
        let gone = "Your tool is no longer on that server. Pick one in Settings.".to_owned();
        let tools = list(session, LIST_LIMIT).await?;
        let tool = tools
            .iter()
            .find(|tool| tool.name == self.tool)
            .ok_or(gone.clone())?;
        let argument = text_argument(&tool.input_schema).ok_or(gone)?;
        let Value::Object(arguments) = json!({ argument: query }) else {
            return Err(NOT_ANSWERING.to_owned());
        };
        let call = CallToolRequestParams::new(self.tool.clone()).with_arguments(arguments);
        let reply = tokio::time::timeout(CALL_LIMIT, session.call_tool(call)).await;
        let Ok(Ok(reply)) = reply else {
            return Err(NOT_ANSWERING.to_owned());
        };
        if reply.is_error == Some(true) {
            return Err("Your tool could not do that.".to_owned());
        }
        let text = result_text(
            reply
                .content
                .iter()
                .filter_map(|block| block.as_text().map(|text| text.text.clone())),
        );
        if text.trim().is_empty() {
            return Err("Your tool found nothing.".to_owned());
        }
        Ok(text)
    }
}

/// The tools the app can call on one server, and how many it has.
type Listing = (Vec<String>, u32);

/// Ask a server which tools the app can call, and how many it has.
async fn usable_tools(address: &str, limit: Duration) -> Result<Listing, String> {
    let session = connect(address, limit).await?;
    let tools = list(&session, limit).await;
    hang_up(session).await;
    let tools = tools?;
    let usable = tools
        .iter()
        .filter(|tool| text_argument(&tool.input_schema).is_some())
        .map(|tool| tool.name.to_string())
        .collect();
    Ok((usable, tools.len() as u32))
}

/// Ask every server at once, so Settings waits for the slowest, not for the
/// sum of them (PERF-021). Each answer is in its address's place, None for
/// one that did not answer.
fn list_all(addresses: &[String], limit: Duration) -> Vec<Option<Listing>> {
    let asked = on_runtime(async {
        let mut set = tokio::task::JoinSet::new();
        for (n, address) in addresses.iter().cloned().enumerate() {
            set.spawn(async move { (n, usable_tools(&address, limit).await.ok()) });
        }
        let mut found = vec![None; addresses.len()];
        while let Some(Ok((n, listing))) = set.join_next().await {
            found[n] = listing;
        }
        Ok(found)
    });
    asked.unwrap_or_else(|_| vec![None; addresses.len()])
}

impl Core {
    /// The tool server addresses kept in settings, in the order they were
    /// added, whether or not they answer now (CMT-064).
    pub(crate) fn saved_tool_servers(&self) -> Result<Vec<String>, CoreError> {
        let db = self.app_db()?;
        let mut stmt = db.prepare("SELECT address FROM tool_server ORDER BY rowid")?;
        let rows = stmt.query_map([], |row| row.get(0))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// The saved servers and what each offers now. With the assistant off this
    /// asks nothing.
    pub fn tool_servers(&self) -> Result<Vec<ToolServer>, CoreError> {
        self.tool_servers_with(None)
    }

    /// [`Self::tool_servers`], with one server's listing already in hand, so
    /// it is not asked twice (PERF-021).
    fn tool_servers_with(
        &self,
        known: Option<(&str, Listing)>,
    ) -> Result<Vec<ToolServer>, CoreError> {
        let on = self.assistant_settings()?.on;
        let saved = self.saved_tool_servers()?;
        let ask: Vec<String> = saved
            .iter()
            .filter(|address| on && check_address(address).is_ok())
            .filter(|address| known.as_ref().is_none_or(|(seen, _)| seen != address))
            .cloned()
            .collect();
        let mut answers: std::collections::HashMap<String, Listing> = ask
            .iter()
            .cloned()
            .zip(list_all(&ask, LIST_LIMIT))
            .filter_map(|(address, listing)| Some((address, listing?)))
            .collect();
        if let Some((address, listing)) = known.filter(|_| on) {
            answers.insert(address.to_owned(), listing);
        }
        Ok(saved
            .into_iter()
            .map(|address| {
                let listed = answers.remove(&address);
                let answering = listed.is_some();
                let (tools, found) = listed.unwrap_or_default();
                ToolServer {
                    encrypted: is_encrypted(&address)
                        || address_host(&address).is_some_and(|host| is_this_computer(&host)),
                    address,
                    answering,
                    tools,
                    found,
                }
            })
            .collect())
    }

    /// Connect to a server the user runs. It is saved only if it answers.
    pub fn connect_tool_server(&self, address: &str) -> Result<Vec<ToolServer>, CoreError> {
        let url = check_address(address)?;
        let listing =
            on_runtime(usable_tools(url.as_str(), LIST_LIMIT)).map_err(CoreError::Refused)?;
        if listing.0.is_empty() {
            return Err(CoreError::Refused(
                "That server has no tool that takes a piece of text.".into(),
            ));
        }
        self.app_db()?.execute(
            "INSERT OR IGNORE INTO tool_server (address) VALUES (?1)",
            params![url.as_str()],
        )?;
        self.tool_servers_with(Some((url.as_str(), listing)))
    }

    /// Forget a server, and any line that picked one of its tools. Nothing on
    /// the server changes.
    pub fn remove_tool_server(&self, address: &str) -> Result<(), CoreError> {
        let db = self.app_db()?;
        db.execute(
            "DELETE FROM tool_server WHERE address = ?1",
            params![address],
        )?;
        db.execute(
            "UPDATE plugin_tool_use SET server = NULL, tool = NULL WHERE server = ?1",
            params![address],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn schema(value: Value) -> JsonObject {
        value.as_object().unwrap().clone()
    }

    // PERF-021: servers that never answer are waited for together, so three
    // take about one limit, not three, and each still reads as not answering.
    #[test]
    fn servers_are_asked_at_once() {
        let limit = Duration::from_millis(300);
        let held: Vec<std::net::TcpListener> = (0..3)
            .map(|_| std::net::TcpListener::bind("127.0.0.1:0").unwrap())
            .collect();
        let addresses: Vec<String> = held
            .iter()
            .map(|l| format!("http://127.0.0.1:{}/mcp", l.local_addr().unwrap().port()))
            .collect();
        let at = std::time::Instant::now();
        let found = list_all(&addresses, limit);
        let took = at.elapsed();
        assert_eq!(found, vec![None, None, None]);
        assert!(took < limit * 2, "{took:?}");
    }

    #[test]
    fn a_tool_is_usable_with_one_text_argument() {
        let one = schema(json!({
            "properties": { "query": { "type": "string" }, "limit": { "type": "number" } },
            "required": ["query"],
        }));
        assert_eq!(text_argument(&one).as_deref(), Some("query"));
        let optional = schema(json!({ "properties": { "url": { "type": "string" } } }));
        assert_eq!(text_argument(&optional).as_deref(), Some("url"));
    }

    #[test]
    fn a_tool_that_needs_more_is_not_usable() {
        let two = schema(json!({
            "properties": { "a": { "type": "string" }, "b": { "type": "string" } },
            "required": ["a", "b"],
        }));
        assert_eq!(text_argument(&two), None);
        let number = schema(json!({
            "properties": { "n": { "type": "number" } },
            "required": ["n"],
        }));
        assert_eq!(text_argument(&number), None);
        assert_eq!(text_argument(&schema(json!({}))), None);
    }

    #[test]
    fn a_long_result_is_cut_on_a_character() {
        let long = "é".repeat(MAX_RESULT_CHARS + 5);
        assert_eq!(
            result_text([long].into_iter()).chars().count(),
            MAX_RESULT_CHARS
        );
    }
}
