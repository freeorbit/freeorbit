//! One request to the Messages API by plain HTTPS (no Rust SDK exists). The
//! address is fixed in the code, never a setting. Only a debug build takes the
//! stand-in's loopback address from the environment (`tools/testdata`).

use std::cell::RefCell;
use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use reqwest::blocking::Response;
use reqwest::header::{HeaderMap, HeaderValue, CONTENT_TYPE, USER_AGENT};
use serde_json::Value;

use super::messages::{error_words, API_VERSION, FALLBACK_BETA};
use crate::ai::cloud::{scrub_key, APP_NAME};
use crate::net::no_redirect_async_client;

/// Where Claude is, as the panel and Settings name it.
pub(crate) const ADDRESS: &str = "https://api.anthropic.com";
/// A reply larger than this is not read: a schema's answer is far smaller.
const MAX_REPLY_BYTES: u64 = 4 * 1024 * 1024;
const MAX_WORDS_CHARS: usize = 200;
const CONNECT_LIMIT: Duration = Duration::from_secs(15);

/// Why a request got no answer to use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Failure {
    /// Claude answered with an error, in its own words, without the key.
    /// `account` is a refusal of the account itself: a wrong key, no access,
    /// or no credit left, read before the key is hidden (GM-37.8).
    Said {
        status: u16,
        words: String,
        account: bool,
    },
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

/// The headers every request to `/v1/messages` carries, on either client
/// (MOD-289). None when the key cannot be a header.
fn message_headers(key: &str, with_fallback: bool) -> Option<HeaderMap> {
    let mut headers = HeaderMap::new();
    headers.insert(USER_AGENT, HeaderValue::from_static(APP_NAME));
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    headers.insert("anthropic-version", HeaderValue::from_static(API_VERSION));
    headers.insert("x-api-key", HeaderValue::from_str(key).ok()?);
    if with_fallback {
        headers.insert("anthropic-beta", HeaderValue::from_static(FALLBACK_BETA));
    }
    Some(headers)
}

/// Post one body to `/v1/messages`. A refusal comes back as Claude's words.
pub(crate) fn post(
    key: &str,
    body: &Value,
    with_fallback: bool,
    timeout: Duration,
) -> Result<Response, Failure> {
    let base = address();
    let client = crate::net::kept_client(&base, CONNECT_LIMIT).ok_or(Failure::NoReply)?;
    let headers = message_headers(key, with_fallback).ok_or(Failure::NoReply)?;
    let reply = client
        .post(format!("{base}/v1/messages"))
        .timeout(timeout)
        .headers(headers)
        .body(body.to_string())
        .send()
        .map_err(|_| Failure::NoReply)?;
    if reply.status().is_success() {
        return Ok(reply);
    }
    let status = reply.status().as_u16();
    let mut bytes = Vec::new();
    let _ = reply.take(MAX_REPLY_BYTES).read_to_end(&mut bytes);
    Err(refusal(status, &bytes, key))
}

/// Claude's refusal of a request, in its own words without the key.
fn refusal(status: u16, bytes: &[u8], key: &str) -> Failure {
    let words = serde_json::from_slice::<Value>(bytes)
        .ok()
        .as_ref()
        .and_then(error_words)
        .unwrap_or_else(|| format!("status {status}"));
    let account = matches!(status, 401 | 403) || words.contains("credit balance");
    Failure::Said {
        status,
        account,
        words: scrub_key(&words, key)
            .chars()
            .take(MAX_WORDS_CHARS)
            .collect(),
    }
}

/// Send one body to `/v1/messages` and read the reply as JSON.
pub(crate) fn send(
    key: &str,
    body: &Value,
    with_fallback: bool,
    timeout: Duration,
) -> Result<Value, Failure> {
    let reply = post(key, body, with_fallback, timeout)?;
    let mut bytes = Vec::new();
    reply
        .take(MAX_REPLY_BYTES)
        .read_to_end(&mut bytes)
        .map_err(|_| Failure::NoReply)?;
    serde_json::from_slice(&bytes).map_err(|_| Failure::NoReply)
}

/// How often a waiting request looks at its stop.
const STOP_POLL: Duration = Duration::from_millis(200);

/// The runtime and async client one thread sends on, and the address it was
/// made for. A task's rounds, and the tasks after it on the same thread,
/// reuse them and their connection, not one of each per round (PERF-099).
type Kept = (tokio::runtime::Runtime, String, reqwest::Client);

thread_local! {
    static KEPT: RefCell<Option<Kept>> = const { RefCell::new(None) };
}

/// `send`, ended at once when `stop` is set: the request is dropped, which
/// closes its connection, so nothing is left running (PERF-044, PERF-056).
/// None when stopped.
pub(crate) fn send_until(
    key: &str,
    body: &Value,
    timeout: Duration,
    stop: &AtomicBool,
) -> Option<Result<Value, Failure>> {
    let base = address();
    KEPT.with(|kept| {
        let mut kept = kept.borrow_mut();
        if kept.as_ref().is_none_or(|(_, address, _)| *address != base) {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .ok()?;
            let client = no_redirect_async_client(&base, CONNECT_LIMIT)?;
            *kept = Some((runtime, base, client));
        }
        let (runtime, base, client) = kept.as_ref()?;
        runtime.block_on(async {
            let mut request = Box::pin(send_async(client, base, key, body, timeout));
            loop {
                match tokio::time::timeout(STOP_POLL, &mut request).await {
                    Ok(answer) => return Some(answer),
                    Err(_) if stop.load(Ordering::Relaxed) => return None,
                    Err(_) => {}
                }
            }
        })
    })
}

/// One request on the kept async client, read as JSON within the reply limit.
async fn send_async(
    client: &reqwest::Client,
    base: &str,
    key: &str,
    body: &Value,
    timeout: Duration,
) -> Result<Value, Failure> {
    let headers = message_headers(key, true).ok_or(Failure::NoReply)?;
    let mut reply = client
        .post(format!("{base}/v1/messages"))
        .timeout(timeout)
        .headers(headers)
        .body(body.to_string())
        .send()
        .await
        .map_err(|_| Failure::NoReply)?;
    let status = reply.status();
    let mut bytes = Vec::new();
    while let Some(chunk) = reply.chunk().await.map_err(|_| Failure::NoReply)? {
        if bytes.len() as u64 + chunk.len() as u64 > MAX_REPLY_BYTES {
            return Err(Failure::NoReply);
        }
        bytes.extend_from_slice(&chunk);
    }
    if !status.is_success() {
        return Err(refusal(status.as_u16(), &bytes, key));
    }
    serde_json::from_slice(&bytes).map_err(|_| Failure::NoReply)
}
