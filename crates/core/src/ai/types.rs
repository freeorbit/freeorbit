//! The assistant's state, shared by chat, proposals, and tools.

use std::path::PathBuf;

use crate::ai::chat::ModelRequest;
use crate::ai::mask::{Masks, PlaceholderChange};
use crate::ai::proposal::Steps;
use crate::ai::tool_uses::ToolGap;
use freeorbit_plugin_api::{AssistantProposal, AssistantTopic};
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
    /// As the user sees it: their own words, and an answer filled in.
    pub text: String,
    /// As the model sees it, with the details as placeholders, when any were
    /// masked. Never shown, and gone with the conversation.
    #[serde(skip)]
    pub(crate) sent: Option<String>,
    /// How much of `sent` is filled into `text` for good, as a reply streams.
    #[serde(skip)]
    pub(crate) filled: Filled,
}

/// The part of a streamed reply already filled in: bytes of the masked text,
/// and of the shown text they became. Only the rest is filled at each chunk
/// (PERF-009).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Filled {
    pub(crate) sent: usize,
    pub(crate) text: usize,
}

impl ChatLine {
    /// A line said by one side, not yet sent masked.
    pub(crate) fn new(speaker: Speaker, text: String) -> Self {
        Self {
            speaker,
            text,
            sent: None,
            filled: Filled::default(),
        }
    }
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
    /// The user's tools called for this, in order.
    pub tools: Vec<String>,
    /// A tool has been sent something, even if it has not answered yet.
    pub tool_in_use: bool,
    /// How many pages a tool read for it.
    pub pages_read: u32,
    /// Why no tool was called, if none was.
    pub gap: ToolGap,
    /// A step waiting for the user's yes.
    pub asking: Option<ToolAsk>,
    pub view: Option<AssistantProposal>,
    /// The reply came, and could not be read as a proposal.
    pub unreadable: bool,
}

/// A tool step on Ask each time: exactly what would be sent, and to where.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ToolAsk {
    /// The plugin's words for the step, such as "Search the web".
    pub label: String,
    pub tool: String,
    pub server: String,
    pub sending: Vec<String>,
    /// The plugin's words for where its data comes from, such as "your
    /// mail"; empty when it gave none (ARCH-008).
    pub data_from: String,
}

/// A piece of text being written, apart from the conversation.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Type)]
pub struct DraftState {
    pub running: bool,
    /// What the draft is about, as the page named it. Empty when it takes none.
    pub subject: String,
    /// What the user asked to change, when the draft came from the panel's box.
    pub asked: Option<String>,
    /// The whole text, once it has finished. A reply cut short leaves none.
    pub text: Option<String>,
    pub problem: Option<String>,
    /// The placeholders the text did not keep as they were sent (DR-20.8).
    pub placeholders: Vec<PlaceholderChange>,
}

/// A draft being written: its details as placeholders, and the text sent.
#[derive(Debug, Clone, Default)]
pub(crate) struct DraftRun {
    pub(crate) masks: Masks,
    pub(crate) sent: String,
}

/// One plugin's assistant state, held in memory only.
#[derive(Default)]
pub(crate) struct Held {
    pub(crate) chat: ChatState,
    /// The action and subject behind the topic, to read it afresh for each question.
    pub(crate) topic_source: Option<(String, String)>,
    pub(crate) draft: DraftState,
    /// The topic's details as placeholders, made again at each question and
    /// kept to fill in the answer to it (SEC-092).
    pub(crate) masks: Masks,
    /// What a running draft sent, to fill in and check its text (ERR-063).
    pub(crate) draft_run: Option<DraftRun>,
    /// Counts the times the assistant was turned off. A reply asked for
    /// before the last one is dropped when it comes (R-DR-122).
    pub(crate) turn: u64,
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
    /// The pages a tool read, so the plugin can keep only those as sources.
    pub(crate) read: Vec<String>,
    /// Steps waiting for the user's yes.
    pub(crate) parked: Option<(ModelRequest, Steps)>,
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
    /// Claude, with the key from the keychain and where its spend is counted.
    Claude {
        key: String,
        spend: crate::ai::claude::spend::SpendLog,
    },
}
