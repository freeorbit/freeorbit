//! The stand-in as Claude's Messages API (APP-44, 37a): a debug app sends
//! `api.anthropic.com` here through `FREEORBIT_CLAUDE_ADDRESS`. It answers in
//! the shape the real call of 2026-11-16 returned, with usage, and records
//! every body it is sent on stderr, never the key (R-APP-44).

use serde_json::{json, Value};

use super::script::{first, last_user_text, Script};

/// A key holding this is refused, with the key echoed back, so the app's
/// scrubbing shows (R-APP-04).
pub const REFUSED_KEY_MARK: &str = "wrong";

/// The value of one request header, by its lowercase name.
fn header<'a>(head: &'a str, name: &str) -> Option<&'a str> {
    head.lines().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        key.trim().eq_ignore_ascii_case(name).then(|| value.trim())
    })
}

/// The status and body for one `/v1/messages` request.
pub fn messages(script: &Script, head: &str, body: &str) -> (&'static str, String) {
    let key = header(head, "x-api-key").unwrap_or_default();
    let request: Value = serde_json::from_str(body).unwrap_or_default();
    eprintln!(
        "claude asked: {}",
        body.chars()
            .take(4000)
            .collect::<String>()
            .replace('\n', " / ")
    );
    if key.is_empty() || key.contains(REFUSED_KEY_MARK) {
        let error = json!({
            "type": "error",
            "error": { "type": "authentication_error", "message": format!("invalid x-api-key {key}") },
            "request_id": "req_stand_in",
        });
        return ("401 Unauthorized", error.to_string());
    }
    let tools = request["tools"].as_array().cloned().unwrap_or_default();
    let mut content = Vec::new();
    let mut searches = 0;
    if tools.iter().any(|tool| tool["name"] == "web_search") {
        searches = 1;
        content.push(json!({ "type": "server_tool_use", "name": "code_execution", "input": {} }));
        content.push(json!({ "type": "web_search_tool_result", "content": [] }));
    }
    let domain = tools
        .iter()
        .find(|tool| tool["name"] == "web_fetch")
        .and_then(|tool| tool["allowed_domains"][0].as_str());
    if let Some(domain) = domain {
        content.push(json!({
            "type": "web_fetch_tool_result",
            "content": { "type": "web_fetch_result", "url": format!("https://{domain}/help") },
        }));
    }
    if request["stream"] == true {
        let words = first(
            &script.answers,
            &last_user_text(&request),
            "The stand-in Claude has no answer scripted for this question.",
        );
        let delta = json!({ "type": "content_block_delta", "delta": { "type": "text_delta", "text": words } });
        let start = json!({ "type": "message_start", "message": { "usage": { "input_tokens": 100, "output_tokens": 1 } } });
        let end = json!({ "type": "message_delta", "delta": { "stop_reason": "end_turn" }, "usage": { "output_tokens": 50 } });
        return ("200 OK", format!("data: {start}\n\ndata: {delta}\n\ndata: {end}\n\ndata: {{\"type\":\"message_stop\"}}\n\n"));
    }
    let text = match tools.is_empty() {
        true => "OK",
        false => first(&script.answers, &last_user_text(&request), "{}"),
    };
    content.push(json!({ "type": "text", "text": text }));
    let reply = json!({
        "model": request["model"],
        "stop_reason": "end_turn",
        "content": content,
        "usage": {
            "input_tokens": 100, "cache_creation_input_tokens": 0, "cache_read_input_tokens": 0,
            "output_tokens": 50, "server_tool_use": { "web_search_requests": searches },
        },
    });
    ("200 OK", reply.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refused_key_is_echoed_and_a_task_gets_its_tools_shape() {
        let script = Script::default();
        let head = "POST /v1/messages HTTP/1.1\r\nx-api-key: APPCANARY-wrong-0001";
        let (status, body) = messages(&script, head, "{}");
        assert_eq!(status, "401 Unauthorized");
        assert!(body.contains("APPCANARY-wrong-0001"));

        let task = json!({
            "model": "claude-sonnet-5-5",
            "messages": [{ "role": "user", "content": "data" }],
            "tools": [{ "name": "web_search" }, { "name": "web_fetch", "allowed_domains": ["help.example.test"] }],
        });
        let (status, body) = messages(&script, "x-api-key: APPCANARY-key-0003", &task.to_string());
        assert_eq!(status, "200 OK");
        let reply: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(reply["usage"]["server_tool_use"]["web_search_requests"], 1);
        assert_eq!(
            reply["content"][2]["content"]["url"],
            "https://help.example.test/help"
        );
    }
}
