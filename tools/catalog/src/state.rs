//! `catalog-state.toml`: what only this tool needs about each service. It sits
//! beside `data/services/`, not in it, so the loader does not ship it.

use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;

use dealphabet_degoogle_gmail::Catalog;
use serde::{Deserialize, Serialize};

use crate::cli::Report;
use crate::error::{CatalogError, Result};
use crate::repo::{write_if_changed, Repo};

/// The request format and guide rules in force. Raise it when a guide rule
/// changes, and every guide made under a lower number goes back in the queue.
pub const RULES: u32 = 1;

/// Whether a person has read the guide this entry describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EntryState {
    Draft,
    Reviewed,
}

/// A cited page and the hash of its text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceEntry {
    pub address: String,
    /// Empty when the page could not be read.
    pub hash: String,
    /// `check` saw a new hash. It stays until a new guide replaces the entry.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub changed: bool,
}

/// One service's line in the state file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServiceEntry {
    pub state: EntryState,
    pub rules: u32,
    /// The reason given to `flag`.
    pub flag: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub source: Vec<SourceEntry>,
}

impl ServiceEntry {
    /// The entry of a service with no history, made under today's rules.
    pub fn new(state: EntryState) -> Self {
        Self {
            state,
            rules: RULES,
            flag: String::new(),
            source: Vec::new(),
        }
    }
}

/// The whole file.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogState {
    #[serde(default)]
    pub service: BTreeMap<String, ServiceEntry>,
}

impl CatalogState {
    /// The file on disk, or an empty one, with an entry for every service in
    /// `catalog` and each entry's sources matched to its service file.
    pub fn load(repo: &Repo, catalog: &Catalog) -> Result<Self> {
        let path = repo.state_file();
        let mut state: Self = match fs::read_to_string(&path) {
            Ok(text) => toml::from_str(&text).map_err(|_| {
                CatalogError::new(format!(
                    "{} is not a valid state file. Restore it from git.",
                    path.display()
                ))
            })?,
            Err(err) if err.kind() == ErrorKind::NotFound => Self::default(),
            Err(_) => return Err(CatalogError::file("read", &path)),
        };
        state.fill(catalog);
        Ok(state)
    }

    fn fill(&mut self, catalog: &Catalog) {
        for service in catalog.services() {
            let entry = self
                .service
                .entry(service.id.clone())
                .or_insert_with(|| ServiceEntry::new(EntryState::Reviewed));
            let old = std::mem::take(&mut entry.source);
            entry.source = service
                .sources
                .iter()
                .map(|source| {
                    let same = old.iter().find(|seen| seen.address == source.address);
                    same.cloned().unwrap_or_else(|| SourceEntry {
                        address: source.address.clone(),
                        hash: String::new(),
                        changed: false,
                    })
                })
                .collect();
        }
    }

    /// Write the file if it changed. True when it was written.
    pub fn save(&self, repo: &Repo) -> Result<bool> {
        let text = toml::to_string(self)
            .map_err(|err| CatalogError::new(format!("The state would not write: {err}.")))?;
        write_if_changed(&repo.state_file(), &text)
    }
}

/// What `state` did.
#[derive(Debug, Serialize)]
pub struct StateReport {
    pub services: usize,
    pub written: bool,
}

impl Report for StateReport {
    fn plain(&self) -> String {
        let done = if self.written { "written" } else { "unchanged" };
        format!("catalog-state.toml: {} services, {done}\n", self.services)
    }
}

/// Create the state file, or add the service files it lacks.
pub fn create(repo: &Repo) -> Result<StateReport> {
    let catalog = repo.catalog()?;
    let state = CatalogState::load(repo, &catalog)?;
    Ok(StateReport {
        services: state.service.len(),
        written: state.save(repo)?,
    })
}
