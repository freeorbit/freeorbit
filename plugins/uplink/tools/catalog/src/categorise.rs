//! `categorise`: a small model places the new services whose mail kinds left
//! no category, from name and domain alone (decided 2026-11-07). It runs
//! before `plan`, so each request asks only the tasks its category gets.
//! The picks go in `.cache/catalog/categories.toml`, and Review shows them as
//! the model's. Nothing else about a service reaches the model.

use std::collections::BTreeMap;

use freeorbit_uplink::Category;
use serde::Serialize;
use serde_json::{json, Value};

use crate::cli::Report;
use crate::error::{CatalogError, Result};
use crate::model_step::ModelStep;
use crate::repo::{write_file, Repo};
use crate::state::CatalogState;
use crate::status::{assess, Reason};

/// Services in one prompt. Each is a line of name and domains.
pub const PER_PROMPT: usize = 100;
/// A name or domain list longer than this is cut, as a request's is.
const MAX_NAME_CHARS: usize = 80;
const MAX_DOMAINS: usize = 5;

/// What the step did.
#[derive(Debug, Default, Serialize)]
pub struct CategoriseReport {
    /// How many services got a category, by category.
    pub placed: BTreeMap<String, usize>,
    /// Services left with none: the model said unsorted, or left them out.
    pub unsorted: usize,
}

impl Report for CategoriseReport {
    fn plain(&self) -> String {
        if self.placed.is_empty() && self.unsorted == 0 {
            return "Every new service already has a category.\n".to_owned();
        }
        let placed: Vec<String> = self
            .placed
            .iter()
            .map(|(category, n)| format!("{category} {n}"))
            .collect();
        format!(
            "Placed by the model: {}. Left unsorted: {}.\n",
            if placed.is_empty() {
                "none".to_owned()
            } else {
                placed.join(", ")
            },
            self.unsorted
        )
    }
}

/// The new services with no category yet, as the model sees them.
fn waiting(repo: &Repo, today: &str) -> Result<Vec<Value>> {
    let catalog = repo.catalog()?;
    let state = CatalogState::load(repo, &catalog)?;
    let candidates = repo.approved_candidates()?;
    let picked = repo.picked_categories();
    Ok(assess(repo, &catalog, &state, &candidates, today)
        .into_iter()
        .filter(|row| {
            row.category.is_none()
                && row.reasons.contains(&Reason::NoFile)
                && !picked.contains_key(&row.id)
        })
        .map(|row| {
            json!({
                "id": row.id,
                "name": row.name.chars().take(MAX_NAME_CHARS).collect::<String>(),
                "domains": row.domains.iter().take(MAX_DOMAINS).collect::<Vec<_>>(),
            })
        })
        .collect())
}

/// The JSON object in a reply, which may have words around it.
fn reply_object(reply: &str) -> Option<BTreeMap<String, Value>> {
    let start = reply.find('{')?;
    let end = reply.rfind('}')?;
    serde_json::from_str(reply.get(start..=end)?).ok()
}

/// Place every new service with no category, a prompt at a time, and keep
/// the picks. A service picked once is not asked again.
pub fn categorise(repo: &Repo, step: &dyn ModelStep, today: &str) -> Result<CategoriseReport> {
    let mut report = CategoriseReport::default();
    let mut picked = repo.picked_categories();
    for chunk in waiting(repo, today)?.chunks(PER_PROMPT) {
        let reply = step.ask(&Value::Array(chunk.to_vec()).to_string())?;
        let answers = reply_object(&reply)
            .ok_or_else(|| CatalogError::new("The model's reply held no categories."))?;
        for service in chunk {
            let id = service["id"].as_str().unwrap_or_default();
            // Unsorted is kept too, so a service is asked once.
            let category = answers
                .get(id)
                .and_then(Value::as_str)
                .and_then(Category::parse)
                .unwrap_or(Category::Unsorted);
            picked.insert(id.to_owned(), category.id().to_owned());
            if category == Category::Unsorted {
                report.unsorted += 1;
            } else {
                *report.placed.entry(category.id().to_owned()).or_default() += 1;
            }
        }
        let text = toml::to_string(&picked)
            .map_err(|_| CatalogError::new("The categories could not be kept."))?;
        write_file(&repo.categories_file(), &text)?;
    }
    Ok(report)
}
