//! Where the user left a journey, so the next launch can offer to resume
//! (APP-09, APP-10, APP-11).

use rusqlite::{params, OptionalExtension};
use serde::Serialize;
use specta::Type;

use crate::{Core, CoreError, PermissionError};

/// Where a journey was left (APP-09, APP-10, APP-11). An empty part is the
/// overview. The item is the step inside a part, empty until a part page sets it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct JourneyPlace {
    pub plugin_id: String,
    pub part: String,
    pub item: String,
}

impl Core {
    /// Remember where this journey is, as the user moves (APP-09, APP-10).
    ///
    /// The plugin must be installed and on. Quitting does not clear this, so
    /// the next launch can offer to resume (APP-11).
    pub fn set_journey_place(
        &self,
        plugin_id: &str,
        part: &str,
        item: &str,
    ) -> Result<JourneyPlace, CoreError> {
        self.plugin(plugin_id)?;
        let flags = self.flags(plugin_id)?;
        if !flags.installed {
            return Err(PermissionError::NotInstalled(plugin_id.to_owned()).into());
        }
        if !flags.enabled {
            return Err(PermissionError::TurnedOff(plugin_id.to_owned()).into());
        }
        self.app_db()?.execute(
            "INSERT INTO journey_place (plugin_id, part, item) VALUES (?1, ?2, ?3)
             ON CONFLICT(plugin_id) DO UPDATE SET part = ?2, item = ?3",
            params![plugin_id, part, item],
        )?;
        Ok(JourneyPlace {
            plugin_id: plugin_id.to_owned(),
            part: part.to_owned(),
            item: item.to_owned(),
        })
    }

    /// The journey to offer at launch. None when nothing is in progress, or
    /// the plugin is off or uninstalled. One plugin is offered; a later plugin
    /// with its own place waits until this one is no longer on.
    pub fn journey_place(&self) -> Result<Option<JourneyPlace>, CoreError> {
        let place = self
            .app_db()?
            .query_row(
                "SELECT journey_place.plugin_id, part, item
             FROM journey_place
             JOIN plugin_state ON plugin_state.id = journey_place.plugin_id
             WHERE plugin_state.installed = 1 AND plugin_state.enabled = 1
             LIMIT 1",
                [],
                |row| {
                    Ok(JourneyPlace {
                        plugin_id: row.get(0)?,
                        part: row.get(1)?,
                        item: row.get(2)?,
                    })
                },
            )
            .optional()?;
        Ok(place)
    }

    /// Forget where this plugin's journey was left.
    pub(crate) fn clear_journey_place(&self, plugin_id: &str) -> Result<(), CoreError> {
        self.app_db()?.execute(
            "DELETE FROM journey_place WHERE plugin_id = ?1",
            params![plugin_id],
        )?;
        Ok(())
    }
}
