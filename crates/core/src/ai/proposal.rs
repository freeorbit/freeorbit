//! A structured proposal from a pressed button (GM-29, APP-32). The app calls
//! the user's tool once, if one is connected, and a model writes a reply with
//! what came back as data. The plugin reads the reply, and stores it only when
//! the user presses Save.

use serde_json::json;

use crate::ai::chat::{Ask, DATA_NOTE};
use crate::ai::tool_server::ToolCall;
use crate::ai::types::{ChatLine, Held, ProposalState, Speaker};
use crate::{Core, CoreError};

/// Call the tool, ask the model, and leave the reply for the panel. A tool
/// that fails ends it there, so a model never answers in its place.
fn run_proposal(mut ask: Ask, call: Option<ToolCall>, service: String) {
    if let Some(call) = call {
        match call.run(&service) {
            Ok(text) => {
                let data = format!("{DATA_NOTE}\n\n{text}");
                let plugin_id = ask.plugin_id.clone();
                let kept = ask
                    .chats
                    .with(&plugin_id, |held| held.proposal.tool_text = Some(text));
                if let Err(err) = kept {
                    ask.chats
                        .finish_proposal(&plugin_id, String::new(), Some(err.to_string()));
                    return;
                }
                ask.messages
                    .insert(2, json!({ "role": "system", "content": data }));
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
        action_id: &str,
        subject: &str,
    ) -> Result<(), CoreError> {
        self.require_action(plugin_id, action_id)?;
        let refused = || CoreError::Refused("This helper cannot do that.".into());
        let topic = self
            .read_topic(plugin_id, action_id, subject)?
            .ok_or_else(refused)?;
        let ctx = self.context(plugin_id)?;
        let ask = self
            .plugin(plugin_id)?
            .assistant_proposal_ask(&ctx, action_id, subject)?
            .ok_or_else(refused)?;
        let target = self.chat_target(plugin_id)?;
        let call = self.tool_call()?;
        let tool = call.as_ref().map(|call| call.tool.clone());
        let started = self.chats.with(plugin_id, |held| {
            if held.chat.replying {
                return false;
            }
            held.chat.topic = Some(topic);
            held.topic_source = Some((action_id.to_owned(), subject.to_owned()));
            held.end_proposal();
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
        let messages = vec![
            json!({ "role": "system", "content": ask.instructions }),
            json!({ "role": "system", "content": format!("{DATA_NOTE}\n\n{}", ask.request) }),
            json!({ "role": "user", "content": ask.asked }),
        ];
        let service = ask.service;
        self.ask(plugin_id, target, messages, true)
            .start("dealphabet-proposal", move |work| {
                run_proposal(work, call, service)
            })
    }

    /// Read a finished reply for the panel, through the plugin each time, so a
    /// guide saved elsewhere since then shows in Save.
    pub(crate) fn read_proposal(&self, plugin_id: &str) -> Result<(), CoreError> {
        let held = self.chats.with(plugin_id, |held| {
            let found = held.proposal.reply.clone().zip(held.topic_source.clone());
            (found, held.proposal.tool_text.clone())
        })?;
        let (Some((reply, (action_id, subject))), tool_text) = held else {
            return Ok(());
        };
        let ctx = self.context(plugin_id)?;
        let view = self.plugin(plugin_id)?.assistant_read_proposal(
            &ctx,
            &action_id,
            &subject,
            &reply,
            tool_text.as_deref(),
        )?;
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
        let (reply, source, view, tool_text) = self.chats.with(plugin_id, |held| {
            let view = held.chat.proposal.as_ref().and_then(|p| p.view.clone());
            let reply = held.proposal.reply.clone();
            (
                reply,
                held.topic_source.clone(),
                view,
                held.proposal.tool_text.clone(),
            )
        })?;
        let (Some(reply), Some((action_id, subject)), Some(view), tool_text) =
            (reply, source, view, tool_text)
        else {
            return Err(refused());
        };
        self.require_action(plugin_id, &action_id)?;
        if view.replaces_own && !replace {
            return Err(CoreError::Refused(
                "Confirm that this replaces your guide.".into(),
            ));
        }
        let ctx = self.context(plugin_id)?;
        self.plugin(plugin_id)?.assistant_save_proposal(
            &ctx,
            &action_id,
            &subject,
            &reply,
            tool_text.as_deref(),
        )?;
        self.chats.with(plugin_id, Held::end_proposal)
    }
}
