//! A plugin's assistant tools (APP-16). A control the user pressed names a
//! tool, and the plugin builds what that tool may show. Tools are offered only
//! with the assistant on, and never one the user declined at install.

use dealphabet_plugin_api::AssistantTopic;
use serde_json::json;

use crate::ai::chat::{Ask, DraftState};
use crate::{Core, CoreError};

impl Core {
    /// The tools this plugin can use now. Empty with the assistant off.
    pub fn assistant_tools(&self, plugin_id: &str) -> Result<Vec<String>, CoreError> {
        self.require_on(plugin_id)?;
        if !self.assistant_settings()?.on {
            return Ok(Vec::new());
        }
        let manifest = self.plugin(plugin_id)?.manifest();
        let declined = self.declined_ai_tools(manifest)?;
        Ok(manifest
            .ai_tools
            .iter()
            .map(|tool| tool.id.clone())
            .filter(|id| !declined.contains(id))
            .collect())
    }

    /// Refuse a tool this plugin's helper does not have on.
    pub(crate) fn require_tool(&self, plugin_id: &str, tool_id: &str) -> Result<(), CoreError> {
        if self
            .assistant_tools(plugin_id)?
            .iter()
            .any(|id| id == tool_id)
        {
            return Ok(());
        }
        Err(CoreError::Refused("This helper cannot do that.".into()))
    }

    /// Ask the plugin what a tool's topic holds.
    pub(crate) fn read_topic(
        &self,
        plugin_id: &str,
        tool_id: &str,
        subject: &str,
    ) -> Result<Option<AssistantTopic>, CoreError> {
        let ctx = self.context(plugin_id)?;
        Ok(self
            .plugin(plugin_id)?
            .assistant_topic(&ctx, tool_id, subject)?)
    }

    /// Point the panel at a tool's topic, and send `question` if there is one
    /// and a model to answer it. With no model, the panel says what to do.
    pub fn ask_about(
        &self,
        plugin_id: &str,
        tool_id: &str,
        subject: &str,
        question: Option<&str>,
    ) -> Result<(), CoreError> {
        self.require_tool(plugin_id, tool_id)?;
        let Some(topic) = self.read_topic(plugin_id, tool_id, subject)? else {
            return Err(CoreError::Refused("This helper cannot do that.".into()));
        };
        self.chats.with(plugin_id, |held| {
            held.chat.topic = Some(topic);
            held.topic_source = Some((tool_id.to_owned(), subject.to_owned()));
        })?;
        match question {
            Some(text) if self.chat_target(plugin_id)?.is_some() => self.send_chat(plugin_id, text),
            _ => Ok(()),
        }
    }

    /// The user left what the topic was about.
    pub fn clear_assistant_topic(&self, plugin_id: &str) -> Result<(), CoreError> {
        self.require_on(plugin_id)?;
        self.chats.with(plugin_id, |held| {
            held.chat.topic = None;
            held.topic_source = None;
            held.chat.proposal = None;
            held.proposal_reply = None;
        })
    }

    /// The topic's data, read afresh for a question. A topic whose subject has
    /// gone, or whose tool is no longer allowed, ends here.
    pub(crate) fn topic_context(&self, plugin_id: &str) -> Result<Option<String>, CoreError> {
        let source = self
            .chats
            .with(plugin_id, |held| held.topic_source.clone())?;
        let Some((tool_id, subject)) = source else {
            return Ok(None);
        };
        let allowed = self.assistant_tools(plugin_id)?.contains(&tool_id);
        let topic = if allowed {
            self.read_topic(plugin_id, &tool_id, &subject)?
        } else {
            None
        };
        let context = topic.as_ref().map(|topic| topic.context.clone());
        self.chats.with(plugin_id, |held| {
            held.topic_source = topic.is_some().then_some((tool_id, subject));
            held.chat.topic = topic;
        })?;
        Ok(context)
    }

    /// Ask the model to write a tool's text. It sees only what the plugin
    /// gives it for this, and no conversation.
    pub fn start_draft(&self, plugin_id: &str, tool_id: &str) -> Result<(), CoreError> {
        self.require_tool(plugin_id, tool_id)?;
        let Some(target) = self.chat_target(plugin_id)? else {
            return Err(CoreError::Refused("Pick a model first.".into()));
        };
        let ctx = self.context(plugin_id)?;
        let Some(draft) = self.plugin(plugin_id)?.assistant_draft(&ctx, tool_id)? else {
            return Err(CoreError::Refused("This helper cannot do that.".into()));
        };
        let started = self.chats.with(plugin_id, |held| {
            if held.draft.running {
                return false;
            }
            held.draft = DraftState {
                running: true,
                ..DraftState::default()
            };
            true
        })?;
        if !started {
            return Err(CoreError::Refused("Wait for this draft to finish.".into()));
        }
        let ask = Ask {
            plugin_id: plugin_id.to_owned(),
            target,
            messages: vec![
                json!({ "role": "system", "content": draft.instructions }),
                json!({ "role": "user", "content": draft.request }),
            ],
            json_reply: false,
            chats: self.chats.clone(),
            runner: self.runner.clone(),
        };
        std::thread::Builder::new()
            .name("dealphabet-draft".into())
            .spawn(move || ask.run_draft())?;
        Ok(())
    }

    /// How the plugin's draft stands.
    pub fn draft_state(&self, plugin_id: &str) -> Result<DraftState, CoreError> {
        self.require_on(plugin_id)?;
        self.chats.with(plugin_id, |held| held.draft.clone())
    }

    /// Forget a finished draft, once the plugin has it.
    pub fn clear_draft(&self, plugin_id: &str) -> Result<(), CoreError> {
        self.require_on(plugin_id)?;
        self.chats.with(plugin_id, |held| {
            if !held.draft.running {
                held.draft = DraftState::default();
            }
        })
    }
}
