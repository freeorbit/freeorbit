//! What a plugin gives the assistant for one of its actions. An action is started
//! by a control the user pressed, and adds exactly what its story allows. The
//! model calls nothing, and no reply can start an action.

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
    /// A fixed warning shown before anything is asked, in the plugin's words.
    pub warning: Option<String>,
    /// The question box asks for this action's text to be rewritten in the
    /// user's words, through `assistant_draft`, instead of asking a question.
    pub rewrites: bool,
}

/// A personal detail an action's text may hold. The app sends `token` to the
/// model in its place, and fills the value back into what comes back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Masked {
    /// Plain words in square brackets, such as `[MY NAME]` (D-DR-065).
    pub token: String,
    pub value: String,
    /// What it is, in the plugin's words, such as "your name".
    pub detail: String,
    /// Each word also goes as a placeholder of its own, as a first name
    /// written alone would (SEC-091).
    pub words: bool,
}

/// A one-off piece of text to write, kept out of the conversation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssistantDraft {
    pub instructions: String,
    pub request: String,
}

/// A structured proposal to ask for. The app calls the user's tool with
/// `service`, if one is connected, and a model writes the reply.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProposalAsk {
    /// What the user pressed, as the panel shows it.
    pub asked: String,
    /// What goes to a search tool, and nothing else from the plugin does.
    pub search: String,
    /// How many of the results a read tool may open.
    pub read_limit: u32,
    /// Where the plugin's data comes from, such as "your mail", for the
    /// line that says nothing else from it goes to a tool (ARCH-008).
    pub data_from: String,
    pub instructions: String,
    pub request: String,
}

/// A link in a proposal, split so the panel can show the whole address with
/// the host picked out. It does not open from the panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProposalLink {
    pub label: String,
    pub before: String,
    pub host: String,
    pub after: String,
    /// The plugin's own check found this address off the expected sites.
    pub marked: bool,
    /// Save leaves this link out.
    pub left_out: bool,
}

/// One section of a proposal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProposalSection {
    pub heading: String,
    pub text: Option<String>,
    pub steps: Vec<String>,
    pub links: Vec<ProposalLink>,
}

/// A model's reply, read into a proposal the user can save.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AssistantProposal {
    /// The service's name, as the panel's fixed lines use it.
    pub subject: String,
    pub sections: Vec<ProposalSection>,
    /// Only pages the connected tool returned.
    pub sources: Vec<ProposalLink>,
    pub wording: ProposalWording,
}

/// The plugin's own words around a proposal, so the shell and core carry
/// none of any plugin's (ARCH-008).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProposalWording {
    /// The Save button, such as "Save as my guide".
    pub save: String,
    /// The line under Save, such as what saving leaves as it was.
    pub note: String,
    /// Save would replace something the user wrote, so it asks this first.
    pub replace: Option<ProposalReplace>,
    /// The mark on a link off the expected sites, such as "Not a domain from
    /// your mail" (ARCH-008).
    pub marked: String,
}

/// What Save asks before it replaces something the user wrote.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProposalReplace {
    pub title: String,
    /// One paragraph each: what goes, and whether it can be brought back.
    pub lines: Vec<String>,
    /// The button that replaces, and the one that keeps what the user wrote.
    pub confirm: String,
    pub keep: String,
}
