//! Where the user left a journey, so the next launch can offer to resume
//! (APP-09, APP-10, APP-11).

use serde::Serialize;
use specta::Type;

use crate::storage::journeys::{self, JourneyPlace};
use crate::{Core, CoreError, PermissionError};

/// Whether a paused journey's plugin can open now (APP-11.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum PluginReady {
    /// Installed and on: Resume opens it.
    On,
    /// Turned off: launch offers to turn it on.
    Off,
    /// Off and waiting on a new permission line: launch offers to approve it.
    Waiting,
}

/// One journey launch can offer, with whether its plugin can open now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PausedJourney {
    pub place: JourneyPlace,
    pub state: PluginReady,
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
        let place = JourneyPlace {
            plugin_id: plugin_id.to_owned(),
            part: part.to_owned(),
            item: item.to_owned(),
        };
        journeys::set_place(&*self.app_db()?, &place)?;
        Ok(place)
    }

    /// The last-used journey whose plugin is installed and on, which a part
    /// page and Resume open. None when nothing is in progress, or every
    /// paused plugin is off or uninstalled.
    pub fn journey_place(&self) -> Result<Option<JourneyPlace>, CoreError> {
        // One order for both: the first paused journey whose plugin is on (MOD-182).
        Ok(self
            .paused_journeys()?
            .into_iter()
            .find(|journey| journey.state == PluginReady::On)
            .map(|journey| journey.place))
    }

    /// Every journey to offer at launch, the last used first (APP-11.4). A
    /// plugin that is off, or waits on a new permission line, is listed with
    /// that, so launch can offer to turn it on or approve; an uninstalled one
    /// is not listed (APP-11.5).
    pub fn paused_journeys(&self) -> Result<Vec<PausedJourney>, CoreError> {
        let rows = journeys::installed_places(&*self.app_db()?)?;
        rows.into_iter()
            // A plugin this build does not ship has nothing to resume into (ERR-062).
            .filter(|(place, _)| self.plugin(&place.plugin_id).is_ok())
            .map(|(place, enabled)| {
                let state = if enabled {
                    PluginReady::On
                } else if self
                    .new_lines(self.plugin(&place.plugin_id)?.manifest())?
                    .is_empty()
                {
                    PluginReady::Off
                } else {
                    PluginReady::Waiting
                };
                Ok(PausedJourney { place, state })
            })
            .collect()
    }

    /// Forget where this plugin's journey was left.
    pub(crate) fn clear_journey_place(&self, plugin_id: &str) -> Result<(), CoreError> {
        journeys::clear_place(&*self.app_db()?, plugin_id)
    }
}
