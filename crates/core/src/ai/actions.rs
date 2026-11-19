//! A plugin's assistant actions (APP-16). A control the user pressed names a
//! action, and the plugin builds what that action may show. Actions are offered only
//! with the assistant on, and never one the user declined at install.

use freeorbit_plugin_api::AssistantTopic;
use serde_json::json;

use crate::ai::chat::MAX_QUESTION_CHARS;
use crate::ai::marked::marked_data;
use crate::ai::mask::Masks;
use crate::ai::types::{DraftRun, DraftState};
use crate::{Core, CoreError};

impl Core {
    /// The actions this plugin can use now. Empty with the assistant off.
    pub fn assistant_actions(&self, plugin_id: &str) -> Result<Vec<String>, CoreError> {
        self.require_on(plugin_id)?;
        if !self.assistant_settings()?.on {
            return Ok(Vec::new());
        }
        let manifest = self.plugin(plugin_id)?.manifest();
        let declined = self.declined_ai_actions(manifest)?;
        Ok(manifest
            .ai_actions
            .iter()
            .map(|action| action.id.clone())
            .filter(|id| !declined.contains(id))
            .collect())
    }

    /// Refuse an action this plugin's helper does not have on.
    pub(crate) fn require_action(&self, plugin_id: &str, action_id: &str) -> Result<(), CoreError> {
        if self
            .assistant_actions(plugin_id)?
            .iter()
            .any(|id| id == action_id)
        {
            return Ok(());
        }
        Err(CoreError::Refused("This helper cannot do that.".into()))
    }

    /// Ask the plugin what an action's topic holds.
    pub(crate) fn read_topic(
        &self,
        plugin_id: &str,
        action_id: &str,
        subject: &str,
    ) -> Result<Option<AssistantTopic>, CoreError> {
        let ctx = self.context(plugin_id)?;
        Ok(self
            .plugin(plugin_id)?
            .assistant_topic(&ctx, action_id, subject)?)
    }

    /// Point the panel at an action's topic, and send `question` if there is one
    /// and a model to answer it. With no model, the panel says what to do.
    pub fn ask_about(
        &self,
        plugin_id: &str,
        action_id: &str,
        subject: &str,
        question: Option<&str>,
    ) -> Result<(), CoreError> {
        self.require_action(plugin_id, action_id)?;
        let Some(topic) = self.read_topic(plugin_id, action_id, subject)? else {
            return Err(CoreError::Refused("This helper cannot do that.".into()));
        };
        self.chats.with(plugin_id, |held| {
            held.chat.topic = Some(topic);
            held.topic_source = Some((action_id.to_owned(), subject.to_owned()));
            held.masks = Masks::default();
        })?;
        match question {
            Some(text) if self.chat_target(plugin_id)?.is_some() => self.send_chat(plugin_id, text),
            _ => Ok(()),
        }
    }

    /// The details an action sends as placeholders, none already in `texts`.
    pub(crate) fn read_masks(
        &self,
        plugin_id: &str,
        action_id: &str,
        subject: &str,
        texts: &[&str],
        keep: &Masks,
    ) -> Result<Masks, CoreError> {
        let ctx = self.context(plugin_id)?;
        let details = self
            .plugin(plugin_id)?
            .assistant_masked(&ctx, action_id, subject)?;
        Ok(Masks::new(details, texts, keep))
    }

    /// The user left what the topic was about.
    pub fn clear_assistant_topic(&self, plugin_id: &str) -> Result<(), CoreError> {
        self.require_on(plugin_id)?;
        self.chats.with(plugin_id, |held| {
            held.chat.topic = None;
            held.topic_source = None;
            held.masks = Masks::default();
            held.end_proposal();
        })
    }

    /// The topic's data, read afresh for a question. A topic whose subject has
    /// gone, or whose action is no longer allowed, ends here.
    pub(crate) fn topic_context(&self, plugin_id: &str) -> Result<Option<String>, CoreError> {
        let source = self
            .chats
            .with(plugin_id, |held| held.topic_source.clone())?;
        let Some((action_id, subject)) = source else {
            return Ok(None);
        };
        let allowed = self.assistant_actions(plugin_id)?.contains(&action_id);
        let topic = if allowed {
            self.read_topic(plugin_id, &action_id, &subject)?
        } else {
            None
        };
        let context = topic.as_ref().map(|topic| topic.context.clone());
        self.chats.with(plugin_id, |held| {
            held.topic_source = topic.is_some().then_some((action_id, subject));
            held.chat.topic = topic;
        })?;
        Ok(context)
    }

    /// Ask the model to rewrite the topic's text in the user's words, from the
    /// panel's box. Only a topic that rewrites takes this.
    pub fn rewrite_topic(&self, plugin_id: &str, words: &str) -> Result<(), CoreError> {
        self.require_on(plugin_id)?;
        let source = self
            .chats
            .with(plugin_id, |held| held.topic_source.clone())?;
        let Some((action_id, subject)) = source else {
            return Err(CoreError::Refused("This helper cannot do that.".into()));
        };
        self.require_action(plugin_id, &action_id)?;
        match self.read_topic(plugin_id, &action_id, &subject)? {
            Some(topic) if topic.rewrites => {
                self.start_draft(plugin_id, &action_id, &subject, Some(words))
            }
            _ => Err(CoreError::Refused("This helper cannot do that.".into())),
        }
    }

    /// Ask the model to write an action's text. It sees only what the plugin
    /// gives it for this, the user's `words` if any, and no conversation.
    pub fn start_draft(
        &self,
        plugin_id: &str,
        action_id: &str,
        subject: &str,
        words: Option<&str>,
    ) -> Result<(), CoreError> {
        self.require_action(plugin_id, action_id)?;
        let words = words.map(str::trim);
        match words {
            Some("") => return Err(CoreError::Refused("Say what to change first.".into())),
            Some(text) if text.chars().count() > MAX_QUESTION_CHARS => {
                return Err(CoreError::Refused("That request is too long.".into()))
            }
            _ => {}
        }
        let Some(target) = self.chat_target(plugin_id)? else {
            return Err(CoreError::Refused("Pick a model first.".into()));
        };
        let ctx = self.context(plugin_id)?;
        let Some(draft) = self
            .plugin(plugin_id)?
            .assistant_draft(&ctx, action_id, subject)?
        else {
            return Err(CoreError::Refused("This helper cannot do that.".into()));
        };
        let masks = self.read_masks(
            plugin_id,
            action_id,
            subject,
            &[&draft.request, words.unwrap_or_default()],
            &Masks::default(),
        )?;
        let request = masks.mask(&draft.request);
        let masked_words = words.map(|words| masks.mask(words));
        let started = self.chats.with(plugin_id, |held| {
            if held.draft.running {
                return None;
            }
            held.draft = DraftState {
                running: true,
                subject: subject.to_owned(),
                asked: words.map(str::to_owned),
                ..DraftState::default()
            };
            held.draft_run = Some(DraftRun {
                masks,
                sent: request.clone(),
            });
            // Read with the draft marked, so turning off cannot slip between (ERR-064).
            Some(held.turn)
        })?;
        let Some(turn) = started else {
            return Err(CoreError::Refused("Wait for this draft to finish.".into()));
        };
        let messages = vec![
            json!({ "role": "system", "content": draft.instructions }),
            json!({ "role": "system", "content": marked_data(&request) }),
            json!({ "role": "user", "content": masked_words.as_deref().unwrap_or("Write the text now.") }),
        ];
        self.model_request(plugin_id, target, messages, false, turn)
            .start("freeorbit-draft", |request| request.run_draft())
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
