//! Claude as the model in the assistant panel (APP-44), with no tools: the
//! conversation as the Messages API takes it, and its streamed reply. Each
//! reply's cost goes to the spend record.

use std::io::{BufRead, BufReader};

use serde_json::{json, Value};

use super::client::{post, Failure};
use super::messages::{Usage, MODEL};
use super::price::{cost_micros, estimate_micros};
use super::spend::SpendLog;
use crate::ai::stream::{read_data_lines, MAX_REPLY_BYTES, REPLY_LIMIT, STOPPED};

/// Room for one chat reply.
const MAX_TOKENS: u32 = 4_096;

/// The chat body: the system lines, the plugin's instructions and the topic's
/// marked data, become Claude's system text; the rest stay in order.
pub(crate) fn chat_body(messages: &[Value]) -> Value {
    let mut system = Vec::new();
    let mut turns = Vec::new();
    for message in messages {
        let text = message["content"].as_str().unwrap_or_default();
        match message["role"].as_str() {
            Some("system") => system.push(text.to_owned()),
            Some(role @ ("user" | "assistant")) if !text.is_empty() => {
                turns.push(json!({ "role": role, "content": text }));
            }
            _ => {}
        }
    }
    let mut body = json!({
        "model": MODEL,
        "max_tokens": MAX_TOKENS,
        "stream": true,
        "messages": turns,
    });
    if !system.is_empty() {
        body["system"] = json!(system.join("\n\n"));
    }
    body
}

/// What a stream said, apart from its words.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct StreamEnd {
    pub(crate) usage: Option<Usage>,
    pub(crate) problem: Option<String>,
}

/// Read Claude's events: words go to `sink`, and the usage and any refusal
/// or error come back. A line that is not an event ends the reply, as in the
/// other chat format; one past the limits stops there.
pub(crate) fn read_events(reader: impl BufRead, sink: &mut dyn FnMut(&str)) -> StreamEnd {
    let mut usage = Usage::default();
    let mut seen_usage = false;
    let mut refused = None;
    let mut size = 0;
    let read = read_data_lines(reader, &mut |data| {
        let event: Value = serde_json::from_str(data).map_err(|_| STOPPED.to_owned())?;
        match event["type"].as_str() {
            Some("message_start") => {
                if let Ok(start) =
                    serde_json::from_value::<Usage>(event["message"]["usage"].clone())
                {
                    usage = usage.add(start);
                    seen_usage = true;
                }
            }
            Some("content_block_delta") if event["delta"]["type"] == "text_delta" => {
                let words = event["delta"]["text"].as_str().unwrap_or_default();
                size += words.len();
                if size > MAX_REPLY_BYTES {
                    return Err(STOPPED.to_owned());
                }
                sink(words);
            }
            Some("message_delta") => {
                if let Some(output) = event["usage"]["output_tokens"].as_u64() {
                    usage.output_tokens = output;
                    seen_usage = true;
                }
                if event["delta"]["stop_reason"] == "refusal" {
                    refused = Some("Claude declined to answer that.".to_owned());
                }
            }
            Some("error") => {
                let said = event["error"]["message"].as_str().unwrap_or(STOPPED);
                return Err(format!("Claude said: {said}"));
            }
            Some("message_stop") => return Ok(false),
            _ => {}
        }
        Ok(true)
    });
    StreamEnd {
        usage: seen_usage.then_some(usage),
        problem: read.err().or(refused),
    }
}

/// Ask Claude and stream its reply. The cost goes to the spend record, as an
/// estimate when the reply carried no usage.
pub(crate) fn stream(
    key: &str,
    messages: &[Value],
    spend: &SpendLog,
    sink: &mut dyn FnMut(&str),
) -> Result<(), String> {
    let body = chat_body(messages);
    let estimate = || estimate_micros(body.to_string().chars().count(), 0, MAX_TOKENS);
    let reply = match post(key, &body, false, REPLY_LIMIT) {
        Ok(reply) => reply,
        Err(Failure::Said { words, .. }) => return Err(format!("Claude said: {words}")),
        Err(Failure::NoReply) => {
            spend.count(estimate(), true);
            return Err("Claude did not answer. Try again later.".into());
        }
    };
    let end = read_events(BufReader::new(reply), sink);
    match end.usage {
        Some(usage) => spend.count(cost_micros(&usage), false),
        None => spend.count(estimate(), true),
    }
    end.problem.map_or(Ok(()), Err)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_lines_become_the_system_text() {
        let body = chat_body(&[
            json!({ "role": "system", "content": "Instructions." }),
            json!({ "role": "system", "content": "Data." }),
            json!({ "role": "user", "content": "A question" }),
            json!({ "role": "assistant", "content": "" }),
        ]);
        assert_eq!(body["system"], "Instructions.\n\nData.");
        assert_eq!(
            body["messages"],
            json!([{ "role": "user", "content": "A question" }])
        );
        assert_eq!(body["stream"], true);
    }

    #[test]
    fn events_give_words_usage_and_a_refusal() {
        let events = concat!(
            "event: message_start\n",
            "data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":20,\"output_tokens\":1}}}\n\n",
            "data: {\"type\":\"content_block_delta\",\"delta\":{\"type\":\"text_delta\",\"text\":\"Hel\"}}\n\n",
            "data: {\"type\":\"content_block_delta\",\"delta\":{\"type\":\"text_delta\",\"text\":\"lo\"}}\n\n",
            "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"refusal\"},\"usage\":{\"output_tokens\":7}}\n\n",
            "data: {\"type\":\"message_stop\"}\n\n",
        );
        let mut words = String::new();
        let end = read_events(events.as_bytes(), &mut |w| words.push_str(w));
        assert_eq!(words, "Hello");
        let usage = end.usage.unwrap();
        assert_eq!((usage.input_tokens, usage.output_tokens), (20, 7));
        assert!(end.problem.is_some());
    }

    // TEST-038: a streamed error, and a reply past the limit, each end it.
    #[test]
    fn an_error_event_or_a_reply_past_the_limit_ends_it() {
        let error = "data: {\"type\":\"error\",\"error\":{\"message\":\"Overloaded\"}}\n";
        let end = read_events(error.as_bytes(), &mut |_| {});
        assert_eq!(end.problem.as_deref(), Some("Claude said: Overloaded"));

        let words = "a".repeat(64 * 1024);
        let delta = format!("data: {{\"type\":\"content_block_delta\",\"delta\":{{\"type\":\"text_delta\",\"text\":\"{words}\"}}}}\n");
        let long = delta.repeat(MAX_REPLY_BYTES / words.len() + 1);
        let mut kept = 0;
        let end = read_events(long.as_bytes(), &mut |w| kept += w.len());
        assert_eq!(end.problem.as_deref(), Some(STOPPED));
        assert!(kept <= MAX_REPLY_BYTES);
    }

    #[test]
    fn a_cut_off_stream_has_no_usage() {
        let end = read_events("data: {\"type\":\"ping\"}\n".as_bytes(), &mut |_| {});
        assert_eq!(end, StreamEnd::default());
    }
}
