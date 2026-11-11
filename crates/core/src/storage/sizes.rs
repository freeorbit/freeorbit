//! How much a folder holds, and how a size reads on screen.

use std::fs;
use std::path::Path;

use crate::error::CoreError;

/// A short size, or an empty string when there is nothing stored. Sizes count
/// in thousands, as a download page does, so a model reads the same everywhere.
pub fn format_bytes(bytes: u64) -> String {
    if bytes == 0 {
        return String::new();
    }
    if bytes < 1000 {
        return format!("{bytes} B");
    }
    let kb = bytes as f64 / 1000.0;
    if kb < 1000.0 {
        return format!("{} KB", kb.round() as u64);
    }
    let mb = kb / 1000.0;
    if mb >= 1000.0 {
        return format!("{:.1} GB", mb / 1000.0);
    }
    if mb >= 10.0 {
        format!("{} MB", mb.round() as u64)
    } else {
        format!("{mb:.1} MB")
    }
}

/// Bytes in a folder and everything under it. Zero when the folder is gone.
pub fn dir_size(path: &Path) -> Result<u64, CoreError> {
    if !path.exists() {
        return Ok(0);
    }
    let mut total = 0;
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let meta = entry.metadata()?;
        if meta.is_dir() {
            total += dir_size(&entry.path())?;
        } else {
            total += meta.len();
        }
    }
    Ok(total)
}
