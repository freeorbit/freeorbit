//! What the assistant panel shows for a plugin (APP-29, APP-30, APP-31): its
//! instructions, the model it uses, and the plugin's recommendation.

use rusqlite::{params, OptionalExtension};
use serde::Serialize;
use specta::Type;

use crate::ai::assistant::{address_host, check_address, is_encrypted, ModelChoice};
use crate::ai::cloud::is_cloud;
use crate::ai::local::models::{ModelHome, ModelOption};
use crate::ai::types::Target;
use crate::{app::settings, Core, CoreError};

/// A plugin's suggested model, as a fixed card. No model's words reach it.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ModelTip {
    pub plugin_name: String,
    pub reason: String,
    pub model: ModelOption,
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AssistantPanel {
    pub plugin_name: String,
    pub instructions: Option<String>,
    pub choices: Vec<ModelChoice>,
    /// The model this plugin uses, or None when none is chosen.
    pub model: Option<String>,
    pub on_this_computer: bool,
    /// True when the model in use is at the cloud service.
    pub cloud: bool,
    /// The server what the user asks goes to, when it is another computer.
    pub server: Option<String>,
    /// False when that server is reached over plain http.
    pub encrypted: bool,
    pub tip: Option<ModelTip>,
}

impl Core {
    /// The model a plugin uses: its own choice, or the default from Settings.
    pub fn plugin_model(&self, plugin_id: &str) -> Result<Option<String>, CoreError> {
        let db = self.app_db()?;
        let own: Option<String> = db
            .query_row(
                "SELECT assistant_model FROM plugin WHERE id = ?1",
                params![plugin_id],
                |row| row.get(0),
            )
            .optional()?
            .flatten();
        Ok(match own {
            Some(model) => Some(model),
            None => settings::get(&db, settings::DEFAULT_MODEL)?,
        })
    }

    /// Change the model for this plugin only (APP-31).
    pub fn set_plugin_model(&self, plugin_id: &str, model: &str) -> Result<(), CoreError> {
        self.require_on(plugin_id)?;
        self.require_confirmed(model)?;
        self.app_db()?.execute(
            "UPDATE plugin SET assistant_model = ?2 WHERE id = ?1",
            params![plugin_id, model],
        )?;
        // The chat reads the model to mark a fresh start, so the panel hears
        // of the change and reads the chat again (APP-31, D-APP-081).
        self.chats.with_change(plugin_id, |_| ())
    }

    /// Forget every plugin's choice of a model that has gone.
    pub(crate) fn clear_plugin_models(&self, model: &str) -> Result<(), CoreError> {
        self.app_db()?.execute(
            "UPDATE plugin SET assistant_model = NULL WHERE assistant_model = ?1",
            params![model],
        )?;
        Ok(())
    }

    /// Stop suggesting a model for this plugin (APP-30).
    pub fn dismiss_model_tip(&self, plugin_id: &str) -> Result<(), CoreError> {
        self.require_on(plugin_id)?;
        self.app_db()?.execute(
            "UPDATE plugin SET is_model_tip_dismissed = 1 WHERE id = ?1",
            params![plugin_id],
        )?;
        Ok(())
    }

    /// Where this plugin's questions go, or None when no model is chosen.
    pub(crate) fn chat_target(&self, plugin_id: &str) -> Result<Option<Target>, CoreError> {
        let Some(model) = self.plugin_model(plugin_id)? else {
            return Ok(None);
        };
        if is_cloud(&model) {
            return self.cloud_target(&model).map(Some);
        }
        Ok(Some(match self.model_home(&model)? {
            ModelHome::Downloaded { server, file } => Target::Downloaded {
                model_id: model,
                server,
                file,
            },
            ModelHome::Missing => {
                return Err(CoreError::Refused(
                    "The app cannot find what runs this model. Remove it in Settings, then download it again."
                        .into(),
                ))
            }
            ModelHome::Ollama => Target::Ollama {
                address: check_address(&self.assistant_settings()?.address)?.to_string(),
                model,
            },
        }))
    }

    /// The card for the plugin's recommended model, if it should show. It
    /// shows only for a model on the app's list, not while one downloads,
    /// and not once a model is picked, such as one from Ollama (APP-30).
    fn model_tip(&self, plugin_id: &str) -> Result<Option<ModelTip>, CoreError> {
        let manifest = self.plugin(plugin_id)?.manifest().clone();
        let Some(recommended) = manifest.recommended_model else {
            return Ok(None);
        };
        if self.plugin_model(plugin_id)?.is_some() {
            return Ok(None);
        }
        let dismissed: bool = self
            .app_db()?
            .query_row(
                "SELECT is_model_tip_dismissed FROM plugin WHERE id = ?1",
                params![plugin_id],
                |row| row.get(0),
            )
            .optional()?
            .unwrap_or(false);
        let status = self.model_status()?;
        let option = status
            .options
            .into_iter()
            .find(|option| option.id == recommended.id);
        Ok(option
            .filter(|option| {
                !dismissed && !option.downloaded && status.can_download && status.download.is_none()
            })
            .map(|model| ModelTip {
                plugin_name: manifest.name,
                reason: recommended.reason,
                model,
            }))
    }

    /// Everything the panel draws for a plugin, except the conversation.
    pub fn assistant_panel(&self, plugin_id: &str) -> Result<AssistantPanel, CoreError> {
        self.require_on(plugin_id)?;
        let plugin = self.plugin(plugin_id)?;
        let found = self.find_models()?;
        let model = self.plugin_model(plugin_id)?;
        let cloud = model.as_deref().is_some_and(is_cloud);
        let address = match (cloud, &model) {
            (true, Some(model)) => self.cloud_model_address(model)?.unwrap_or_default(),
            _ => self.assistant_settings()?.address,
        };
        let on_this_computer = self.runs_here(model.as_deref(), &address)?;
        Ok(AssistantPanel {
            plugin_name: plugin.manifest().name.clone(),
            instructions: plugin.instructions().map(str::to_owned),
            choices: found.choices,
            model,
            on_this_computer,
            cloud,
            server: (!on_this_computer)
                .then(|| address_host(&address))
                .flatten(),
            encrypted: is_encrypted(&address),
            tip: self.model_tip(plugin_id)?,
        })
    }
}
