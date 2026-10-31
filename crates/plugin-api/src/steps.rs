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
    /// Forget a file the user picked. The file on disk is left as it is.
    ForgetFile { key: String },
}
