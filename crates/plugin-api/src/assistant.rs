//! What a plugin gives the assistant for one of its tools. A tool is started
//! by a control the user pressed, and adds exactly what its story allows. The
//! model calls nothing, and no reply can start a tool.

use serde::Serialize;
use specta::Type;

/// What the panel is about, and the plugin data that goes with each question.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AssistantTopic {
    /// Follows "About:", such as "the providers on screen".
    pub label: String,
    /// What the question box says.
    pub placeholder: String,
    /// A fixed line under the answers, in the plugin's words and not a model's.
    pub note: String,
    /// Questions the user can send with one press.
    pub prompts: Vec<String>,
    /// The data the assistant sees. The panel shows it under what the helper is told.
    pub context: String,
}

/// A one-off piece of text to write, kept out of the conversation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssistantDraft {
    pub instructions: String,
    pub request: String,
}
