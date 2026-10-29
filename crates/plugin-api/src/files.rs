//! A file the user picked. The plugin sees the name and the size, and can
//! read the bytes. It does not see the path.
//!
//! A save target is a place the user picked in a save dialog: one file, or
//! one folder. The plugin can write there and nowhere else, and it does not
//! see the path either.

use std::fs::File;

use crate::error::PluginError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovedFile {
    pub name: String,
    pub bytes: u64,
    /// 1 for a single archive. More when the picked file is one numbered part
    /// and the other parts are in the same folder.
    pub parts: u32,
}

pub trait ApprovedFiles: Send + Sync {
    fn info(&self, plugin_id: &str, key: &str) -> Result<Option<ApprovedFile>, PluginError>;

    /// Read-only handles, in part order. Empty when nothing is picked.
    fn open(&self, plugin_id: &str, key: &str) -> Result<Vec<File>, PluginError>;

    /// Open the save target file for writing. `append` keeps what is there,
    /// otherwise the file is emptied first.
    fn create(&self, plugin_id: &str, key: &str, append: bool) -> Result<File, PluginError>;

    /// Create one file inside the save target folder. `name` is a plain file
    /// name: a separator or `..` is refused.
    fn create_in(&self, plugin_id: &str, key: &str, name: &str) -> Result<File, PluginError>;
}
