//! Claude, the one named cloud model (APP-44, D-APP-040). Its key is in the
//! keychain under core's own entry, so no plugin ever reads it. Connect asks
//! the APP-14 confirmation and sends one fixed test message; a plugin's web
//! task is in `task`, and the spend record in `spend`.

pub(crate) mod chat;
mod client;
mod messages;
mod price;
pub mod spend;
mod task;

use std::time::Duration;

use freeorbit_plugin_api::{SecretStore, RESERVED_ID};
use serde::Serialize;
use specta::Type;

pub(crate) use client::ADDRESS;
pub use spend::MonthSpend;
pub use task::ClaudeTasks;

use crate::ai::assistant::ModelChoice;
use crate::ai::types::Target;
use crate::app::secrets::service_name;
use crate::storage::settings;
use crate::{Core, CoreError};
use client::{send, Failure};
use messages::{read_usage, test_body};
use price::cost_micros;

const KEY_NAME: &str = "claude_api_key";
/// Claude's id in the Model list.
const CHAT_ID: &str = "claude";
/// The setting that says the user confirmed sending to Anthropic.
pub(crate) const CONFIRMED: settings::Setting = settings::CLAUDE_CONFIRMED;
const LOCKED: &str = "The system keychain could not be reached.";
const CHECK_LIMIT: Duration = Duration::from_secs(30);

/// Claude's group in Settings. It never holds the key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ClaudeState {
    /// A key is saved and the user confirmed Claude.
    pub connected: bool,
    pub model: String,
    /// Newest month first. Kept when the key is removed.
    pub spend: Vec<MonthSpend>,
}

/// Whether a model id is Claude.
pub(crate) fn is_claude(model: &str) -> bool {
    model == CHAT_ID
}

/// The saved key, if any.
pub(crate) fn saved_key(secrets: &dyn SecretStore) -> Result<Option<String>, CoreError> {
    secrets
        .get(&service_name(RESERVED_ID), KEY_NAME)
        .map_err(|_| CoreError::Refused(LOCKED.into()))
}

impl Core {
    /// Claude's state for Settings.
    pub fn claude(&self) -> Result<ClaudeState, CoreError> {
        let db = self.app_db()?;
        let confirmed = settings::get_flag(&db, CONFIRMED)?;
        let spend = spend::months(&db)?;
        drop(db);
        Ok(ClaudeState {
            connected: confirmed && saved_key(self.secrets.as_ref())?.is_some(),
            model: messages::MODEL.to_owned(),
            spend,
        })
    }

    /// Connect, after the user confirmed in the dialog: send the one test
    /// message, and keep the key only if Claude took it (APP-44.14).
    pub fn connect_claude(&self, key: &str) -> Result<ClaudeState, CoreError> {
        let key = key.trim();
        if key.is_empty() {
            return Err(CoreError::Refused("Paste your API key.".into()));
        }
        match send(key, &test_body(), false, CHECK_LIMIT) {
            Ok(reply) => {
                if let Some(usage) = read_usage(&reply) {
                    let db = self.app_db()?;
                    spend::add(&db, settings::now_seconds(), cost_micros(&usage), false)?;
                }
            }
            Err(Failure::Said {
                status: 401 | 403,
                words,
                ..
            }) => {
                return Err(CoreError::Refused(format!(
                    "Claude refused the key: \u{201c}{words}\u{201d}. Nothing was saved."
                )))
            }
            Err(Failure::Said { words, .. }) => {
                return Err(CoreError::Refused(format!(
                    "Claude said: \u{201c}{words}\u{201d}. Nothing was saved."
                )))
            }
            Err(Failure::NoReply) => {
                return Err(CoreError::Refused(
                    "Claude did not answer. Check your connection, then try again.".into(),
                ))
            }
        }
        self.secrets
            .set(&service_name(RESERVED_ID), KEY_NAME, key)
            .map_err(|_| CoreError::Refused(LOCKED.into()))?;
        settings::set_flag(&*self.app_db()?, CONFIRMED, true)?;
        self.claude()
    }

    /// Remove the key. Every plugin's data and the spend record stay
    /// (APP-44.9, APP-44.12); a later task says Claude is not connected.
    pub fn remove_claude_key(&self) -> Result<ClaudeState, CoreError> {
        self.secrets
            .delete(&service_name(RESERVED_ID), KEY_NAME)
            .map_err(|_| CoreError::Refused(LOCKED.into()))?;
        settings::set_flag(&*self.app_db()?, CONFIRMED, false)?;
        self.forget_cloud_model(CHAT_ID)?;
        self.claude()
    }

    /// Claude's line in the Model list, once it is connected.
    pub(crate) fn claude_choice(&self) -> Result<Option<ModelChoice>, CoreError> {
        Ok(self.claude()?.connected.then(|| ModelChoice {
            id: CHAT_ID.to_owned(),
            label: "Claude Sonnet 5.5 (Anthropic)".to_owned(),
            downloaded: false,
            cloud: true,
        }))
    }

    /// Where a chat with Claude goes, once it is connected.
    pub(crate) fn claude_target(&self) -> Result<Target, CoreError> {
        let not_connected =
            || CoreError::Refused("Claude is not connected. Connect it in Settings.".into());
        let key = saved_key(self.secrets.as_ref())?.ok_or_else(not_connected)?;
        Ok(Target::Claude {
            key,
            spend: self.claude_tasks.spend(),
        })
    }

    /// The user said yes on Ask each time for a plugin's Claude line, for one
    /// run of this many tasks (D-GM-119).
    pub fn allow_claude_tasks(
        &self,
        plugin_id: &str,
        line: &str,
        tasks: u32,
    ) -> Result<(), CoreError> {
        self.plugin(plugin_id)?;
        self.claude_tasks.allow(plugin_id, line, tasks);
        Ok(())
    }
}
