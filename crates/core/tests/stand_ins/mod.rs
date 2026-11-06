//! What core's integration tests share: a sample plugin and stand-in servers.
//! Each test file uses only part of this.
#![allow(dead_code)]

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use freeorbit_plugin_api::{
    AssistantDraft, AssistantTopic, JobRun, Manifest, Migration, Plugin, PluginContext, PluginError,
};
use sha2::{Digest, Sha256};

/// A plugin that does nothing but what a test sets on it. The job "boom" panics.
pub struct Sample {
    manifest: Manifest,
    migrations: &'static [Migration],
    instructions: Option<&'static str>,
    tools: bool,
}

impl Sample {
    pub fn new(toml: &str) -> Self {
        Self {
            manifest: Manifest::from_toml(toml).unwrap(),
            migrations: &[],
            instructions: None,
            tools: false,
        }
    }

    /// Give the plugin a database with a `notes` table.
    pub fn with_notes(mut self) -> Self {
        self.migrations = &["CREATE TABLE notes (id INTEGER PRIMARY KEY, body TEXT NOT NULL);"];
        self
    }

    /// Give the plugin a topic for any subject but "gone", and a draft.
    pub fn with_tools(mut self) -> Self {
        self.tools = true;
        self
    }

    pub fn with_instructions(mut self, text: &'static str) -> Self {
        self.instructions = Some(text);
        self
    }
}

impl Plugin for Sample {
    fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    fn migrations(&self) -> &'static [Migration] {
        self.migrations
    }

    fn instructions(&self) -> Option<&str> {
        self.instructions
    }

    fn assistant_topic(
        &self,
        _ctx: &PluginContext,
        action_id: &str,
        subject: &str,
    ) -> Result<Option<AssistantTopic>, PluginError> {
        Ok((self.tools && subject != "gone").then(|| AssistantTopic {
            label: format!("{subject}, a row"),
            placeholder: "Ask".to_owned(),
            note: "Nothing changes.".to_owned(),
            prompts: vec!["A prompt".to_owned()],
            context: format!("{action_id} data about {subject}"),
            warning: (action_id == "note").then(|| "Check it.".to_owned()),
            rewrites: action_id == "note",
        }))
    }

    fn assistant_draft(
        &self,
        _ctx: &PluginContext,
        action_id: &str,
        _subject: &str,
    ) -> Result<Option<AssistantDraft>, PluginError> {
        Ok(self.tools.then(|| AssistantDraft {
            instructions: format!("{action_id} instructions"),
            request: "Write it".to_owned(),
        }))
    }

    fn run_job(
        &self,
        _ctx: &PluginContext,
        kind: &str,
        _pause: &mut dyn FnMut() -> bool,
    ) -> Result<JobRun, PluginError> {
        if kind == "boom" {
            panic!("a bad header");
        }
        Ok(JobRun::Finished)
    }
}

/// Run `handle` on its own thread for each connection to a free local port.
/// Returns the address.
pub fn serve_connections(handle: impl Fn(TcpStream) + Send + Sync + 'static) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let handle = Arc::new(handle);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let (stream, handle) = (stream.unwrap(), handle.clone());
            std::thread::spawn(move || handle(stream));
        }
    });
    address
}

pub fn send_reply(stream: &mut TcpStream, status: &str, body: &str) {
    let reply = format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(reply.as_bytes());
}

pub struct Files {
    pub address: String,
    /// Bytes of the model the server has sent.
    pub sent: Arc<AtomicUsize>,
    /// Milliseconds to wait between pieces of the model.
    pub delay: Arc<AtomicU64>,
}

/// Serve /runner and /model, honouring a Range request.
pub fn serve_files(runner: Vec<u8>, model: Vec<u8>) -> Files {
    let sent = Arc::new(AtomicUsize::new(0));
    let delay = Arc::new(AtomicU64::new(0));
    let (count, pause) = (sent.clone(), delay.clone());
    let address = serve_connections(move |mut stream| {
        let mut request = [0u8; 2048];
        let read = stream.read(&mut request).unwrap_or(0);
        let text = String::from_utf8_lossy(&request[..read]).to_lowercase();
        let is_model = text.starts_with("get /model");
        let body: &[u8] = if is_model { &model } else { &runner };
        let from = text
            .split("range: bytes=")
            .nth(1)
            .and_then(|rest| rest.split('-').next())
            .and_then(|n| n.trim().parse::<usize>().ok());
        let status = if from.is_some() {
            "206 Partial Content"
        } else {
            "200 OK"
        };
        let body = &body[from.unwrap_or(0)..];
        let head = format!(
            "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        let _ = stream.write_all(head.as_bytes());
        for piece in body.chunks(64 * 1024) {
            if stream.write_all(piece).is_err() {
                return;
            }
            if is_model {
                count.fetch_add(piece.len(), Ordering::SeqCst);
                std::thread::sleep(Duration::from_millis(pause.load(Ordering::SeqCst)));
            }
        }
    });
    Files {
        address,
        sent,
        delay,
    }
}

pub fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// A release archive that holds this script as the runner.
pub fn runner_archive(script: &str) -> Vec<u8> {
    let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(
        Vec::new(),
        flate2::Compression::fast(),
    ));
    let mut header = tar::Header::new_gnu();
    header.set_size(script.len() as u64);
    header.set_mode(0o755);
    header.set_cksum();
    tar.append_data(&mut header, "build/bin/llama-server", script.as_bytes())
        .unwrap();
    tar.into_inner().unwrap().finish().unwrap()
}
