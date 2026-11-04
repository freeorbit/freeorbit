//! `flag`: put one guide back in the queue by hand.

use serde::Serialize;

use crate::cli::Report;
use crate::error::{CatalogError, Result};
use crate::repo::Repo;
use crate::state::CatalogState;

/// A flag reason reaches the model in the request, so it stays short.
const MAX_REASON: usize = 200;

/// What `flag` did.
#[derive(Debug, Serialize)]
pub struct FlagReport {
    pub id: String,
    pub flag: String,
}

impl Report for FlagReport {
    fn plain(&self) -> String {
        format!("{} flagged: {}\n", self.id, self.flag)
    }
}

/// Set a service's flag. It reaches the model, so it may not hold an address.
pub fn flag(repo: &Repo, id: &str, reason: &str) -> Result<FlagReport> {
    let reason = reason.trim();
    if reason.is_empty() || reason.chars().count() > MAX_REASON {
        return Err(CatalogError::new(format!(
            "Give a reason of 1 to {MAX_REASON} characters."
        )));
    }
    if reason.contains('@') {
        return Err(CatalogError::new(
            "A reason goes to the model, so write it without an address.",
        ));
    }
    let catalog = repo.catalog()?;
    let mut state = CatalogState::load(repo, &catalog)?;
    let entry = state
        .service
        .get_mut(id)
        .ok_or_else(|| CatalogError::new(format!("No service `{id}`. Run status for the list.")))?;
    entry.flag = reason.to_owned();
    state.save(repo)?;
    Ok(FlagReport {
        id: id.to_owned(),
        flag: reason.to_owned(),
    })
}
