//! The Messages API's request and reply, as plain data: what a web task sends,
//! and what core reads back. No network here, so every shape is tested alone.
//! The shapes were checked with one real call at 37a's start (architecture).

use serde::Deserialize;
use serde_json::{json, Value};

use freeorbit_plugin_api::WebTask;

use super::price::CHARS_PER_TOKEN;

/// The one model core uses (D-APP-069).
pub(crate) const MODEL: &str = "claude-sonnet-5-5";
/// The API version core pins.
pub(crate) const API_VERSION: &str = "2023-06-01";
/// The beta that turns on the server-side fallback for a refused request.
pub(crate) const FALLBACK_BETA: &str = "server-side-fallback-2026-07-01";
/// Room for the schema's reply and the tool steps between.
const MAX_TOKENS: u32 = 16_000;
/// How many searches or fetches a task may ask for at most, whatever it says.
pub(crate) const MAX_WEB_USES: u32 = 10;
/// The most of one page Claude takes in, in tokens, so a page's cost is known
/// before a round is sent (SEC-098). About 3,000 words, enough for a help
/// page, and four of them still leave a $0.10 cap room for one task.
pub(crate) const PAGE_TOKENS: u32 = 4_000;

/// How many characters `pages` full pages count as in an estimate.
pub(crate) fn page_chars(pages: u32) -> usize {
    pages as usize * PAGE_TOKENS as usize * CHARS_PER_TOKEN
}

/// The request body for one web task. The fixed system prompt is cached, and
/// the plugin's data goes as one marked block. The web tools are set by
/// `cap_web_tools`.
pub(crate) fn task_body(task: &WebTask, data: &str, schema: &Value) -> Value {
    let mut body = json!({
        "model": MODEL,
        "max_tokens": MAX_TOKENS,
        "fallbacks": "default",
        "system": [{ "type": "text", "text": task.system, "cache_control": { "type": "ephemeral" } }],
        "messages": [{ "role": "user", "content": data }],
        "output_config": { "format": { "type": "json_schema", "schema": schema } },
    });
    cap_web_tools(
        &mut body,
        task,
        task.max_searches.min(MAX_WEB_USES),
        task.max_fetches.min(MAX_WEB_USES),
    );
    body
}

/// Set the web tools for the uses left. A tool with none left is left out, and
/// page reading is offered only within the task's domains, never the whole
/// web (SEC-094), and each page is cut to `PAGE_TOKENS` (SEC-098). A paused
/// task's next round gets only what is left (SEC-095).
pub(crate) fn cap_web_tools(body: &mut Value, task: &WebTask, searches: u32, fetches: u32) {
    let mut tools = Vec::new();
    if searches > 0 {
        tools.push(
            json!({ "type": "web_search_20260209", "name": "web_search", "max_uses": searches }),
        );
    }
    if fetches > 0 && !task.fetch_domains.is_empty() {
        tools.push(json!({
            "type": "web_fetch_20260209",
            "name": "web_fetch",
            "max_uses": fetches,
            "allowed_domains": task.fetch_domains,
            "max_content_tokens": PAGE_TOKENS,
        }));
    }
    body["tools"] = json!(tools);
}

/// The fixed test message Connect sends: nothing the user asked, and no tools.
pub(crate) fn test_body() -> Value {
    json!({
        "model": MODEL,
        "max_tokens": 16,
        "messages": [{ "role": "user", "content": "Reply with the word OK." }],
    })
}

/// The token counts a reply carries. With server tools they are the sum of
/// every step in the reply. A count sent as null reads as zero (SEC-107).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
pub(crate) struct Usage {
    #[serde(default, deserialize_with = "zero_if_null")]
    pub(crate) input_tokens: u64,
    #[serde(default, deserialize_with = "zero_if_null")]
    pub(crate) cache_creation_input_tokens: u64,
    #[serde(default, deserialize_with = "zero_if_null")]
    pub(crate) cache_read_input_tokens: u64,
    #[serde(default, deserialize_with = "zero_if_null")]
    pub(crate) output_tokens: u64,
    #[serde(default, deserialize_with = "default_if_null")]
    pub(crate) server_tool_use: ServerToolUse,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
pub(crate) struct ServerToolUse {
    #[serde(default, deserialize_with = "zero_if_null")]
    pub(crate) web_search_requests: u64,
    #[serde(default, deserialize_with = "zero_if_null")]
    pub(crate) web_fetch_requests: u64,
}

fn zero_if_null<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<u64, D::Error> {
    Ok(Option::<u64>::deserialize(deserializer)?.unwrap_or(0))
}

fn default_if_null<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<ServerToolUse, D::Error> {
    Ok(Option::<ServerToolUse>::deserialize(deserializer)?.unwrap_or_default())
}

impl Usage {
    /// Two parts of one task, such as a reply and its continuation.
    pub(crate) fn add(self, more: Usage) -> Usage {
        Usage {
            input_tokens: self.input_tokens + more.input_tokens,
            cache_creation_input_tokens: self.cache_creation_input_tokens
                + more.cache_creation_input_tokens,
            cache_read_input_tokens: self.cache_read_input_tokens + more.cache_read_input_tokens,
            output_tokens: self.output_tokens + more.output_tokens,
            server_tool_use: ServerToolUse {
                web_search_requests: self.server_tool_use.web_search_requests
                    + more.server_tool_use.web_search_requests,
                web_fetch_requests: self.server_tool_use.web_fetch_requests
                    + more.server_tool_use.web_fetch_requests,
            },
        }
    }
}

/// What one reply says, read without trusting its shape.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Reply {
    /// The schema's JSON, the addresses fetched, and the model that answered.
    Done {
        json: String,
        fetched: Vec<String>,
        model: String,
    },
    /// The server paused a long tool turn; send its content back to go on.
    Paused { content: Value },
    /// Claude declined, in its own words.
    Refused(String),
    /// The reply ran out of room, or held no answer.
    Unfinished(String),
}

/// Read one reply body. Its usage is read apart, so a broken reply still counts.
pub(crate) fn read_reply(body: &Value) -> Reply {
    let content = body["content"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    match body["stop_reason"].as_str() {
        Some("pause_turn") => Reply::Paused {
            content: body["content"].clone(),
        },
        Some("refusal") => Reply::Refused(
            body["stop_details"]["explanation"]
                .as_str()
                .unwrap_or("Claude declined this request.")
                .to_owned(),
        ),
        Some("max_tokens") => Reply::Unfinished("Claude's reply was cut off.".into()),
        _ => match content
            .iter()
            .rev()
            .find(|block| block["type"] == "text")
            .and_then(|block| block["text"].as_str())
        {
            Some(text) => Reply::Done {
                json: text.to_owned(),
                fetched: fetched_addresses(content),
                model: body["model"].as_str().unwrap_or(MODEL).to_owned(),
            },
            None => Reply::Unfinished("Claude gave no answer.".into()),
        },
    }
}

/// The reply's usage, or none when it has none, it cannot be read, or it
/// gives neither token count, which would read as free (SEC-107).
pub(crate) fn read_usage(body: &Value) -> Option<Usage> {
    let usage = body.get("usage")?;
    let counted = |field: &str| usage.get(field).is_some_and(Value::is_u64);
    if !counted("input_tokens") && !counted("output_tokens") {
        return None;
    }
    serde_json::from_value(usage.clone()).ok()
}

/// Every address Claude read, in order, each once.
fn fetched_addresses(content: &[Value]) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for block in content {
        if block["type"] != "web_fetch_tool_result"
            || block["content"]["type"] != "web_fetch_result"
        {
            continue;
        }
        if let Some(url) = block["content"]["url"].as_str() {
            if !found.iter().any(|seen| seen == url) {
                found.push(url.to_owned());
            }
        }
    }
    found
}

/// What Claude said when it refused a request, from its error shape.
pub(crate) fn error_words(body: &Value) -> Option<String> {
    let error = &body["error"];
    let message = error["message"].as_str()?;
    Some(match error["type"].as_str() {
        Some(kind) => format!("{kind}: {message}"),
        None => message.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task() -> WebTask {
        WebTask {
            tool_use: "find-guides".into(),
            system: "Find the help page.".into(),
            data: "service: Example".into(),
            schema: r#"{"type":"object"}"#.into(),
            max_searches: 50,
            max_fetches: 2,
            fetch_domains: vec!["help.example.com".into()],
            max_cost_micros: std::num::NonZeroU64::MAX,
        }
    }

    // SEC-107: a count sent as null reads as zero; no usage at all is none.
    #[test]
    fn a_null_count_is_zero_and_no_usage_is_none() {
        let usage = read_usage(&json!({ "usage": {
            "input_tokens": 10, "output_tokens": null, "server_tool_use": null } }))
        .unwrap();
        assert_eq!((usage.input_tokens, usage.output_tokens), (10, 0));
        assert_eq!(usage.server_tool_use, ServerToolUse::default());
        assert_eq!(read_usage(&json!({ "content": [] })), None);
        assert_eq!(read_usage(&json!({ "usage": "none" })), None);
        assert_eq!(read_usage(&json!({ "usage": {} })), None);
        assert_eq!(
            read_usage(&json!({ "usage": { "input_tokens": null, "output_tokens": null } })),
            None
        );
    }

    #[test]
    fn a_task_caps_its_web_uses_and_keeps_fetch_to_its_domains() {
        let body = task_body(&task(), "<data>", &json!({"type": "object"}));
        assert_eq!(body["tools"][0]["max_uses"], MAX_WEB_USES);
        assert_eq!(body["tools"][1]["max_uses"], 2);
        assert_eq!(
            body["tools"][1]["allowed_domains"],
            json!(["help.example.com"])
        );
        assert_eq!(body["system"][0]["cache_control"]["type"], "ephemeral");
        assert_eq!(body["output_config"]["format"]["type"], "json_schema");
        assert_eq!(body["fallbacks"], "default");

        // SEC-094: with no domains, Claude gets no page reading at all.
        let mut open = task();
        open.fetch_domains.clear();
        let body = task_body(&open, "<data>", &json!({}));
        assert_eq!(body["tools"].as_array().unwrap().len(), 1);
        // SEC-095: a tool with no uses left is left out.
        let mut body = task_body(&task(), "<data>", &json!({}));
        cap_web_tools(&mut body, &task(), 0, 1);
        assert_eq!(
            body["tools"],
            json!([{ "type": "web_fetch_20260209", "name": "web_fetch", "max_uses": 1, "allowed_domains": ["help.example.com"], "max_content_tokens": PAGE_TOKENS }])
        );
    }

    // The shape the real call returned on 2026-11-16, cut to what core reads.
    fn real_shape() -> Value {
        json!({
            "model": "claude-sonnet-5-5",
            "stop_reason": "end_turn",
            "content": [
                { "type": "server_tool_use", "name": "code_execution", "input": {} },
                { "type": "web_search_tool_result", "content": [{ "url": "https://help.example.com/a" }] },
                { "type": "web_fetch_tool_result", "content": { "type": "web_fetch_result", "url": "https://help.example.com/a" } },
                { "type": "web_fetch_tool_result", "content": { "type": "web_fetch_tool_error", "error_code": "url_not_allowed" } },
                { "type": "web_fetch_tool_result", "content": { "type": "web_fetch_result", "url": "https://help.example.com/a" } },
                { "type": "code_execution_tool_result", "content": {} },
                { "type": "text", "text": "{\"guide_url\":\"https://help.example.com/a\"}" }
            ],
            "usage": {
                "input_tokens": 111, "cache_creation_input_tokens": 9364,
                "cache_read_input_tokens": 35517, "output_tokens": 854,
                "server_tool_use": { "web_search_requests": 1, "web_fetch_requests": 1 }
            }
        })
    }

    #[test]
    fn a_reply_gives_its_json_and_each_fetched_address_once() {
        let reply = read_reply(&real_shape());
        assert_eq!(
            reply,
            Reply::Done {
                json: r#"{"guide_url":"https://help.example.com/a"}"#.into(),
                fetched: vec!["https://help.example.com/a".into()],
                model: MODEL.into(),
            }
        );
        let usage = read_usage(&real_shape()).unwrap();
        assert_eq!(usage.server_tool_use.web_search_requests, 1);
        assert_eq!(usage.cache_read_input_tokens, 35517);
    }

    #[test]
    fn a_stop_reason_other_than_the_end_says_why() {
        let with = |stop: &str| json!({ "stop_reason": stop, "content": [], "stop_details": { "explanation": "Not this one." } });
        assert_eq!(
            read_reply(&with("refusal")),
            Reply::Refused("Not this one.".into())
        );
        assert!(matches!(
            read_reply(&with("pause_turn")),
            Reply::Paused { .. }
        ));
        assert!(matches!(
            read_reply(&with("max_tokens")),
            Reply::Unfinished(_)
        ));
        assert!(matches!(
            read_reply(&with("end_turn")),
            Reply::Unfinished(_)
        ));
    }

    #[test]
    fn an_error_reply_gives_its_type_and_message() {
        let body = json!({ "type": "error", "error": { "type": "authentication_error", "message": "invalid x-api-key" } });
        assert_eq!(
            error_words(&body).as_deref(),
            Some("authentication_error: invalid x-api-key")
        );
        assert_eq!(error_words(&json!({ "nothing": 1 })), None);
    }
}
