//! Which plugins a command is using right now, so deleting a plugin's data or
//! uninstalling it waits for those commands and refuses new ones (SEC-101).
//! Commands run side by side on the blocking pool (D-APP-078), so a sign-in
//! or a job start could otherwise land after the delete and bring a folder,
//! a job row, or a keychain entry back.

use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use freeorbit_plugin_api::PluginError;

use crate::error::CoreError;

/// How long a delete waits for the commands already running.
const WAIT: Duration = Duration::from_secs(30);

#[derive(Default)]
struct Uses {
    active: usize,
    removing: bool,
}

/// The count of commands using each plugin, and whether it is being removed.
#[derive(Default)]
pub(crate) struct InUse {
    plugins: Mutex<HashMap<String, Uses>>,
    idle: Condvar,
}

/// One command's use of a plugin; dropping it ends the use.
pub(crate) struct Use {
    owner: Arc<InUse>,
    plugin_id: String,
}

/// A removal in progress; dropping it lets the plugin be used again.
pub(crate) struct Removal {
    owner: Arc<InUse>,
    plugin_id: String,
}

fn busy(plugin_id: &str) -> CoreError {
    CoreError::Plugin(PluginError::Other(format!(
        "{plugin_id} is being removed. Try again in a moment."
    )))
}

impl InUse {
    /// Count one use, unless the plugin is being removed.
    pub(crate) fn enter(self: &Arc<Self>, plugin_id: &str) -> Result<Use, CoreError> {
        let mut plugins = self.plugins.lock().map_err(|_| busy(plugin_id))?;
        let uses = plugins.entry(plugin_id.to_owned()).or_default();
        if uses.removing {
            return Err(busy(plugin_id));
        }
        uses.active += 1;
        Ok(Use {
            owner: self.clone(),
            plugin_id: plugin_id.to_owned(),
        })
    }

    /// Refuse new uses, then wait for the running ones to end.
    pub(crate) fn remove(self: &Arc<Self>, plugin_id: &str) -> Result<Removal, CoreError> {
        let mut plugins = self.plugins.lock().map_err(|_| busy(plugin_id))?;
        let uses = plugins.entry(plugin_id.to_owned()).or_default();
        if uses.removing {
            return Err(busy(plugin_id));
        }
        uses.removing = true;
        let until = Instant::now() + WAIT;
        loop {
            let active = plugins.get(plugin_id).map_or(0, |uses| uses.active);
            if active == 0 {
                break;
            }
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                if let Some(uses) = plugins.get_mut(plugin_id) {
                    uses.removing = false;
                }
                return Err(CoreError::Plugin(PluginError::Other(format!(
                    "{plugin_id} is still busy. Wait for it to finish, then try again."
                ))));
            }
            plugins = self
                .idle
                .wait_timeout(plugins, left)
                .map_err(|_| busy(plugin_id))?
                .0;
        }
        Ok(Removal {
            owner: self.clone(),
            plugin_id: plugin_id.to_owned(),
        })
    }
}

impl Drop for Use {
    fn drop(&mut self) {
        if let Ok(mut plugins) = self.owner.plugins.lock() {
            if let Some(uses) = plugins.get_mut(&self.plugin_id) {
                uses.active = uses.active.saturating_sub(1);
            }
        }
        self.owner.idle.notify_all();
    }
}

impl Drop for Removal {
    fn drop(&mut self) {
        if let Ok(mut plugins) = self.owner.plugins.lock() {
            if let Some(uses) = plugins.get_mut(&self.plugin_id) {
                uses.removing = false;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // SEC-101: a removal waits for a use that is running, and refuses a new one.
    #[test]
    fn a_removal_waits_for_running_uses_and_refuses_new_ones() {
        let in_use = Arc::new(InUse::default());
        let running = in_use.enter("uplink").unwrap();
        let waiter = {
            let in_use = in_use.clone();
            std::thread::spawn(move || {
                let started = Instant::now();
                let removal = in_use.remove("uplink").unwrap();
                assert!(in_use.enter("uplink").is_err(), "no new use while removing");
                drop(removal);
                started.elapsed()
            })
        };
        std::thread::sleep(Duration::from_millis(100));
        drop(running);
        let waited = waiter.join().unwrap();
        assert!(waited >= Duration::from_millis(90), "{waited:?}");
        assert!(
            in_use.enter("uplink").is_ok(),
            "usable again after the removal"
        );
    }
}
