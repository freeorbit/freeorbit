//! One request to the Messages API by plain HTTPS (no Rust SDK exists). The
//! address is fixed in the code, never a setting. Only a debug build takes the
//! stand-in's loopback address from the environment (`tools/testdata`).

use std::io::Read;
use std::time::Duration;

use reqwest::header::{CONTENT_TYPE, USER_AGENT};
use serde_json::Value;

use super::messages::{error_words, API_VERSION, FALLBACK_BETA};
use crate::ai::cloud::{scrub_key, APP_NAME};
use crate::net::no_redirect_client;

const ADDRESS: &str = "https://api.anthropic.com";
/// A reply larger than this is not read: a schema's answer is far smaller.
const MAX_REPLY_BYTES: u64 = 4 * 1024 * 1024;
const MAX_WORDS_CHARS: usize = 200;
const CONNECT_LIMIT: Duration = Duration::from_secs(15);

/// Why a request got no answer to use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Failure {
    /// Claude answered with an error, in its own words, without the key.
    Said { status: u16, words: String },
    /// No reply came, or it could not be read, so nothing says what it cost.
    NoReply,
}

/// Where requests go: Anthropic, or in a debug build the stand-in on this computer.
fn address() -> String {
    #[cfg(debug_assertions)]
    if let Ok(test) = std::env::var("FREEORBIT_CLAUDE_ADDRESS") {
        let local = reqwest::Url::parse(&test).is_ok_and(|url| {
            url.host_str()
                .is_some_and(crate::ai::assistant::is_this_computer)
        });
        if local {
            return test.trim_end_matches('/').to_owned();
        }
    }
    ADDRESS.to_owned()
}

/// Send one body to `/v1/messages` and read the reply as JSON.
pub(crate) fn send(
    key: &str,
    body: &Value,
    with_fallback: bool,
    timeout: Duration,
) -> Result<Value, Failure> {
    let base = address();
    let client = no_redirect_client(&base, timeout, Some(CONNECT_LIMIT)).ok_or(Failure::NoReply)?;
    let mut request = client
        .post(format!("{base}/v1/messages"))
        .header(USER_AGENT, APP_NAME)
        .header(CONTENT_TYPE, "application/json")
        .header("anthropic-version", API_VERSION)
        .header("x-api-key", key);
    if with_fallback {
        request = request.header("anthropic-beta", FALLBACK_BETA);
    }
    let reply = request
        .body(body.to_string())
        .send()
        .map_err(|_| Failure::NoReply)?;
    let status = reply.status();
    let mut bytes = Vec::new();
    reply
        .take(MAX_REPLY_BYTES)
        .read_to_end(&mut bytes)
        .map_err(|_| Failure::NoReply)?;
    let parsed: Option<Value> = serde_json::from_slice(&bytes).ok();
    if status.is_success() {
        return parsed.ok_or(Failure::NoReply);
    }
    let words = parsed
        .as_ref()
        .and_then(error_words)
        .unwrap_or_else(|| format!("status {}", status.as_u16()));
    Err(Failure::Said {
        status: status.as_u16(),
        words: scrub_key(&words, key)
            .chars()
            .take(MAX_WORDS_CHARS)
            .collect(),
    })
}
