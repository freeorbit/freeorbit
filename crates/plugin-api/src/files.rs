//! A file the user picked. The plugin sees the name and the size, and can
//! read the bytes. It does not see the path.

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
}
