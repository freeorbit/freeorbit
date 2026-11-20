//! A structured proposal from a pressed button (GM-29, APP-33). The plugin's
//! fixed steps run here: one search, then up to its limit of the https results,
//! and a model writes a reply with what came back as data. A page cannot add a
//! step. The plugin reads the reply, and stores it only when the user presses
//! Save.

use serde_json::json;

use crate::ai::chat::ModelRequest;
use crate::ai::marked::marked_data;
use crate::ai::tool_uses::{page_addresses, PlannedTool, ToolGap, ToolPlan};
use crate::ai::types::{ChatLine, Held, ProposalState, Speaker, ToolAsk};
use crate::{Core, CoreError};

/// Most of the search kept for the model, and of each page, so three pages
/// still fit with the instructions in a small model's context. Each is its
/// own marked block, so a proposal sends at most its request's block, 2,000
/// characters of search, and 3,000 a page up to the plugin's read limit; the
/// tool server's own limit is only what a call may return (CMT-063).
const MAX_SEARCH_CHARS: usize = 2_000;
const MAX_PAGE_CHARS: usize = 3_000;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Search,
    Read,
    Model,
}

/// Where a proposal's fixed steps have got to.
pub(crate) struct Steps {
    plan: ToolPlan,
    query: String,
    read_limit: usize,
    /// The plugin's words for where its data comes from (ARCH-008).
    data_from: String,
    stage: Stage,
    /// The user said yes to the step this has reached.
    approved: bool,
    addresses: Vec<String>,
    /// What came back, for the model.
    data: Vec<String>,
}

impl Steps {
    fn next_stage(&mut self) {
        self.approved = false;
        self.stage = match self.stage {
            Stage::Search => Stage::Read,
            Stage::Read | Stage::Model => Stage::Model,
        };
    }

    /// The tool for this stage, when it has something to do.
    fn tool(&self) -> Option<PlannedTool> {
        match self.stage {
            Stage::Search => self.plan.search.clone(),
            Stage::Read if !self.addresses.is_empty() => self.plan.read.clone(),
            Stage::Read | Stage::Model => None,
        }
    }

    /// What this stage would send, one line each.
    fn sending(&self) -> Vec<String> {
        match self.stage {
            Stage::Search => vec![self.query.clone()],
            Stage::Read | Stage::Model => self.addresses.clone(),
        }
    }
}

fn cut(text: &str, limit: usize) -> String {
    text.chars().take(limit).collect()
}

/// Note a tool that ran. A proposal the user left is gone, and that is fine.
fn note_tool(request: &ModelRequest, tool: &str, read: Option<&str>) {
    let _ = request.chats.with_change(&request.plugin_id, |held| {
        if let Some(address) = read {
            held.proposal.read.push(address.to_owned());
        }
        if let Some(proposal) = held.chat.proposal.as_mut() {
            proposal.pages_read += u32::from(read.is_some());
            if !proposal.tools.iter().any(|used| used == tool) {
                proposal.tools.push(tool.to_owned());
            }
        }
    });
}

/// Stop until the user answers. The conversation stays usable meanwhile.
fn park(request: ModelRequest, steps: Steps, step: &PlannedTool) {
    let question = ToolAsk {
        label: step.label.clone(),
        tool: step.call.tool.clone(),
        server: step.call.address.clone(),
        sending: steps.sending(),
        data_from: steps.data_from.clone(),
    };
    let chats = request.chats.clone();
    let plugin_id = request.plugin_id.clone();
    let _ = chats.with_change(&plugin_id, |held| {
        held.chat.replying = false;
        if let Some(proposal) = held.chat.proposal.as_mut() {
            proposal.asking = Some(question);
            held.proposal.parked = Some((request, steps));
        }
    });
}

/// Run the steps, and leave the reply for the panel. A search that fails ends
/// it there, so a model never answers in its place. A page that fails is passed
/// over, and still counts towards the limit.
fn run_proposal(mut request: ModelRequest, mut steps: Steps) {
    while steps.stage != Stage::Model {
        let Some(step) = steps.tool() else {
            steps.next_stage();
            continue;
        };
        if step.ask && !steps.approved {
            park(request, steps, &step);
            return;
        }
        let _ = request.chats.with_change(&request.plugin_id, |held| {
            if let Some(proposal) = held.chat.proposal.as_mut() {
                proposal.tool_in_use = true;
            }
        });
        if steps.stage == Stage::Search {
            match step.call.run(&steps.query) {
                Ok(text) => {
                    steps.addresses = page_addresses(&text);
                    steps.addresses.truncate(steps.read_limit);
                    steps.data.push(cut(&text, MAX_SEARCH_CHARS));
                    note_tool(&request, &step.call.tool, None);
                }
                Err(problem) => {
                    let id = request.plugin_id.clone();
                    request
                        .chats
                        .finish_proposal(&id, String::new(), Some(problem));
                    return;
                }
            }
        } else {
            for address in std::mem::take(&mut steps.addresses) {
                if let Ok(text) = step.call.run(&address) {
                    steps
                        .data
                        .push(format!("Page: {address}\n{}", cut(&text, MAX_PAGE_CHARS)));
                    note_tool(&request, &step.call.tool, Some(&address));
                }
            }
        }
        steps.next_stage();
    }
    for text in steps.data.iter().rev() {
        request
            .messages
            .insert(2, json!({ "role": "system", "content": marked_data(text) }));
    }
    let (reply, problem) = request.whole_reply();
    request
        .chats
        .finish_proposal(&request.plugin_id, reply, problem);
}

impl Core {
    /// Start an action's proposal about `subject`. With no model, the panel opens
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
        let proposal_ask = self
            .plugin(plugin_id)?
            .assistant_proposal_ask(&ctx, action_id, subject)?
            .ok_or_else(refused)?;
        let target = self.chat_target(plugin_id)?;
        let plan = self.tool_plan(plugin_id)?;
        let gap = plan.gap;
        let started = self.chats.with(plugin_id, |held| {
            if held.chat.replying || held.proposal.parked.is_some() {
                return false;
            }
            held.chat.topic = Some(topic);
            held.topic_source = Some((action_id.to_owned(), subject.to_owned()));
            held.end_proposal();
            if target.is_none() {
                return true;
            }
            held.chat.problem = None;
            held.chat
                .lines
                .push(ChatLine::new(Speaker::You, proposal_ask.asked.clone()));
            held.chat.replying = true;
            held.chat.proposal = Some(ProposalState {
                running: true,
                after_lines: held.chat.lines.len() as u32,
                gap,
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
            json!({ "role": "system", "content": proposal_ask.instructions }),
            json!({ "role": "system", "content": marked_data(&proposal_ask.request) }),
            json!({ "role": "user", "content": proposal_ask.asked }),
        ];
        let steps = Steps {
            plan,
            query: proposal_ask.search,
            read_limit: proposal_ask.read_limit as usize,
            data_from: proposal_ask.data_from,
            stage: Stage::Search,
            approved: false,
            addresses: Vec::new(),
            data: Vec::new(),
        };
        let turn = self.chats.with(plugin_id, |held| held.turn)?;
        self.model_request(plugin_id, target, messages, true, turn)
            .start("freeorbit-proposal", move |work| run_proposal(work, steps))
    }

    /// The user's answer to a step on Ask each time. With no, a search is not
    /// sent and the model answers from what it knows. A read is left out.
    pub fn answer_tool_ask(&self, plugin_id: &str, send: bool) -> Result<(), CoreError> {
        let action = self.chats.with(plugin_id, |held| {
            held.topic_source.as_ref().map(|(id, _)| id.clone())
        })?;
        let allowed = action.map_or(Ok(()), |id| self.require_action(plugin_id, &id));
        if let Err(refused) = allowed {
            self.chats.with(plugin_id, Held::end_proposal)?;
            return Err(refused);
        }
        let target = self.chat_target(plugin_id)?;
        let parked = self.chats.with(plugin_id, |held| {
            if held.chat.replying {
                return None;
            }
            let parked = held.proposal.parked.take()?;
            held.chat.replying = true;
            if let Some(proposal) = held.chat.proposal.as_mut() {
                proposal.asking = None;
                if !send && parked.1.stage == Stage::Search {
                    proposal.gap = ToolGap::NotAllowed;
                }
            }
            Some(parked)
        })?;
        let Some((mut request, mut steps)) = parked else {
            return Err(CoreError::Refused(
                "Nothing is waiting for an answer.".into(),
            ));
        };
        // The user may have changed the model while this waited.
        let Some(target) = target else {
            self.chats.finish_proposal(plugin_id, String::new(), None);
            return Ok(());
        };
        request.target = target;
        if send {
            steps.approved = true;
        } else {
            steps.addresses.clear();
            steps.plan.search = None;
            steps.next_stage();
        }
        request.start("freeorbit-proposal", move |work| run_proposal(work, steps))
    }

    /// Read a finished reply for the panel, through the plugin each time, so a
    /// guide saved elsewhere since then shows in Save.
    pub(crate) fn read_proposal(&self, plugin_id: &str) -> Result<(), CoreError> {
        let held = self.chats.with(plugin_id, |held| {
            let found = held.proposal.reply.clone().zip(held.topic_source.clone());
            (found, held.proposal.read.clone())
        })?;
        let (Some((reply, (action_id, subject))), read) = held else {
            return Ok(());
        };
        let ctx = self.context(plugin_id)?;
        let view = self
            .plugin(plugin_id)?
            .assistant_read_proposal(&ctx, &action_id, &subject, &reply, &read)?;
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
        let (reply, source, view, read) = self.chats.with(plugin_id, |held| {
            let view = held.chat.proposal.as_ref().and_then(|p| p.view.clone());
            let reply = held.proposal.reply.clone();
            (
                reply,
                held.topic_source.clone(),
                view,
                held.proposal.read.clone(),
            )
        })?;
        let (Some(reply), Some((action_id, subject)), Some(view), read) =
            (reply, source, view, read)
        else {
            return Err(refused());
        };
        self.require_action(plugin_id, &action_id)?;
        if view.wording.replace.is_some() && !replace {
            return Err(CoreError::Refused(
                "Confirm that Save replaces what you wrote.".into(),
            ));
        }
        let ctx = self.context(plugin_id)?;
        self.plugin(plugin_id)?
            .assistant_save_proposal(&ctx, &action_id, &subject, &reply, &read)?;
        self.chats.with(plugin_id, Held::end_proposal)
    }
}

#[cfg(test)]
mod tests {
    use super::{cut, MAX_PAGE_CHARS, MAX_SEARCH_CHARS};

    #[test]
    fn search_text_past_its_limit_is_cut_to_the_limit() {
        let long = "é".repeat(MAX_SEARCH_CHARS + 500);
        assert_eq!(
            cut(&long, MAX_SEARCH_CHARS).chars().count(),
            MAX_SEARCH_CHARS
        );
    }

    #[test]
    fn page_text_past_its_limit_is_cut_and_shorter_text_is_kept_whole() {
        let long = "a".repeat(MAX_PAGE_CHARS + 1);
        assert_eq!(cut(&long, MAX_PAGE_CHARS).chars().count(), MAX_PAGE_CHARS);
        assert_eq!(cut("A short page.", MAX_PAGE_CHARS), "A short page.");
    }
}
