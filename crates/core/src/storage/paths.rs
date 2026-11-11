//! Where the data folder keeps each database and each plugin's files.

use std::fs;
use std::path::{Path, PathBuf};

use crate::error::CoreError;

/// The app's database file.
pub fn app_db_path(data_dir: &Path) -> PathBuf {
    data_dir.join("app.sqlite")
}

/// A plugin's own folder, which holds its database and its files.
pub fn plugin_dir(data_dir: &Path, plugin_id: &str) -> PathBuf {
    data_dir.join("plugins").join(plugin_id)
}

/// A plugin's database file.
pub fn plugin_db_path(data_dir: &Path, plugin_id: &str) -> PathBuf {
    plugin_dir(data_dir, plugin_id).join("plugin.sqlite")
}

/// Delete a plugin's data folder. It is fine if there is none.
pub fn remove_plugin_dir(data_dir: &Path, plugin_id: &str) -> Result<(), CoreError> {
    let dir = plugin_dir(data_dir, plugin_id);
    if dir.exists() {
        fs::remove_dir_all(dir)?;
    }
    Ok(())
}

/// Whether a name is one plain file name, so joining it to a folder stays
/// inside it: not empty, no folder separator, not `.` or `..`, and no NUL.
pub fn plain_file_name(name: &str) -> bool {
    !name.is_empty() && !name.contains(['/', '\\', '\0']) && name != "." && name != ".."
}

#[cfg(test)]
mod names {
    #[test]
    fn a_plain_file_name_stays_inside_its_folder() {
        assert!(super::plain_file_name("test-secrets.json"));
        for bad in ["", ".", "..", "a/b", "a\\b", "../x", "a\0b"] {
            assert!(!super::plain_file_name(bad), "{bad:?}");
        }
    }
}
