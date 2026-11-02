//! The model step. The model holds web tools and no file or shell tool, because
//! it reads open web pages: a page can steer it, and it has nothing to reach.
//! Each batch is one prompt in a new session, run in an empty folder. The
//! requests go in the prompt and the replies come back as text, and only this
//! file writes them, for the ids in the batch.

use std::fs;
use std::process::Command;

use serde::Serialize;
use serde_json::Value;

use crate::apply::Failure;
use crate::cli::Report;
use crate::error::{CatalogError, Result};
use crate::plan::PlanReport;
use crate::repo::{is_service_id, read_limited, write_file, Repo};
use crate::response::MAX_RESPONSE_BYTES;

/// The skill's words are the instructions, so there is one copy of the rules.
const INSTRUCTIONS: &str = include_str!("../../../.claude/skills/catalog-guides/SKILL.md");
/// All it may use. There is no file tool and no shell.
const TOOLS: &str = "WebSearch,WebFetch";
const MODEL: &str = "sonnet";
/// A stop for a batch that goes wrong. A batch of 5 cost $0.39.
const BUDGET: &str = "1";
/// How much of a model's explanation the log shows.
const MAX_REASON_CHARS: usize = 300;

/// What answers one batch. Tests use a stand-in.
pub trait ModelStep {
    /// The reply to a prompt, or a sentence saying why there is none.
    fn ask(&self, prompt: &str) -> std::result::Result<String, String>;
}

/// The prompt for one batch: the instructions and the requests.
pub fn batch_prompt(repo: &Repo, batch: &[String]) -> Result<String> {
    let mut requests = Vec::new();
    for id in batch {
        requests.push(read_limited(&repo.request_file(id), MAX_RESPONSE_BYTES)?);
    }
    // The skill's heading block is for the agent tools that list it.
    let words = INSTRUCTIONS
        .rsplit_once("---\n")
        .map_or(INSTRUCTIONS, |(_, body)| body);
    Ok(format!(
        "{}\n\n## This batch\n\n[{}]\n",
        words.trim(),
        requests.join(",\n")
    ))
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
    let line: String = words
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
        let mut out = format!("answered: {}\n", self.answered.join(" "));
        for failure in &self.failed {
            out.push_str(&format!("{}: {}\n", failure.id, failure.reason));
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
    let reply = step
        .ask(&batch_prompt(repo, batch)?)
        .map_err(CatalogError::new)?;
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

/// The model step through the `claude` command, in an empty folder, with no
/// settings, skills, or servers but what this names.
pub struct ClaudeCode;

impl ModelStep for ClaudeCode {
    fn ask(&self, prompt: &str) -> std::result::Result<String, String> {
        let folder =
            std::env::temp_dir().join(format!("dealphabet-catalog-{}", std::process::id()));
        fs::create_dir_all(&folder)
            .map_err(|_| "The model's folder could not be made.".to_owned())?;
        let ran = Command::new("claude")
            .current_dir(&folder)
            .args(["-p", prompt, "--model", MODEL, "--output-format", "json"])
            .args(["--tools", TOOLS, "--allowedTools", TOOLS])
            .args(["--setting-sources", "", "--strict-mcp-config"])
            .args(["--disable-slash-commands", "--max-budget-usd", BUDGET])
            .output();
        let _ = fs::remove_dir(&folder);
        match ran {
            Ok(done) if done.status.success() => claude_result(&done.stdout),
            Ok(done) => Err(format!(
                "The model step stopped: {}",
                claude_result(&done.stdout).unwrap_or_else(|_| {
                    String::from_utf8_lossy(&done.stderr).trim().to_owned()
                })
            )),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                Err("`claude` is not installed, so the model step cannot run.".to_owned())
            }
            Err(err) => Err(format!("`claude` could not start: {err}.")),
        }
    }
}

/// The reply inside `claude`'s JSON.
fn claude_result(stdout: &[u8]) -> std::result::Result<String, String> {
    serde_json::from_slice::<Value>(stdout)
        .ok()
        .and_then(|value| value.get("result")?.as_str().map(str::to_owned))
        .ok_or_else(|| "The model step gave no reply.".to_owned())
}
