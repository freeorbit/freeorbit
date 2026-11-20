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

/// One file the user chose under a key. A key holds an ordered list of them
/// (D-APP-083): a Takeout comes as several files, chosen one by one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovedFile {
    /// Its number, never used again for another file.
    pub entry: u32,
    pub name: String,
    pub bytes: u64,
    /// The export it belongs to, from its name: `takeout-<stamp>` for
    /// `takeout-<stamp>-1-002.zip`. A name with no part number is its own
    /// export (D-GM-159).
    pub export: String,
    /// The set within the export, such as 1 for `-1-002.zip`. None when the
    /// name has no set number.
    pub set: Option<u32>,
    /// The part number, such as 2 for `-002.zip`. None for a name without one.
    pub part: Option<u32>,
    /// The file is no longer where the user picked it: moved or deleted. The
    /// name is kept so the plugin can say which file, and the size is 0.
    pub missing: bool,
}

/// A file of a chosen file's export that sits beside it, not chosen yet. The
/// plugin can offer it, and core adds it only when the user says (D-GM-153).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferedFile {
    pub name: String,
    pub bytes: u64,
}

pub trait ApprovedFiles: Send + Sync {
    /// The first file chosen under the key, for a key that holds one.
    fn info(&self, plugin_id: &str, key: &str) -> Result<Option<ApprovedFile>, PluginError>;

    /// Every file chosen under the key, in the order they were chosen.
    fn list(&self, plugin_id: &str, key: &str) -> Result<Vec<ApprovedFile>, PluginError>;

    /// Read-only handles to every file under the key, in list order. Empty
    /// when nothing is chosen.
    fn open(&self, plugin_id: &str, key: &str) -> Result<Vec<File>, PluginError>;

    /// Read-only handles to the named entries, in the order given.
    fn open_entries(
        &self,
        plugin_id: &str,
        key: &str,
        entries: &[u32],
    ) -> Result<Vec<File>, PluginError>;

    /// The chosen files' exports' other files beside them, not chosen yet.
    fn offered(&self, plugin_id: &str, key: &str) -> Result<Vec<OfferedFile>, PluginError>;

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
