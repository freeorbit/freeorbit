//! Which step explanations the user hid (APP-23).
//! One row per plugin and step. An update does not clear them.
//! Deleting the plugin's data does.

use freeorbit_plugin_api::PluginError;

use crate::error::CoreError;
use crate::storage::journeys::{hidden_help, set_help_hidden};
use crate::Core;

impl Core {
    /// Step ids whose explanation this user hid (APP-23).
    pub fn hidden_help(&self, plugin_id: &str) -> Result<Vec<String>, CoreError> {
        self.require_on(plugin_id)?;
        let db = self.app_db()?;
        hidden_help(&db, plugin_id)
    }

    /// Hide or show one step's explanation. A plugin update does not undo a hide.
    pub fn set_help_hidden(
        &self,
        plugin_id: &str,
        step_id: &str,
        hidden: bool,
    ) -> Result<(), CoreError> {
        self.require_on(plugin_id)?;
        let step_id = step_id.trim();
        if step_id.is_empty() || step_id.len() > 80 || step_id.chars().any(|c| c.is_control()) {
            return Err(CoreError::Plugin(PluginError::Other(
                "Choose a step.".into(),
            )));
        }
        let db = self.app_db()?;
        set_help_hidden(&db, plugin_id, step_id, hidden)
    }
}
