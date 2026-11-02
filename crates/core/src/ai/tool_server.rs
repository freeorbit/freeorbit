//! The user's own tool server (APP-32), reached over MCP. The user sets its
//! address, one of its tools, and the text to send. The app is the caller, once
//! for each button press, so a model cannot call a tool or choose what it
//! reads. The app does not install or start the server.

use std::future::Future;
use std::time::Duration;

use rmcp::model::{CallToolRequestParams, JsonObject, Tool};
use rmcp::service::RunningService;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::{RoleClient, ServiceExt};
use serde::Serialize;
use serde_json::{json, Value};
use specta::Type;

use crate::ai::assistant::{address_host, check_address, is_encrypted, is_this_computer};
use crate::net::no_redirect_async_client;
use crate::{settings, Core, CoreError};

pub const DEFAULT_TOOL_TEXT: &str = "How to change the email address on {service}";
const SERVICE_MARK: &str = "{service}";
const MAX_TOOL_TEXT_CHARS: usize = 500;
/// How long a listing may take. A tool runs for longer.
const LIST_LIMIT: Duration = Duration::from_secs(10);
const CALL_LIMIT: Duration = Duration::from_secs(60);
/// Most of a tool's reply sent to the model, so one page still fits with the
/// instructions in a small model's context.
const MAX_RESULT_CHARS: usize = 16_000;
/// Longest event read from the server. rmcp has no limit for a reply sent as
/// plain JSON, so only `CALL_LIMIT` and `LIST_LIMIT` bound one of those.
const MAX_EVENT_BYTES: usize = 4 * 1024 * 1024;
const NOT_ANSWERING: &str = "Your tool did not answer. Check that it is running, then try again.";

/// The Tool server rows in Settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ToolServer {
    pub address: Option<String>,
    /// True when the server answered this check.
    pub answering: bool,
    /// Tools the app can call: each takes one piece of text.
    pub tools: Vec<String>,
    pub found: u32,
    pub tool: Option<String>,
    pub text: String,
    /// False for plain http off this computer.
    pub encrypted: bool,
}

/// One call to make, with what the user set.
#[derive(Debug, Clone)]
pub(crate) struct ToolCall {
    pub(crate) address: String,
    pub(crate) tool: String,
    text: String,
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
async fn connect(address: &str) -> Result<Session, String> {
    let client =
        no_redirect_async_client(address, LIST_LIMIT).ok_or_else(|| NOT_ANSWERING.to_owned())?;
    let config =
        StreamableHttpClientTransportConfig::with_uri(address).max_sse_event_size(MAX_EVENT_BYTES);
    let transport = StreamableHttpClientTransport::with_client(client, config);
    match tokio::time::timeout(LIST_LIMIT, ().serve(transport)).await {
        Ok(Ok(session)) => Ok(session),
        _ => Err(NOT_ANSWERING.to_owned()),
    }
}

/// The server's tools.
async fn list(session: &Session) -> Result<Vec<Tool>, String> {
    match tokio::time::timeout(LIST_LIMIT, session.list_all_tools()).await {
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
    /// Call the tool once with the service's name, and return its text.
    pub(crate) fn run(&self, service: &str) -> Result<String, String> {
        let query = self.text.replace(SERVICE_MARK, service);
        on_runtime(async {
            let session = connect(&self.address).await?;
            let result = self.call(&session, &query).await;
            let _ = session.cancel().await;
            result
        })
    }

    /// Call the picked tool with the query, and return its text.
    async fn call(&self, session: &Session, query: &str) -> Result<String, String> {
        let gone = "Your tool is no longer on that server. Pick one in Settings.".to_owned();
        let tools = list(session).await?;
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

/// Ask a server which tools the app can call, and how many it has.
fn usable_tools(address: &str) -> Result<(Vec<String>, u32), String> {
    on_runtime(async {
        let session = connect(address).await?;
        let tools = list(&session).await;
        let _ = session.cancel().await;
        let tools = tools?;
        let usable = tools
            .iter()
            .filter(|tool| text_argument(&tool.input_schema).is_some())
            .map(|tool| tool.name.to_string())
            .collect();
        Ok((usable, tools.len() as u32))
    })
}

impl Core {
    /// The saved tool server. With the assistant off this asks nothing.
    pub fn tool_server(&self) -> Result<ToolServer, CoreError> {
        let on = self.assistant_settings()?.on;
        let db = self.app_db()?;
        let address = settings::get(&db, settings::TOOL_ADDRESS)?;
        let tool = settings::get(&db, settings::TOOL_NAME)?;
        let text = settings::get(&db, settings::TOOL_TEXT)?
            .unwrap_or_else(|| DEFAULT_TOOL_TEXT.to_owned());
        drop(db);
        let listed = address
            .as_deref()
            .filter(|address| on && check_address(address).is_ok())
            .and_then(|address| usable_tools(address).ok());
        let answering = listed.is_some();
        let (tools, found) = listed.unwrap_or_default();
        Ok(ToolServer {
            encrypted: address.as_deref().is_none_or(|address| {
                is_encrypted(address)
                    || address_host(address).is_some_and(|host| is_this_computer(&host))
            }),
            address,
            answering,
            tools,
            found,
            tool,
            text,
        })
    }

    /// Connect to a server the user runs. It is saved only if it answers, with
    /// the first tool the app can call picked for them.
    pub fn connect_tool_server(&self, address: &str) -> Result<ToolServer, CoreError> {
        let url = check_address(address)?;
        let (tools, _) = usable_tools(url.as_str()).map_err(CoreError::Refused)?;
        let Some(first) = tools.first() else {
            return Err(CoreError::Refused(
                "That server has no tool that takes a piece of text.".into(),
            ));
        };
        let db = self.app_db()?;
        settings::set(&db, settings::TOOL_ADDRESS, url.as_str())?;
        settings::set(&db, settings::TOOL_NAME, first)?;
        drop(db);
        self.tool_server()
    }

    /// Pick the tool and the text to send.
    pub fn set_tool_choice(&self, tool: &str, text: &str) -> Result<ToolServer, CoreError> {
        let text = text.trim();
        if !text.contains(SERVICE_MARK) {
            return Err(CoreError::Refused(
                "Keep {service} in the text, so the tool knows what to look for.".into(),
            ));
        }
        if text.chars().count() > MAX_TOOL_TEXT_CHARS {
            return Err(CoreError::Refused("That text is too long.".into()));
        }
        let db = self.app_db()?;
        settings::set(&db, settings::TOOL_NAME, tool)?;
        settings::set(&db, settings::TOOL_TEXT, text)?;
        drop(db);
        self.tool_server()
    }

    /// Forget the server. Nothing on it changes.
    pub fn remove_tool_server(&self) -> Result<(), CoreError> {
        let db = self.app_db()?;
        settings::clear(&db, settings::TOOL_ADDRESS)?;
        settings::clear(&db, settings::TOOL_NAME)
    }

    /// The call a button makes, when a tool is connected.
    pub(crate) fn tool_call(&self) -> Result<Option<ToolCall>, CoreError> {
        let db = self.app_db()?;
        let address = settings::get(&db, settings::TOOL_ADDRESS)?;
        let tool = settings::get(&db, settings::TOOL_NAME)?;
        let text = settings::get(&db, settings::TOOL_TEXT)?
            .unwrap_or_else(|| DEFAULT_TOOL_TEXT.to_owned());
        if let Some(address) = &address {
            check_address(address)?;
        }
        Ok(address.zip(tool).map(|(address, tool)| ToolCall {
            address,
            tool,
            text,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn schema(value: Value) -> JsonObject {
        value.as_object().unwrap().clone()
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
