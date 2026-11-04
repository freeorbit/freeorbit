//! `accept`: after Ken reads a draft, move it into `data/services/`. This is
//! the only way a guide from a model reaches the plugin.

use serde::Serialize;

use crate::apply::Failure;
use crate::cli::Report;
use crate::draft::DraftRecord;
use crate::error::{CatalogError, Result};
use crate::repo::{is_service_id, load_catalog, read_limited, remove_file, write_file, Repo};
use crate::response::MAX_RESPONSE_BYTES;
use crate::service_file::GuideFile;
use crate::state::{CatalogState, EntryState, ServiceEntry, SourceEntry, RULES};

/// What `accept` did.
#[derive(Debug, Default, Serialize)]
pub struct AcceptReport {
    pub accepted: Vec<String>,
    pub failed: Vec<Failure>,
}

impl Report for AcceptReport {
    fn plain(&self) -> String {
        let mut out = String::new();
        for id in &self.accepted {
            out.push_str(&format!("{id}: accepted\n"));
        }
        for failure in &self.failed {
            out.push_str(&format!("{}: failed: {}\n", failure.id, failure.reason));
        }
        out
    }

    fn failure(&self) -> Option<String> {
        (!self.failed.is_empty()).then(|| {
            format!(
                "{} drafts were not accepted. Fix each reason, then run accept again.",
                self.failed.len()
            )
        })
    }
}

/// Move these drafts in, mark them reviewed, and record their date and sources.
pub fn accept(repo: &Repo, ids: &[String], today: &str) -> Result<AcceptReport> {
    if ids.is_empty() {
        return Err(CatalogError::new("Name at least one service to accept."));
    }
    let mut state = CatalogState::load(repo, &repo.catalog()?)?;
    let mut report = AcceptReport::default();
    for id in ids {
        match accept_one(repo, id, today, &mut state) {
            Ok(()) => report.accepted.push(id.clone()),
            Err(reason) => report.failed.push(Failure {
                id: id.clone(),
                reason: reason.to_string(),
            }),
        }
    }
    state.save(repo)?;
    for id in &report.accepted {
        remove_file(&repo.draft_file(id))?;
        remove_file(&repo.draft_record_file(id))?;
    }
    Ok(report)
}

fn accept_one(repo: &Repo, id: &str, today: &str, state: &mut CatalogState) -> Result<()> {
    if !is_service_id(id) {
        return Err(CatalogError::new(format!("`{id}` is not a service id.")));
    }
    let path = repo.draft_file(id);
    if !path.is_file() {
        return Err(CatalogError::new(format!(
            "`{id}` has no draft. Run status for the drafts."
        )));
    }
    // A draft may have been edited in review, so it goes through the loader
    // and the same proof as a new one before it moves.
    let text = read_limited(&path, MAX_RESPONSE_BYTES)?;
    let name = format!("{id}.toml");
    let files = repo.service_files()?;
    let mut with_draft: Vec<(String, String)> = files
        .iter()
        .filter(|(file, _)| *file != name)
        .cloned()
        .collect();
    with_draft.push((name, text.clone()));
    let catalog = load_catalog(&with_draft)?;
    let mut guide = GuideFile::from_catalog(&catalog, id)
        .ok_or_else(|| CatalogError::new(format!("The draft for `{id}` names another id.")))?;
    guide.checked = Some(today.to_owned());
    // `apply` may have added a domain since the draft was written.
    if let Some(current) = repo.catalog()?.get(id) {
        for domain in &current.domains {
            if !guide.domains.contains(domain) {
                guide.domains.push(domain.clone());
            }
        }
    }
    let record = DraftRecord::read(repo, id)?;
    let shipped = guide.render(Some(&text))?;
    guide.prove_loads(&shipped, &files)?;
    write_file(&repo.service_file(id), &shipped)?;
    let sources = guide
        .sources
        .iter()
        .map(|source| hashed_source(&source.address, &record))
        .collect();
    state.service.insert(
        id.to_owned(),
        ServiceEntry {
            state: EntryState::Reviewed,
            rules: RULES,
            flag: String::new(),
            source: sources,
        },
    );
    Ok(())
}

/// The hash `apply` took. A source Ken changed in review has none yet, and
/// the next `check` gives it one.
fn hashed_source(address: &str, record: &DraftRecord) -> SourceEntry {
    let seen = record.sources.iter().find(|seen| seen.address == address);
    seen.cloned().unwrap_or_else(|| SourceEntry {
        address: address.to_owned(),
        hash: String::new(),
        changed: false,
    })
}
