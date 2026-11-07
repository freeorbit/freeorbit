//! `check`: hash each cited page and see which guides need another look. It
//! calls no model. A hit means look again, not that the guide is wrong.

use serde::Serialize;

use crate::cli::Report;
use crate::error::Result;
use crate::pages::Pages;
use crate::repo::Repo;
use crate::state::CatalogState;
use crate::status::{assess, Reason};

/// What `check` found.
#[derive(Debug, Default, Serialize)]
pub struct CheckReport {
    /// Services with a page whose text changed.
    pub changed: Vec<String>,
    /// Services past the age limit.
    pub aged: Vec<String>,
    /// Pages that could not be read, so they have an empty hash.
    pub unreadable: Vec<String>,
}

impl Report for CheckReport {
    fn plain(&self) -> String {
        let line = |label: &str, ids: &[String]| {
            let ids = if ids.is_empty() {
                "none".to_owned()
            } else {
                ids.join(" ")
            };
            format!("{label}: {ids}\n")
        };
        [
            line("Pages changed, guide asked again", &self.changed),
            line("Checked more than 12 months ago", &self.aged),
            line("Pages that did not load", &self.unreadable),
        ]
        .concat()
    }
}

/// Read every cited page, record its hash, and report what needs a new guide.
pub fn check(repo: &Repo, pages: &dyn Pages, today: &str) -> Result<CheckReport> {
    let catalog = repo.catalog()?;
    let mut state = CatalogState::load(repo, &catalog)?;
    let mut report = CheckReport::default();
    for (id, entry) in &mut state.service {
        for source in &mut entry.source {
            let hash = pages.fetch(&source.address).hash();
            if hash.is_empty() {
                report.unreadable.push(source.address.clone());
                source.changed = false;
            } else if !source.hash.is_empty() && source.hash != hash {
                source.changed = true;
            }
            if source.changed {
                report.changed.push(id.clone());
            }
            // A page that cannot be read keeps its baseline, so a change made
            // while it was blocked still shows on the next good read.
            if !hash.is_empty() {
                source.hash = hash;
            }
        }
    }
    report.changed.dedup();
    state.save(repo)?;
    let candidates = repo.approved_candidates()?;
    report.aged = assess(repo, &catalog, &state, &candidates, today)
        .into_iter()
        .filter(|row| row.reasons.contains(&Reason::Age))
        .map(|row| row.id)
        .collect();
    Ok(report)
}
