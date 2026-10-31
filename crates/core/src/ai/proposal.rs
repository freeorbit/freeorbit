//! A structured proposal from a pressed button (GM-29, APP-32). The app calls
//! the user's tool once, if one is connected, and a model writes a reply with
//! what came back as data. The plugin reads the reply, and stores it only when
//! the user presses Save.

use serde_json::json;

use crate::ai::chat::{Ask, ChatLine, ProposalState, Speaker, DATA_NOTE};
use crate::ai::tool_server::ToolCall;
use crate::{Core, CoreError};

/// Call the tool, ask the model, and leave the reply for the panel. A tool
/// that fails ends it there, so a model never answers in its place.
fn run_proposal(mut ask: Ask, call: Option<ToolCall>, service: String) {
    if let Some(call) = call {
        match call.run(&service) {
            Ok(text) => {
                let data = format!("{DATA_NOTE}\n\n{text}");
                ask.messages
                    .insert(1, json!({ "role": "system", "content": data }));
            }
            Err(problem) => {
                ask.chats
                    .finish_proposal(&ask.plugin_id, String::new(), Some(problem));
                return;
            }
        }
    }
    let (reply, problem) = ask.whole_reply();
    ask.chats.finish_proposal(&ask.plugin_id, reply, problem);
}

impl Core {
    /// Start a tool's proposal about `subject`. With no model, the panel opens
    /// on the topic and says what to do, as `ask_about` does.
    pub fn start_proposal(
        &self,
        plugin_id: &str,
        tool_id: &str,
        subject: &str,
    ) -> Result<(), CoreError> {
        self.require_tool(plugin_id, tool_id)?;
        let refused = || CoreError::Refused("This helper cannot do that.".into());
        let topic = self
            .read_topic(plugin_id, tool_id, subject)?
            .ok_or_else(refused)?;
        let ctx = self.context(plugin_id)?;
        let ask = self
            .plugin(plugin_id)?
            .assistant_proposal_ask(&ctx, tool_id, subject)?
            .ok_or_else(refused)?;
        let target = self.chat_target(plugin_id)?;
        let call = self.tool_call()?;
        let tool = call.as_ref().map(|call| call.tool.clone());
        let started = self.chats.with(plugin_id, |held| {
            if held.chat.replying {
                return false;
            }
            held.chat.topic = Some(topic);
            held.topic_source = Some((tool_id.to_owned(), subject.to_owned()));
            held.chat.proposal = None;
            held.proposal_reply = None;
            if target.is_none() {
                return true;
            }
            held.chat.problem = None;
            held.chat.lines.push(ChatLine {
                speaker: Speaker::You,
                text: ask.asked.clone(),
            });
            held.chat.replying = true;
            held.chat.proposal = Some(ProposalState {
                running: true,
                after_lines: held.chat.lines.len() as u32,
                tool,
                ..ProposalState::default()
            });
            true
        })?;
        if !started {
            return Err(CoreError::Refused("Wait for this reply to finish.".into()));
        }
        let Some(target) = target else {
            return Ok(());
        };
        let work = Ask {
            plugin_id: plugin_id.to_owned(),
            target,
            messages: vec![
                json!({ "role": "system", "content": ask.instructions }),
                json!({ "role": "user", "content": ask.request }),
            ],
            json_reply: true,
            chats: self.chats.clone(),
            runner: self.runner.clone(),
        };
        let service = ask.service;
        std::thread::Builder::new()
            .name("dealphabet-proposal".into())
            .spawn(move || run_proposal(work, call, service))?;
        Ok(())
    }

    /// Read a finished reply for the panel, through the plugin each time, so a
    /// guide saved elsewhere since then shows in Save.
    pub(crate) fn read_proposal(&self, plugin_id: &str) -> Result<(), CoreError> {
        let held = self.chats.with(plugin_id, |held| {
            held.proposal_reply.clone().zip(held.topic_source.clone())
        })?;
        let Some((reply, (tool_id, subject))) = held else {
            return Ok(());
        };
        let ctx = self.context(plugin_id)?;
        let view = self
            .plugin(plugin_id)?
            .assistant_read_proposal(&ctx, &tool_id, &subject, &reply)?;
        self.chats.with(plugin_id, |held| {
            if let Some(proposal) = held.chat.proposal.as_mut() {
                proposal.unreadable = view.is_none();
                proposal.view = view;
            }
        })
    }

    /// Store the proposal in the panel, as the user pressed Save. Replacing
    /// what they wrote needs their yes.
    pub fn save_proposal(&self, plugin_id: &str, replace: bool) -> Result<(), CoreError> {
        self.require_on(plugin_id)?;
        let refused = || CoreError::Refused("There is no proposal to save.".into());
        self.read_proposal(plugin_id)?;
        let (reply, source, view) = self.chats.with(plugin_id, |held| {
            let view = held.chat.proposal.as_ref().and_then(|p| p.view.clone());
            (held.proposal_reply.clone(), held.topic_source.clone(), view)
        })?;
        let (Some(reply), Some((tool_id, subject)), Some(view)) = (reply, source, view) else {
            return Err(refused());
        };
        self.require_tool(plugin_id, &tool_id)?;
        if view.replaces_own && !replace {
            return Err(CoreError::Refused(
                "Confirm that this replaces your guide.".into(),
            ));
        }
        let ctx = self.context(plugin_id)?;
        self.plugin(plugin_id)?
            .assistant_save_proposal(&ctx, &tool_id, &subject, &reply)?;
        self.chats.with(plugin_id, |held| {
            held.chat.proposal = None;
            held.proposal_reply = None;
        })
    }
}
