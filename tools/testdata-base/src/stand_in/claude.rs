//! The stand-in as Claude's Messages API (APP-44, 37a): a debug app sends
//! `api.anthropic.com` here through `FREEORBIT_CLAUDE_ADDRESS`. It answers in
//! the shape the real call of 2026-11-16 returned, with usage, and records
//! every body it is sent on stderr, never the key (R-APP-44). The app reaches
//! it at `/paced`, where a guide reply takes as long as a real search; tests
//! reach it at the root, where replies come at once (37h).

use std::time::Duration;

use serde_json::{json, Value};

use super::script::{first, last_user_text, Script};

/// A key holding this is refused, with the key echoed back, so the app's
/// scrubbing shows (R-APP-04).
pub const REFUSED_KEY_MARK: &str = "wrong";
/// A key holding this is refused for no credit, as Anthropic says it with a
/// 400, with the key echoed back (GM-37.6).
pub const NO_CREDIT_KEY_MARK: &str = "nofunds";

/// The Guides tab's request, from the data block its system prompt carries.
fn guides_request(request: &Value) -> Option<Value> {
    let system = request["system"][0]["text"].as_str()?;
    if !system.starts_with("# Find one service's guide") {
        return None;
    }
    let text = last_user_text(request);
    let start = text.find('{')?;
    serde_json::from_str(&text[start..]).ok()
}

/// Suggest categories' request (GM-42), from the data block its system
/// prompt carries.
fn suggest_request(request: &Value) -> Option<Value> {
    let system = request["system"][0]["text"].as_str()?;
    if !system.starts_with("# Suggest a category for each service") {
        return None;
    }
    let text = last_user_text(request);
    let start = text.find('{')?;
    serde_json::from_str(&text[start..]).ok()
}

/// A key holding this fails its whole request as overloaded (DS-GM-24's
/// `claude-suggest-fail`).
pub const SUGGEST_FAIL_MARK: &str = "overloaded";

/// DS-GM-24's `claude-suggest-mixed`: each service sent gets a category from
/// its name, newsletters with no account; the third gets a category not in
/// the set, every fourth an odd account answer, and one answer names a
/// service that was not sent.
fn suggest_reply(request: &Value) -> Option<Value> {
    let asked = suggest_request(request)?;
    let services = asked["services"].as_array()?;
    let mut answers: Vec<Value> = services
        .iter()
        .enumerate()
        .map(|(n, service)| {
            let key = service["key"].as_str().unwrap_or_default();
            let name = service["name"].as_str().unwrap_or_default().to_lowercase();
            let has = |words: &[&str]| words.iter().any(|w| name.contains(w) || key.contains(w));
            let category = if n == 2 {
                "Insurance"
            } else if has(&["health", "clinic", "dental", "pharm"]) {
                "health"
            } else if has(&[
                "bank", "saving", "ledger", "insur", "fund", "letting", "pay",
            ]) {
                "finance"
            } else if has(&["gov", "permit", "council"]) {
                "government"
            } else if has(&["news", "digest", "weekly", "gazette", "chorus"]) {
                "newsletters"
            } else if has(&["tune", "stream", "box"]) {
                "subscriptions"
            } else {
                "social"
            };
            let account = match (n % 4 == 3, category) {
                (true, _) => "maybe",
                (false, "newsletters") => "no",
                _ => "yes",
            };
            json!({ "key": key, "category": category, "account": account })
        })
        .collect();
    answers.push(json!({ "key": "github.com", "category": "work", "account": "yes" }));
    Some(json!({ "services": answers }))
}

/// DS-GM-40's GT22: a service whose pages leave Change email out.
pub const CHANGE_EMAIL_GAP: &str = "dune-anchor.test";

/// A Guides reply built from the request, and the pages it says were read.
/// Most services get a guide on their own domain (DS-GM-40's GT1); a few
/// domains stand for the roles that must not be kept (GT3, GT11).
fn guide_reply(request: &Value) -> Option<(Vec<String>, Value)> {
    let asked = guides_request(request)?;
    let name = asked["service"].as_str().unwrap_or("the service");
    let domain = asked["domains"][0].as_str().unwrap_or("example.test");
    let tasks: Vec<&str> = asked["tasks"]
        .as_array()
        .map(|t| t.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let page = format!("https://help.{domain}/email");
    // GT3: help only on another site. GT11: a link not https, or a source not read.
    let (source, link, read) = match domain {
        "harbour-clinic.test" => (
            "https://help-desk.example/harbour".to_owned(),
            page.clone(),
            vec!["https://help-desk.example/harbour".to_owned()],
        ),
        "corner-shop.test" => (
            page.clone(),
            format!("http://{domain}/account"),
            vec![page.clone()],
        ),
        "odd-sender.test" => (
            format!("https://{domain}/unread"),
            page.clone(),
            vec![page.clone()],
        ),
        _ => (page.clone(), page.clone(), vec![page.clone()]),
    };
    // GT22: pages that cover Other emails and say nothing on changing email,
    // so Change email comes back as a gap (GM-37.20).
    let gap = domain == CHANGE_EMAIL_GAP;
    let change = tasks.contains(&"change-email") && !gap;
    let sections = match change {
        true => json!([{ "heading": "Change your email", "text": "",
            "steps": [format!("Sign in to {name} and open Settings."), "Choose Email, enter the new address, and confirm it."],
            "links": [{ "label": "Settings", "address": link }] }]),
        false => json!([]),
    };
    let other: Vec<Value> = tasks.iter().filter(|t| **t != "change-email").map(|task| json!({
        "task": task, "coverage": "covered",
        "sections": [{ "heading": "Other addresses", "text": format!("Alert and billing addresses are under Settings at {name}."), "steps": [], "links": [] }],
        "sources": [{ "label": "Help", "address": page }],
    })).collect();
    // A check (GM-39): a guide this stand-in wrote, headed "Change your email"
    // or "Other addresses", has new steps; any other, such as ours, still matches.
    let matches: Vec<String> = asked["check"]
        .as_array()
        .map(|checked| {
            checked
                .iter()
                .filter(|c| {
                    let heading = c["sections"][0]["heading"].as_str().unwrap_or_default();
                    heading != "Change your email" && heading != "Other addresses"
                })
                .filter_map(|c| c["task"].as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    let sections = match matches.iter().any(|t| t == "change-email") {
        true => json!([]),
        false => sections,
    };
    let other: Vec<Value> = other
        .into_iter()
        .map(|mut task| {
            if matches
                .iter()
                .any(|t| Some(t.as_str()) == task["task"].as_str())
            {
                task["sections"] = json!([]);
            }
            task
        })
        .collect();
    // Tasks the user added (GM-36.4), answered by the names the request gave.
    let own: Vec<Value> = asked["own_tasks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(|name| json!({
            "name": name, "coverage": "covered",
            "sections": [{ "heading": name, "text": "",
                "steps": [format!("Sign in to {}.", asked["service"].as_str().unwrap_or("the service")), "Open Settings and follow the page."],
                "links": [] }],
            "sources": [{ "label": "Help", "address": page }],
        }))
        .collect();
    let reply = json!({
        "sections": sections,
        "sources": if change { json!([{ "label": "Email help", "address": source }]) } else { json!([]) },
        "sign_in_email": if gap { "not-in-sources" } else { "covered" },
        "notes": if gap { "The help pages do not say how to change the email." } else { "" },
        "help": "", "other_tasks": other,
        "still_matches": matches, "own_tasks": own,
    });
    Some((read, reply))
}

/// The value of one request header, by its lowercase name.
fn header<'a>(head: &'a str, name: &str) -> Option<&'a str> {
    head.lines().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        key.trim().eq_ignore_ascii_case(name).then(|| value.trim())
    })
}

/// How long a real search takes. The app's `/paced` address holds a guide
/// reply this long, so a screen can catch a run in flight (gm-guides-run);
/// tests get it at once (37h).
pub const GUIDE_PACE: Duration = Duration::from_millis(1500);

/// A task name a test gives a service so its guide request is held for
/// [`HOLD`], at either address, and a pause can catch it in flight (TEST-054).
pub const HELD_TASK: &str = "Held for the pause test";
pub const HOLD: Duration = Duration::from_secs(5);

/// The status and body for one `/v1/messages` request, and how long the
/// `/paced` address holds it: [`GUIDE_PACE`] for a guide reply, else none.
pub fn messages(script: &Script, head: &str, body: &str) -> (&'static str, String, Duration) {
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
        return ("401 Unauthorized", error.to_string(), Duration::ZERO);
    }
    // Connect's test message passes, so a state can hold the key; a task is
    // refused, as a balance spent since would be.
    if key.contains(NO_CREDIT_KEY_MARK) && request["tools"].is_array() {
        let error = json!({
            "type": "error",
            "error": { "type": "invalid_request_error", "message": format!("Your credit balance is too low to access the Claude API. Key {key}") },
            "request_id": "req_stand_in",
        });
        return ("400 Bad Request", error.to_string(), Duration::ZERO);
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
        return ("200 OK", format!("data: {start}\n\ndata: {delta}\n\ndata: {end}\n\ndata: {{\"type\":\"message_stop\"}}\n\n"), Duration::ZERO);
    }
    if let Some(reply) = suggest_reply(&request) {
        if body.contains(SUGGEST_FAIL_MARK) {
            let error = json!({
                "type": "error",
                "error": { "type": "overloaded_error", "message": "Overloaded" },
                "request_id": "req_stand_in",
            });
            return ("529 Overloaded", error.to_string(), Duration::ZERO);
        }
        content.push(json!({ "type": "text", "text": reply.to_string() }));
        let reply = json!({
            "model": request["model"],
            "stop_reason": "end_turn",
            "content": content,
            "usage": {
                "input_tokens": 1200, "cache_creation_input_tokens": 0, "cache_read_input_tokens": 0,
                "output_tokens": 600, "server_tool_use": { "web_search_requests": 0 },
            },
        });
        return ("200 OK", reply.to_string(), Duration::ZERO);
    }
    let guide = guide_reply(&request);
    let pace = if guide.is_some() {
        GUIDE_PACE
    } else {
        Duration::ZERO
    };
    if let Some((read, _)) = &guide {
        content.retain(|block| block["type"] != "web_fetch_tool_result");
        content.extend(read.iter().map(|url| {
            json!({
                "type": "web_fetch_tool_result",
                "content": { "type": "web_fetch_result", "url": url },
            })
        }));
    }
    let text = match (&guide, tools.is_empty()) {
        (Some((_, reply)), _) => reply.to_string(),
        (None, true) => "OK".to_owned(),
        (None, false) => first(&script.answers, &last_user_text(&request), "{}").to_owned(),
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
    ("200 OK", reply.to_string(), pace)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refused_key_is_echoed_and_a_task_gets_its_tools_shape() {
        let script = Script::default();
        let head = "POST /v1/messages HTTP/1.1\r\nx-api-key: APPCANARY-wrong-0001";
        let (status, body, _) = messages(&script, head, "{}");
        assert_eq!(status, "401 Unauthorized");
        assert!(body.contains("APPCANARY-wrong-0001"));

        let task = json!({
            "model": "claude-sonnet-5-5",
            "messages": [{ "role": "user", "content": "data" }],
            "tools": [{ "name": "web_search" }, { "name": "web_fetch", "allowed_domains": ["help.example.test"] }],
        });
        let (status, body, pace) =
            messages(&script, "x-api-key: APPCANARY-key-0003", &task.to_string());
        assert_eq!(status, "200 OK");
        assert_eq!(pace, Duration::ZERO, "only a guide reply is paced");
        let reply: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(reply["usage"]["server_tool_use"]["web_search_requests"], 1);
        assert_eq!(
            reply["content"][2]["content"]["url"],
            "https://help.example.test/help"
        );
    }

    // 37h: a guide reply is held for `GUIDE_PACE` at `/paced` only, where the
    // app sends, so a screen catches a run in flight (gm-guides-run); tests at
    // the root get it at once. Checked by value, so the test never sleeps.
    #[test]
    fn a_guide_reply_carries_its_pace() {
        let guide = json!({
            "system": [{ "type": "text", "text": "# Find one service's guide" }],
            "messages": [{ "role": "user", "content": "{\"service\": \"Northbank\", \"domains\": [\"northbank.test\"], \"category\": \"Finance\", \"tasks\": [\"change-email\"]}" }],
            "tools": [{ "name": "web_search" }],
        });
        let (status, _, pace) = messages(
            &Script::default(),
            "x-api-key: APPCANARY-key-0004",
            &guide.to_string(),
        );
        assert_eq!(status, "200 OK");
        assert_eq!(pace, GUIDE_PACE);
    }
}
