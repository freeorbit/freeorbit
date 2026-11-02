//! The assistant's state, shared by chat, proposals, and tools.

use std::path::PathBuf;

use dealphabet_plugin_api::{AssistantProposal, AssistantTopic};
use serde::Serialize;
use specta::Type;

/// One line of a conversation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum Speaker {
    You,
    Assistant,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ChatLine {
    pub speaker: Speaker,
    pub text: String,
}

/// A plugin's conversation, as the panel shows it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ChatState {
    pub lines: Vec<ChatLine>,
    pub replying: bool,
    pub problem: Option<String>,
    /// What the panel is about, set by a control in the plugin.
    pub topic: Option<AssistantTopic>,
    pub proposal: Option<ProposalState>,
    /// How many lines stayed behind when the chat moved to a cloud model. They
    /// stay on screen and are not sent.
    pub fresh_from: Option<u32>,
}

/// A proposal in the panel. It is held with the conversation, and ends with
/// the topic it belongs to.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProposalState {
    pub running: bool,
    /// How many lines of the conversation come before it.
    pub after_lines: u32,
    /// The user's tool, when one was called for this.
    pub tool: Option<String>,
    pub view: Option<AssistantProposal>,
    /// The reply came, and could not be read as a proposal.
    pub unreadable: bool,
}

/// A piece of text being written, apart from the conversation.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Type)]
pub struct DraftState {
    pub running: bool,
    /// The whole text, once it has finished. A reply cut short leaves none.
    pub text: Option<String>,
    pub problem: Option<String>,
}

/// One plugin's assistant state, held in memory only.
#[derive(Default)]
pub(crate) struct Held {
    pub(crate) chat: ChatState,
    /// The tool and subject behind the topic, to read it afresh for each question.
    pub(crate) topic_source: Option<(String, String)>,
    pub(crate) draft: DraftState,
    /// The mark a move replaced, put back if the chat moves back.
    pub(crate) earlier_fresh: Option<u32>,
    pub(crate) proposal: HeldProposal,
    /// The cloud address the last question went to. None for a local model.
    pub(crate) sent_to: Option<String>,
    /// The random id a service sees for this conversation.
    pub(crate) session: Option<String>,
}

/// What a proposal in the panel rests on.
#[derive(Default)]
pub(crate) struct HeldProposal {
    /// The reply. Only this is saved, never what a page sends.
    pub(crate) reply: Option<String>,
    /// What the user's tool returned, so the plugin can keep only the sources
    /// it really gave.
    pub(crate) tool_text: Option<String>,
}

impl Held {
    /// Drop the proposal and everything it rests on.
    pub(crate) fn end_proposal(&mut self) {
        self.chat.proposal = None;
        self.proposal = HeldProposal::default();
    }
}

/// Where a question goes.
pub(crate) enum Target {
    /// An Ollama server, and the name of a model on it.
    Ollama { address: String, model: String },
    /// A downloaded model, which the app runs itself.
    Downloaded {
        model_id: String,
        server: PathBuf,
        file: PathBuf,
    },
    /// A cloud service, with the key from the keychain.
    Cloud {
        address: String,
        model: String,
        key: String,
    },
}
