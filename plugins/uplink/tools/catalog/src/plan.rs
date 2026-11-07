//! `plan`: one request file for each missing or outdated service, grouped into
//! batches. A batch is one model prompt, and its ids go in the output.

use std::collections::BTreeSet;

use serde::Serialize;

use crate::cli::Report;
use crate::error::{CatalogError, Result};
use crate::repo::{write_if_changed, Repo};
use crate::request::Request;
use crate::state::CatalogState;
use crate::status::{assess, ServiceState};

/// The batch size until a real batch measures it.
pub const DEFAULT_BATCH: usize = 5;

/// What to plan.
#[derive(Debug, Clone)]
pub struct PlanOptions {
    /// Only these ids, when any are named.
    pub only: Vec<String>,
    /// At most this many services.
    pub limit: Option<usize>,
    pub batch: usize,
}

impl Default for PlanOptions {
    fn default() -> Self {
        Self {
            only: Vec::new(),
            limit: None,
            batch: DEFAULT_BATCH,
        }
    }
}

/// What `plan` did.
#[derive(Debug, Serialize)]
pub struct PlanReport {
    /// The request files written or changed by this run.
    pub written: Vec<String>,
    /// The ids still waiting for a response, one list per model prompt.
    pub batches: Vec<Vec<String>>,
    /// Ids with a response waiting for `apply`, so not requested again.
    pub answered: Vec<String>,
}

impl Report for PlanReport {
    fn plain(&self) -> String {
        let mut out = String::new();
        if self.batches.is_empty() && self.answered.is_empty() {
            out.push_str("Every chosen service has a current guide, so there is nothing to ask.\n");
        }
        if !self.written.is_empty() {
            out.push_str(&format!(
                "New questions for the model: {}\n",
                self.written.join(" ")
            ));
        }
        for (at, batch) in self.batches.iter().enumerate() {
            out.push_str(&format!(
                "Batch {}, one prompt: {}\n",
                at + 1,
                batch.join(" ")
            ));
        }
        if !self.answered.is_empty() {
            out.push_str(&format!(
                "Already answered, waiting for a: {}\n",
                self.answered.join(" ")
            ));
        }
        out
    }
}

/// Write the requests a run needs, and skip the rest. A request already on
/// disk is left alone, so a second run with nothing changed writes nothing.
pub fn plan(repo: &Repo, options: &PlanOptions, today: &str) -> Result<PlanReport> {
    if options.batch == 0 {
        return Err(CatalogError::new("A batch needs at least 1 service."));
    }
    let catalog = repo.catalog()?;
    let state = CatalogState::load(repo, &catalog)?;
    let candidates = repo.approved_candidates()?;
    let rows = assess(repo, &catalog, &state, &candidates, today);
    if let Some(unknown) = options
        .only
        .iter()
        .find(|id| !rows.iter().any(|row| row.id == **id))
    {
        return Err(CatalogError::new(format!(
            "No service `{unknown}`. Run status for the list."
        )));
    }
    let only: BTreeSet<&String> = options.only.iter().collect();
    let answers = repo.response_ids()?;
    let mut answered = Vec::new();
    let mut waiting = Vec::new();
    for row in &rows {
        let wanted = only.is_empty() || only.contains(&row.id);
        let needs_model = row.state != ServiceState::Draft
            && row.reasons.iter().any(|reason| reason.needs_model());
        if !wanted || !needs_model {
            continue;
        }
        if answers.contains(&row.id) {
            answered.push(row.id.clone());
        } else {
            waiting.push(row);
        }
    }
    waiting.truncate(options.limit.unwrap_or(usize::MAX));
    let mut written = Vec::new();
    for row in &waiting {
        let request = Request::new(row, &catalog);
        let path = repo.request_file(&row.id);
        let text = serde_json::to_string_pretty(&request)
            .map_err(|_| CatalogError::file("write", &path))?;
        if write_if_changed(&path, &text)? {
            written.push(row.id.clone());
        }
    }
    let ids: Vec<String> = waiting.iter().map(|row| row.id.clone()).collect();
    Ok(PlanReport {
        written,
        batches: ids.chunks(options.batch).map(<[String]>::to_vec).collect(),
        answered,
    })
}
