//! A file the user picked. The plugin sees the name and the size, and can
//! read the bytes. It does not see the path.
//!
//! A save target is a place the user picked in a save dialog: one file, or
//! one folder. The plugin can write there and nowhere else, and it does not
//! see the path either.
//!
//! A write to a save target goes to a private `.part` file beside it. The
//! target is replaced only by [`ApprovedFiles::commit`], so a failed or
//! cancelled write never leaves a partial file in its place (R-GM-198,
//! D-GM-102, D-DR-052).

use std::fs::File;

use crate::error::PluginError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovedFile {
    pub name: String,
    pub bytes: u64,
    /// 1 for a single archive. More when the picked file is one numbered part
    /// and the other parts are in the same folder.
    pub parts: u32,
    /// The file is no longer where the user picked it: moved or deleted. The
    /// name is kept so the plugin can say which file, and the size is 0.
    pub missing: bool,
}

pub trait ApprovedFiles: Send + Sync {
    fn info(&self, plugin_id: &str, key: &str) -> Result<Option<ApprovedFile>, PluginError>;

    /// Read-only handles, in part order. Empty when nothing is picked.
    fn open(&self, plugin_id: &str, key: &str) -> Result<Vec<File>, PluginError>;

    /// Open the save target's `.part` file for writing. `append` keeps what
    /// an earlier, uncommitted write left there, otherwise it starts empty.
    /// The target itself is untouched until [`Self::commit`].
    fn create(&self, plugin_id: &str, key: &str, append: bool) -> Result<File, PluginError>;

    /// Open the `.part` of one file inside the save target folder. `name` is
    /// a plain file name: a separator or `..` is refused.
    fn create_in(&self, plugin_id: &str, key: &str, name: &str) -> Result<File, PluginError>;

    /// Replace the target with its complete `.part`, in one rename. `name` is
    /// the file inside a folder target, as given to [`Self::create_in`].
    fn commit(&self, plugin_id: &str, key: &str, name: Option<&str>) -> Result<(), PluginError>;

    /// Remove the `.part` after a failed or cancelled write. The target stays
    /// as it was. Nothing to remove is not an error.
    fn discard(&self, plugin_id: &str, key: &str, name: Option<&str>) -> Result<(), PluginError>;
}
