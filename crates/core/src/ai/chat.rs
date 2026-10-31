//! Asking a plugin's helper (APP-29). A conversation is kept in memory, per
//! plugin, and is never written to disk, so it is not in a backup. Ollama and
//! the downloaded runner stream the same format, so one client serves both.

use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use reqwest::blocking::Client;
use reqwest::header::CONTENT_TYPE;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use specta::Type;

use crate::ai::runner::Runner;
use crate::net::tls_config;
use crate::{Core, CoreError};

/// How long one reply may run. A slow computer can take minutes.
const REPLY_LIMIT: Duration = Duration::from_secs(10 * 60);
/// Most text of a conversation sent with a question. Older lines drop off, so
/// a long chat still fits the model's context.
const MAX_SENT_CHARS: usize = 24_000;
/// Longest question the app takes.
const MAX_QUESTION_CHARS: usize = 8_000;
/// Longest line read from a reply, so a bad server cannot fill memory.
const MAX_REPLY_LINE: u64 = 1024 * 1024;
/// Longest reply kept, far past any real answer, for the same reason.
const MAX_REPLY_BYTES: usize = 256 * 1024;
const SILENT: &str = "The model did not answer. Check that it is running, then try again.";

/// One line of a conversation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum Speaker {
    You,
    Assistant,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ChatLine {
    pub speaker: Speaker,
    pub text: String,
}

/// A plugin's conversation, as the panel shows it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Type)]
pub struct ChatState {
    pub lines: Vec<ChatLine>,
    pub replying: bool,
    pub problem: Option<String>,
}

/// Every plugin's conversation. Each belongs to its plugin (APP-16).
#[derive(Default)]
pub(crate) struct Chats(Mutex<HashMap<String, ChatState>>);

impl Chats {
    fn with<T>(
        &self,
        plugin_id: &str,
        f: impl FnOnce(&mut ChatState) -> T,
    ) -> Result<T, CoreError> {
        let mut all = self.0.lock().map_err(|_| CoreError::StorageLock)?;
        Ok(f(all.entry(plugin_id.to_owned()).or_default()))
    }

    /// Forget a plugin's conversation, when its data goes.
    pub(crate) fn clear(&self, plugin_id: &str) {
        if let Ok(mut all) = self.0.lock() {
            all.remove(plugin_id);
        }
    }

    /// Add words to the reply being written.
    fn append(&self, plugin_id: &str, text: &str) {
        let _ = self.with(plugin_id, |chat| {
            if let Some(line) = chat.lines.last_mut() {
                line.text.push_str(text);
            }
        });
    }

    /// End a reply. A reply that said nothing leaves no empty line behind.
    fn finish(&self, plugin_id: &str, problem: Option<String>) {
        let _ = self.with(plugin_id, |chat| {
            chat.replying = false;
            if chat.lines.last().is_some_and(|line| line.text.is_empty()) {
                chat.lines.pop();
                chat.problem = Some(problem.clone().unwrap_or_else(|| SILENT.to_owned()));
            } else {
                chat.problem = problem;
            }
        });
    }
}

/// Where a question goes.
pub(crate) enum Target {
    /// An Ollama server, and the name of a model on it.
    Ollama { address: String, model: String },
    /// A downloaded model, which the app runs itself.
    Downloaded {
        model_id: String,
        server: PathBuf,
        file: PathBuf,
    },
}

/// One question on its way.
struct Ask {
    plugin_id: String,
    target: Target,
    messages: Vec<Value>,
    chats: Arc<Chats>,
    runner: Arc<Runner>,
}

impl Ask {
    /// Get a reply, adding its words to the conversation as they arrive.
    fn run(self) {
        let outcome = self.stream();
        let problem = outcome.err();
        self.chats.finish(&self.plugin_id, problem);
    }

    /// Reach the model, ask, and read the reply.
    fn stream(&self) -> Result<(), String> {
        let (base, model, key) = match &self.target {
            Target::Ollama { address, model } => (address.clone(), model.clone(), None),
            Target::Downloaded {
                model_id,
                server,
                file,
            } => {
                let link = self.runner.link(model_id, server, file)?;
                (link.address, model_id.clone(), Some(link.key))
            }
        };
        let tls = tls_config().map_err(|_| SILENT.to_owned())?;
        let client = Client::builder()
            .tls_backend_preconfigured(tls)
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs(10))
            .timeout(REPLY_LIMIT)
            .build()
            .map_err(|_| SILENT.to_owned())?;
        let url = format!("{}/v1/chat/completions", base.trim_end_matches('/'));
        let body = json!({ "model": model, "messages": self.messages, "stream": true });
        let mut request = client.post(url).header(CONTENT_TYPE, "application/json");
        if let Some(key) = key {
            request = request.bearer_auth(key);
        }
        let reply = request
            .body(body.to_string())
            .send()
            .and_then(|reply| reply.error_for_status())
            .map_err(|_| SILENT.to_owned())?;
        self.runner.touch();
        self.read_stream(BufReader::new(reply))?;
        self.runner.touch();
        Ok(())
    }

    /// Read `data:` lines until the server ends the reply. A reply past the
    /// limit stops there, and keeps what came.
    fn read_stream(&self, mut reader: impl BufRead) -> Result<(), String> {
        let stopped = "The reply stopped early.".to_owned();
        let mut line = Vec::new();
        let mut size = 0;
        loop {
            line.clear();
            let read = std::io::Read::take(&mut reader, MAX_REPLY_LINE)
                .read_until(b'\n', &mut line)
                .map_err(|_| stopped.clone())?;
            if read == 0 {
                return Ok(());
            }
            let text = String::from_utf8_lossy(&line);
            let Some(data) = text.trim().strip_prefix("data:") else {
                continue;
            };
            let data = data.trim();
            if data == "[DONE]" {
                return Ok(());
            }
            let Ok(chunk) = serde_json::from_str::<Delta>(data) else {
                return Err(stopped);
            };
            if let Some(words) = chunk.words() {
                size += words.len();
                if size > MAX_REPLY_BYTES {
                    return Err(stopped);
                }
                self.chats.append(&self.plugin_id, words);
            }
        }
    }
}

#[derive(Deserialize)]
struct Delta {
    choices: Vec<DeltaChoice>,
}

#[derive(Deserialize)]
struct DeltaChoice {
    delta: DeltaText,
}

#[derive(Deserialize)]
struct DeltaText {
    content: Option<String>,
}

impl Delta {
    fn words(&self) -> Option<&str> {
        self.choices.first()?.delta.content.as_deref()
    }
}

/// The plugin's instructions, then as much of the conversation as fits.
fn messages(instructions: Option<&str>, lines: &[ChatLine]) -> Vec<Value> {
    let mut kept = Vec::new();
    let mut size = 0;
    for line in lines.iter().rev() {
        size += line.text.chars().count();
        if size > MAX_SENT_CHARS && !kept.is_empty() {
            break;
        }
        let role = match line.speaker {
            Speaker::You => "user",
            Speaker::Assistant => "assistant",
        };
        kept.push(json!({ "role": role, "content": line.text }));
    }
    if let Some(text) = instructions {
        kept.push(json!({ "role": "system", "content": text }));
    }
    kept.reverse();
    kept
}

impl Core {
    /// A plugin's conversation so far.
    pub fn chat_state(&self, plugin_id: &str) -> Result<ChatState, CoreError> {
        self.require_on(plugin_id)?;
        self.chats.with(plugin_id, |chat| chat.clone())
    }

    /// Ask the plugin's helper. The reply arrives in `chat_state` as it comes.
    /// With the assistant off, nothing is asked (APP-15).
    pub fn send_chat(&self, plugin_id: &str, text: &str) -> Result<(), CoreError> {
        self.require_on(plugin_id)?;
        let text = text.trim();
        if text.is_empty() {
            return Err(CoreError::Refused("Type a question first.".into()));
        }
        if text.chars().count() > MAX_QUESTION_CHARS {
            return Err(CoreError::Refused("That question is too long.".into()));
        }
        if !self.assistant_settings()?.on {
            return Err(CoreError::Refused("Turn the assistant on first.".into()));
        }
        let Some(target) = self.chat_target(plugin_id)? else {
            return Err(CoreError::Refused("Pick a model first.".into()));
        };
        let instructions = self.plugin(plugin_id)?.instructions();
        let lines = self.chats.with(plugin_id, |chat| {
            if chat.replying {
                return None;
            }
            chat.problem = None;
            chat.lines.push(ChatLine {
                speaker: Speaker::You,
                text: text.to_owned(),
            });
            chat.replying = true;
            let sent = chat.lines.clone();
            chat.lines.push(ChatLine {
                speaker: Speaker::Assistant,
                text: String::new(),
            });
            Some(sent)
        })?;
        let Some(lines) = lines else {
            return Err(CoreError::Refused("Wait for this reply to finish.".into()));
        };
        let ask = Ask {
            plugin_id: plugin_id.to_owned(),
            target,
            messages: messages(instructions, &lines),
            chats: self.chats.clone(),
            runner: self.runner.clone(),
        };
        std::thread::Builder::new()
            .name("dealphabet-chat".into())
            .spawn(move || ask.run())?;
        Ok(())
    }
}
