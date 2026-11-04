//! What `apply` keeps beside a draft for `accept`: its pages' hashes and the
//! model's notes. It stays in the gitignored cache with the draft.

use serde::{Deserialize, Serialize};

use crate::error::{CatalogError, Result};
use crate::repo::{read_limited, write_file, Repo};
use crate::response::MAX_RESPONSE_BYTES;
use crate::state::SourceEntry;

/// The record of one draft.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DraftRecord {
    pub sources: Vec<SourceEntry>,
    pub notes: String,
}

impl DraftRecord {
    /// Write the record for a draft.
    pub fn write(&self, repo: &Repo, id: &str) -> Result<()> {
        let path = repo.draft_record_file(id);
        let text =
            serde_json::to_string_pretty(self).map_err(|_| CatalogError::file("write", &path))?;
        write_file(&path, &text)
    }

    /// Read a draft's record.
    pub fn read(repo: &Repo, id: &str) -> Result<Self> {
        let path = repo.draft_record_file(id);
        let text = read_limited(&path, MAX_RESPONSE_BYTES)?;
        serde_json::from_str(&text).map_err(|_| {
            CatalogError::new(format!(
                "{} is not valid. Run plan and apply again for `{id}`.",
                path.display()
            ))
        })
    }
}
