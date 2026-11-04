//! The crate's error: one plain sentence that says what to do (CS-ERR).

use std::fmt;
use std::path::Path;

/// A failed command, as a sentence for the person or agent that ran it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogError(String);

pub type Result<T> = std::result::Result<T, CatalogError>;

impl CatalogError {
    /// An error with this sentence.
    pub fn new(sentence: impl Into<String>) -> Self {
        Self(sentence.into())
    }

    /// A file that could not be read or written.
    pub fn file(doing: &str, path: &Path) -> Self {
        Self(format!(
            "Could not {doing} {}. Check that the path exists and can be written to.",
            path.display()
        ))
    }
}

impl fmt::Display for CatalogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for CatalogError {}
