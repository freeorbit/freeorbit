//! What a plugin asks core to do. The plugin decides, and core carries it out
//! in order, so the rule stays where the plugin's tests can reach it.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreStep {
    /// Stop this plugin's job of this kind and drop its row.
    DeleteJob { kind: String },
    /// Start this plugin's job of this kind.
    StartJob {
        kind: String,
        title: String,
        part: String,
    },
    /// Run a piece of the plugin's own work at this point in the order.
    Plugin { step: String },
    /// Forget a file the user picked. The file on disk is left as it is.
    ForgetFile { key: String },
    /// Take one chosen file off a key's list. The file on disk is left as it is.
    RemoveFile { key: String, entry: u32 },
}
