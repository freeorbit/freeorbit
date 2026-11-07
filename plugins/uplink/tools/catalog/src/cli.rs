//! The command line: one door to the library. It parses, calls, and prints, so
//! a later screen can call the same functions and leave the same files.

use std::path::Path;

use serde::Serialize;

use crate::accept::accept;
use crate::apply::apply;
use crate::categorise::categorise;
use crate::check::check;
use crate::dates::today;
use crate::error::{CatalogError, Result};
use crate::flag::flag;
use crate::model_step::{run_plan, ClaudeCode};
use crate::pages::HttpPages;
use crate::plan::{plan, PlanOptions};
use crate::repo::Repo;
use crate::scan::scan_file;
use crate::state::create;
use crate::status::status;

const HELP: &str = "\
freeorbit-catalog: drafts and refreshes the Uplink service files.

Usage: freeorbit-catalog <command> [--json]

Commands:
  scan <file>              Read a Takeout or mbox into the candidate list
  state                    Create catalog-state.toml, or add the services it lacks
  status                   List every service as current, missing, outdated, or draft
  check                    Hash each cited page and report what changed or aged
  flag <id> <reason>       Put one guide back in the queue by hand
  categorise               Place new services with no category, with a small model
  plan [--only <id>...] [--limit N] [--batch N]
                           Write one request per missing or outdated service
  model [--only <id>...] [--limit N] [--batch N]
                           Categorise, plan, then ask the model, with web tools only
  apply                    Check the responses and write each as a draft
  accept <id>...           Move reviewed drafts into data/services/

--json prints the result as JSON. A failure exits non-zero with the reason.
";

/// A command's result, in words and as JSON.
pub trait Report: Serialize {
    /// The result in words, which holds the same facts as the JSON.
    fn plain(&self) -> String;

    /// Why the run should exit non-zero, when part of it failed.
    fn failure(&self) -> Option<String> {
        None
    }
}

/// What a run prints, and how it exits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exit {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

/// Run the arguments after the program's name, in a folder of the checkout.
pub fn run(args: &[String], here: &Path) -> Exit {
    let json = args.iter().any(|arg| arg == "--json");
    let words: Vec<&str> = args
        .iter()
        .map(String::as_str)
        .filter(|arg| *arg != "--json")
        .collect();
    match words.split_first() {
        None | Some((&("help" | "--help" | "-h"), _)) => Exit {
            code: 0,
            stdout: HELP.to_owned(),
            stderr: String::new(),
        },
        Some((command, rest)) => match Repo::find(here) {
            Ok(repo) => dispatch(&repo, command, rest, json),
            Err(err) => failed(&err, json),
        },
    }
}

fn dispatch(repo: &Repo, command: &str, rest: &[&str], json: bool) -> Exit {
    let day = today();
    let no_arguments = || match rest {
        [] => Ok(()),
        _ => Err(CatalogError::new(format!(
            "`{command}` takes no arguments. Run help for usage."
        ))),
    };
    match command {
        "scan" => match rest {
            [file] => finish(scan_file(repo, Path::new(file)), json),
            _ => failed(&CatalogError::new("Usage: scan <file>."), json),
        },
        "state" => finish(no_arguments().and_then(|()| create(repo)), json),
        "status" => finish(no_arguments().and_then(|()| status(repo, &day)), json),
        "check" => {
            let pages = HttpPages::default();
            finish(
                no_arguments().and_then(|()| check(repo, &pages, &day)),
                json,
            )
        }
        "flag" => match rest.split_first() {
            Some((id, reason)) if !reason.is_empty() => {
                finish(flag(repo, id, &reason.join(" ")), json)
            }
            _ => failed(&CatalogError::new("Usage: flag <id> <reason>."), json),
        },
        "plan" => finish(
            plan_options(rest).and_then(|options| plan(repo, &options, &day)),
            json,
        ),
        "categorise" => finish(
            no_arguments().and_then(|()| categorise(repo, &ClaudeCode::SORT, &day)),
            json,
        ),
        // Categories first, so each request asks the tasks its category gets.
        "model" => finish(
            plan_options(rest)
                .and_then(|options| categorise(repo, &ClaudeCode::SORT, &day).map(|_| options))
                .and_then(|options| plan(repo, &options, &day))
                .and_then(|planned| run_plan(repo, &planned, &ClaudeCode::WRITE)),
            json,
        ),
        "apply" => {
            let pages = HttpPages::default();
            finish(
                no_arguments().and_then(|()| apply(repo, &pages, &day)),
                json,
            )
        }
        "accept" => {
            let ids: Vec<String> = rest.iter().map(|id| (*id).to_owned()).collect();
            finish(accept(repo, &ids, &day), json)
        }
        other => failed(
            &CatalogError::new(format!("Unknown command `{other}`. Run help for usage.")),
            json,
        ),
    }
}

fn plan_options(args: &[&str]) -> Result<PlanOptions> {
    let number = |flag: &str, value: Option<&&str>| {
        value
            .and_then(|value| value.parse::<usize>().ok())
            .ok_or_else(|| CatalogError::new(format!("`{flag}` needs a whole number.")))
    };
    let mut options = PlanOptions::default();
    let mut words = args.iter().peekable();
    while let Some(word) = words.next() {
        match *word {
            "--only" => {
                let before = options.only.len();
                while let Some(id) = words.next_if(|next| !next.starts_with("--")) {
                    options.only.push((*id).to_owned());
                }
                if options.only.len() == before {
                    return Err(CatalogError::new("`--only` needs at least one id."));
                }
            }
            "--limit" => options.limit = Some(number("--limit", words.next())?),
            "--batch" => options.batch = number("--batch", words.next())?,
            other => {
                return Err(CatalogError::new(format!(
                    "`plan` does not take `{other}`. Run help for usage."
                )))
            }
        }
    }
    Ok(options)
}

fn finish<R: Report>(result: Result<R>, json: bool) -> Exit {
    let report = match result {
        Ok(report) => report,
        Err(err) => return failed(&err, json),
    };
    let stdout = if json {
        serde_json::to_string_pretty(&report).unwrap_or_default() + "\n"
    } else {
        report.plain()
    };
    let failure = report.failure();
    Exit {
        code: i32::from(failure.is_some()),
        stdout,
        stderr: failure.map(|reason| reason + "\n").unwrap_or_default(),
    }
}

fn failed(error: &CatalogError, json: bool) -> Exit {
    let reason = error.to_string();
    let stdout = if json {
        serde_json::json!({ "error": reason }).to_string() + "\n"
    } else {
        String::new()
    };
    Exit {
        code: 1,
        stdout,
        stderr: reason + "\n",
    }
}
