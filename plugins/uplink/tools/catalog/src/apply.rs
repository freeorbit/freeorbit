//! `apply`: turn the responses waiting into drafts, and add new domains. A
//! draft sits in the cache, so nothing here can ship an unread guide. A
//! response that fails stays in the queue with its reason, and no file changes.

use serde::Serialize;

use freeorbit_uplink::{Catalog, Category, TaskGuide, TaskId};

use crate::checks::{check_response, CheckedResponse, Subject};
use crate::cli::Report;
use crate::draft::DraftRecord;
use crate::error::{CatalogError, Result};
use crate::pages::Pages;
use crate::repo::{is_service_id, read_limited, remove_file, write_file, Repo};
use crate::request::Request;
use crate::response::{Response, MAX_RESPONSE_BYTES};
use crate::service_file::GuideFile;
use crate::state::{CatalogState, EntryState, ServiceEntry};
use crate::status::{assess, Assessment, Reason};

/// One id that did not pass, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Failure {
    pub id: String,
    pub reason: String,
}

/// A guide waiting for Ken.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DraftWritten {
    pub id: String,
    pub unchanged: bool,
    pub notes: String,
}

/// What `apply` did.
#[derive(Debug, Default, Serialize)]
pub struct ApplyReport {
    /// Services whose file gained a domain or address, with no model.
    pub domains_added: Vec<String>,
    /// New newsletters given a draft file with no guide, and no model, for
    /// Ken to accept in Review (decided 2026-11-07).
    pub filed: Vec<String>,
    pub drafts: Vec<DraftWritten>,
    pub failed: Vec<Failure>,
}

impl Report for ApplyReport {
    fn plain(&self) -> String {
        let mut out = String::new();
        for id in &self.filed {
            out.push_str(&format!(
                "{id}: a newsletter, kept as a draft with no guide for step 4\n"
            ));
        }
        for id in &self.domains_added {
            out.push_str(&format!("{id}: new domains added to its file\n"));
        }
        for draft in &self.drafts {
            out.push_str(&format!(
                "{}: passed its checks, kept as a draft for step 4\n",
                draft.id
            ));
        }
        for failure in &self.failed {
            out.push_str(&format!(
                "{}: failed its checks: {}\n",
                failure.id, failure.reason
            ));
        }
        out
    }

    fn failure(&self) -> Option<String> {
        (!self.failed.is_empty()).then(|| {
            format!(
                "{} answers failed their checks and wait in the queue. Ask again with x on step 2, or fix or delete each file, then run apply or plan.",
                self.failed.len()
            )
        })
    }
}

/// Add new domains, then check each response and write its draft.
pub fn apply(repo: &Repo, pages: &dyn Pages, today: &str) -> Result<ApplyReport> {
    let mut report = ApplyReport::default();
    add_domains(repo, today, &mut report)?;
    file_newsletters(repo, today, &mut report)?;
    let catalog = repo.catalog()?;
    let mut state = CatalogState::load(repo, &catalog)?;
    let files = repo.service_files()?;
    let mut done = Vec::new();
    for id in repo.response_ids()? {
        match draft_one(repo, &id, &catalog, pages, &files, &mut state, today) {
            Ok(draft) => {
                report.drafts.push(draft);
                done.push(id);
            }
            Err(reason) => report.failed.push(failure(id, &reason)),
        }
    }
    state.save(repo)?;
    // Last, so a run that stops above is simply run again.
    for id in done {
        remove_file(&repo.response_file(&id))?;
        remove_file(&repo.request_file(&id))?;
    }
    Ok(report)
}

fn failure(id: String, reason: &CatalogError) -> Failure {
    Failure {
        id,
        reason: reason.to_string(),
    }
}

fn request_of(repo: &Repo, id: &str) -> Result<Request> {
    let path = repo.request_file(id);
    let text = read_limited(&path, MAX_RESPONSE_BYTES)
        .map_err(|_| CatalogError::new("It has no request. Run plan, then answer again."))?;
    serde_json::from_str(&text)
        .map_err(|_| CatalogError::new("Its request is not valid. Delete it and run plan."))
}

/// Check one response and write its draft. Nothing is written until every
/// check has passed.
fn draft_one(
    repo: &Repo,
    id: &str,
    catalog: &Catalog,
    pages: &dyn Pages,
    files: &[(String, String)],
    state: &mut CatalogState,
    today: &str,
) -> Result<DraftWritten> {
    if !is_service_id(id) {
        return Err(CatalogError::new("Its file name is not a service id."));
    }
    let request = request_of(repo, id)?;
    let text = read_limited(&repo.response_file(id), MAX_RESPONSE_BYTES)?;
    let response = Response::parse(&text)
        .map_err(|err| CatalogError::new(format!("It does not fit the response shape: {err}.")))?;
    let current = GuideFile::from_catalog(catalog, id);
    // An old request names no tasks: it asked all four.
    let asked: Vec<String> = if request.tasks.is_empty() {
        TaskId::ALL
            .iter()
            .map(|task| task.id().to_owned())
            .collect()
    } else {
        request.tasks.clone()
    };
    let subject = Subject {
        id,
        domains: current
            .as_ref()
            .map_or(&request.domains, |guide| &guide.domains),
        current: current.as_ref(),
        decided: request.category.as_deref(),
        asked: &asked,
    };
    let passed = check_response(&response, subject, pages)?;
    let guide = draft_guide(id, current, &request, &passed, today);
    write_draft(repo, &guide, &passed, &response, files, state)?;
    Ok(DraftWritten {
        id: id.to_owned(),
        unchanged: response.unchanged,
        notes: response.notes,
    })
}

fn draft_guide(
    id: &str,
    current: Option<GuideFile>,
    request: &Request,
    passed: &CheckedResponse,
    today: &str,
) -> GuideFile {
    let mut guide = current.unwrap_or_else(|| GuideFile {
        id: id.to_owned(),
        name: request.name.trim().to_owned(),
        category: passed.category.clone(),
        domains: request.domains.clone(),
        addresses: Vec::new(),
        checked: None,
        sources: Vec::new(),
        sections: Vec::new(),
        tasks: Vec::new(),
        suggested: None,
        help: None,
    });
    guide.sections = passed.sections.clone();
    guide.sources = passed.sources.clone();
    guide.checked = Some(today.to_owned());
    // Each covered task was checked today, against its own pages (GM-16).
    guide.tasks = passed
        .tasks
        .iter()
        .map(|(task, answer)| {
            let dated = match answer {
                TaskGuide::Covered {
                    sections, sources, ..
                } => TaskGuide::Covered {
                    sections: sections.clone(),
                    sources: sources.clone(),
                    checked: Some(today.to_owned()),
                },
                TaskGuide::NotCovered => TaskGuide::NotCovered,
            };
            (*task, dated)
        })
        .collect();
    // The suggestion comes from the category, as the app's fallback does
    // (decided 2026-11-07). Ken can change it in review.
    guide.suggested = Category::parse(&guide.category)
        .and_then(|category| freeorbit_uplink::suggested_task(None, category));
    guide.help = passed.help.clone().or(guide.help.take());
    guide
}

fn write_draft(
    repo: &Repo,
    guide: &GuideFile,
    passed: &CheckedResponse,
    response: &Response,
    files: &[(String, String)],
    state: &mut CatalogState,
) -> Result<()> {
    let name = format!("{}.toml", guide.id);
    let old = files.iter().find(|(file, _)| *file == name);
    let text = guide.render(old.map(|(_, text)| text.as_str()))?;
    guide.prove_loads(&text, files)?;
    write_file(&repo.draft_file(&guide.id), &text)?;
    let record = DraftRecord {
        sources: passed.hashes.clone(),
        notes: response.notes.clone(),
    };
    record.write(repo, &guide.id)?;
    state
        .service
        .entry(guide.id.clone())
        .or_insert_with(|| ServiceEntry::new(EntryState::Draft))
        .state = EntryState::Draft;
    Ok(())
}

/// Add what approved candidates name to their service files. It needs no
/// model, and no guide text changes, so it goes straight in.
fn add_domains(repo: &Repo, today: &str, report: &mut ApplyReport) -> Result<()> {
    let candidates = repo.approved_candidates()?;
    if candidates.is_empty() {
        return Ok(());
    }
    let catalog = repo.catalog()?;
    let state = CatalogState::load(repo, &catalog)?;
    let rows = assess(repo, &catalog, &state, &candidates, today);
    let lacking = rows
        .iter()
        .filter(|row| !row.domains.is_empty() || !row.addresses.is_empty());
    for row in lacking {
        if let Some(guide) = GuideFile::from_catalog(&catalog, &row.id) {
            match add_to_file(repo, guide, row) {
                Ok(()) => report.domains_added.push(row.id.clone()),
                Err(reason) => report.failed.push(failure(row.id.clone(), &reason)),
            }
        }
    }
    Ok(())
}

/// Give each new newsletter a draft service file: its name, domains, and
/// category, with no guide, since its Unsubscribe link comes from the user's
/// own mail (GM-16). It needs no model, and Ken accepts it in Review.
fn file_newsletters(repo: &Repo, today: &str, report: &mut ApplyReport) -> Result<()> {
    let candidates = repo.approved_candidates()?;
    if candidates.is_empty() {
        return Ok(());
    }
    let catalog = repo.catalog()?;
    let state = CatalogState::load(repo, &catalog)?;
    let rows = assess(repo, &catalog, &state, &candidates, today);
    let new_newsletters = rows.iter().filter(|row| {
        row.category == Some(Category::Newsletters)
            && row.reasons.contains(&Reason::NoFile)
            && row.state != crate::status::ServiceState::Draft
    });
    let mut state = state;
    for row in new_newsletters {
        let guide = GuideFile {
            id: row.id.clone(),
            name: row.name.trim().to_owned(),
            category: Category::Newsletters.id().to_owned(),
            domains: row.domains.clone(),
            addresses: Vec::new(),
            checked: None,
            sources: Vec::new(),
            sections: Vec::new(),
            tasks: Vec::new(),
            suggested: None,
            help: None,
        };
        let filed = guide.render(None).and_then(|text| {
            guide.prove_loads(&text, &repo.service_files()?)?;
            write_file(&repo.draft_file(&guide.id), &text)?;
            DraftRecord {
                sources: Vec::new(),
                notes: "A newsletter: its file has no guide, and its Unsubscribe link comes from the user's mail.".to_owned(),
            }
            .write(repo, &guide.id)?;
            state
                .service
                .entry(guide.id.clone())
                .or_insert_with(|| ServiceEntry::new(EntryState::Draft))
                .state = EntryState::Draft;
            Ok(())
        });
        match filed {
            Ok(()) => report.filed.push(row.id.clone()),
            Err(reason) => report.failed.push(failure(row.id.clone(), &reason)),
        }
    }
    state.save(repo)?;
    Ok(())
}

fn add_to_file(repo: &Repo, mut guide: GuideFile, row: &Assessment) -> Result<()> {
    guide.domains.extend(row.domains.iter().cloned());
    guide.addresses.extend(row.addresses.iter().cloned());
    let files = repo.service_files()?;
    let name = format!("{}.toml", guide.id);
    let old = files.iter().find(|(file, _)| *file == name);
    let text = guide.render(old.map(|(_, text)| text.as_str()))?;
    guide.prove_loads(&text, &files)?;
    write_file(&repo.service_file(&guide.id), &text)
}
