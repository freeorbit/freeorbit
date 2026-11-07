//! The model step. The model holds web tools and no file or shell tool, because
//! it reads open web pages: a page can steer it, and it has nothing to reach.
//! Each batch is one prompt in a new session, run in an empty folder, with the
//! instructions as the whole system prompt. The requests go in the prompt and
//! the replies come back as text, and only this file writes them, for the ids
//! in the batch.

use std::process::Command;

use serde::Serialize;
use serde_json::Value;

use crate::apply::Failure;
use crate::cli::Report;
use crate::error::{CatalogError, Result};
use crate::plan::PlanReport;
use crate::repo::{is_service_id, read_limited, write_file, Repo};
use crate::response::MAX_RESPONSE_BYTES;

/// The model's system prompt, in place of the agent's own, so it knows only
/// this job.
pub const INSTRUCTIONS: &str = include_str!("../prompt.md");
/// The categorise step's system prompt (decided 2026-11-07).
pub const SORT_INSTRUCTIONS: &str = include_str!("../categorise.md");
/// A stop for a batch that goes wrong. A batch of 5 cost $0.39.
const BUDGET: &str = "1";
/// How much of a model's explanation the log shows.
const MAX_REASON_CHARS: usize = 300;

/// What answers one batch. Tests use a stand-in.
pub trait ModelStep {
    /// The reply to a prompt, or a sentence saying why there is none.
    fn ask(&self, prompt: &str) -> Result<String>;
}

/// The prompt for one batch: its requests. The rules are the system prompt.
pub fn batch_prompt(repo: &Repo, batch: &[String]) -> Result<String> {
    let mut requests = Vec::new();
    for id in batch {
        requests.push(read_limited(&repo.request_file(id), MAX_RESPONSE_BYTES)?);
    }
    Ok(format!("## This batch\n\n[{}]\n", requests.join(",\n")))
}

/// The JSON array in a reply, which may have words around it.
fn reply_items(reply: &str) -> Option<Vec<Value>> {
    let start = reply.find('[')?;
    let end = reply.rfind(']')?;
    serde_json::from_str(reply.get(start..=end)?).ok()
}

/// The words around a reply's list, as one short line. They are a model's, so
/// nothing in them moves the terminal.
fn reason_in(reply: &str) -> String {
    let before = reply.split('[').next().unwrap_or_default();
    let after = reply.rsplit(']').next().unwrap_or_default();
    let words = format!("{before} {after}")
        .replace("```json", " ")
        .replace("```", " ");
    plain_line(&words)
}

/// Model or tool text as one short line with no control characters, so
/// nothing in it moves the terminal (SEC-INJECT).
fn plain_line(text: &str) -> String {
    let line: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(MAX_REASON_CHARS)
        .collect();
    line.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// What the model step did.
#[derive(Debug, Default, Serialize)]
pub struct ModelReport {
    pub answered: Vec<String>,
    pub failed: Vec<Failure>,
}

impl Report for ModelReport {
    fn plain(&self) -> String {
        let mut out = String::new();
        if !self.answered.is_empty() {
            out.push_str(&format!(
                "The model answered: {}\n",
                self.answered.join(" ")
            ));
        }
        for failure in &self.failed {
            out.push_str(&format!("{}: no answer: {}\n", failure.id, failure.reason));
        }
        out
    }
}

/// Run one batch, and keep a response for each id in it. Anything else in the
/// reply is left out, and a batch that stops is planned again.
pub fn run_batch(
    repo: &Repo,
    batch: &[String],
    step: &dyn ModelStep,
    report: &mut ModelReport,
) -> Result<()> {
    let reply = step.ask(&batch_prompt(repo, batch)?)?;
    let items = reply_items(&reply)
        .ok_or_else(|| CatalogError::new("The model's reply held no list of responses."))?;
    let reason = reason_in(&reply);
    for id in batch {
        let item = items
            .iter()
            .find(|item| item.get("id").and_then(Value::as_str) == Some(id));
        match item {
            Some(item) if is_service_id(id) => {
                write_file(&repo.response_file(id), &item.to_string())?;
                report.answered.push(id.clone());
            }
            _ => report.failed.push(Failure {
                id: id.clone(),
                reason: if reason.is_empty() {
                    "The model left this out. Plan again for it.".to_owned()
                } else {
                    format!("The model left this out: {reason}")
                },
            }),
        }
    }
    Ok(())
}

/// Run every batch a plan left, stopping at the first that fails.
pub fn run_plan(repo: &Repo, plan: &PlanReport, step: &dyn ModelStep) -> Result<ModelReport> {
    let mut report = ModelReport::default();
    for batch in &plan.batches {
        run_batch(repo, batch, step, &mut report)?;
    }
    Ok(report)
}

/// One model through the `claude` command, in a new empty folder only this
/// account can open, with no settings, skills, servers, or saved session, and
/// no system prompt but ours.
#[derive(Debug, Clone, Copy)]
pub struct ClaudeCode {
    pub model: &'static str,
    pub system: &'static str,
    /// What it may use: web search and fetch for the guides, nothing for
    /// sorting. It never has a file tool or a shell.
    pub tools: &'static str,
    /// Thinking off, for a step where it adds nothing but cost.
    pub quick: bool,
}

impl ClaudeCode {
    /// Sonnet writes the guides from the service's own pages.
    pub const WRITE: Self = Self {
        model: "sonnet",
        system: INSTRUCTIONS,
        tools: "WebSearch,WebFetch",
        quick: false,
    };
    /// Haiku places services in a category from name and domain alone.
    pub const SORT: Self = Self {
        model: "haiku",
        system: SORT_INSTRUCTIONS,
        tools: "",
        quick: true,
    };
}

impl ModelStep for ClaudeCode {
    fn ask(&self, prompt: &str) -> Result<String> {
        let folder = tempfile::Builder::new()
            .prefix("freeorbit-catalog-")
            .tempdir()
            .map_err(|_| CatalogError::new("The model's folder could not be made."))?;
        let mut command = Command::new("claude");
        if self.quick {
            command.env("MAX_THINKING_TOKENS", "0");
        }
        command
            .current_dir(folder.path())
            .args([
                "-p",
                prompt,
                "--model",
                self.model,
                "--output-format",
                "json",
            ])
            .args(["--system-prompt", self.system.trim()])
            .args(["--tools", self.tools]);
        if !self.tools.is_empty() {
            command.args(["--allowedTools", self.tools]);
        }
        let ran = command
            .args(["--setting-sources", "", "--strict-mcp-config"])
            .args(["--disable-slash-commands", "--no-session-persistence"])
            .args(["--max-budget-usd", BUDGET])
            .output();
        let _ = folder.close();
        match ran {
            Ok(done) if done.status.success() => {
                log_cost(self.model, &done.stdout);
                claude_result(&done.stdout)
                    .ok_or_else(|| CatalogError::new("The model step gave no reply."))
            }
            Ok(done) => Err(CatalogError::new(format!(
                "The model step stopped: {}",
                plain_line(&claude_result(&done.stdout).unwrap_or_else(|| {
                    String::from_utf8_lossy(&done.stderr).trim().to_owned()
                }))
            ))),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Err(CatalogError::new(
                "`claude` is not installed, so the model step cannot run.",
            )),
            Err(err) => Err(CatalogError::new(format!(
                "`claude` could not start: {err}."
            ))),
        }
    }
}

/// The reply inside `claude`'s JSON, if it holds one.
/// Add one line to `.cache/catalog/costs.log`: the time, the model, the
/// cost `claude` counted, and the tokens it wrote, so estimates can be
/// measured against what runs cost. A line that cannot be written is skipped.
fn log_cost(model: &str, stdout: &[u8]) {
    use std::io::Write;
    let Ok(value) = serde_json::from_slice::<Value>(stdout) else {
        return;
    };
    let cost = value
        .get("total_cost_usd")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let written = value
        .pointer("/usage/output_tokens")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../.cache/catalog/costs.log");
    let line = format!("{seconds}\t{model}\t{cost:.4}\t{written}\n");
    let _ = std::fs::create_dir_all(path.parent().unwrap_or(&path));
    let _ = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .and_then(|mut file| file.write_all(line.as_bytes()));
}

fn claude_result(stdout: &[u8]) -> Option<String> {
    serde_json::from_slice::<Value>(stdout)
        .ok()
        .and_then(|value| value.get("result")?.as_str().map(str::to_owned))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_text_reaches_the_terminal_as_one_plain_line() {
        let line = plain_line("budget\u{1b}[2J used up\r\nstop\u{7}");
        assert!(!line.chars().any(char::is_control), "{line:?}");
        assert_eq!(line, "budget [2J used up stop");
    }
}
