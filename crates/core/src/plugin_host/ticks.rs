//! Carrying out what a plugin decided, and its periodic turn.

use std::sync::Arc;
use std::time::Instant;

use freeorbit_plugin_api::{CoreStep, Plugin};

use crate::{Core, CoreError};

impl Core {
    /// Carry out a plugin's steps in order.
    pub fn apply(&self, plugin_id: &str, steps: &[CoreStep]) -> Result<(), CoreError> {
        // A job started here must not land after a delete (SEC-101).
        let _use = self.in_use.enter(plugin_id)?;
        for step in steps {
            match step {
                CoreStep::DeleteJob { kind } => self.delete_job(plugin_id, kind)?,
                CoreStep::StartJob { kind, title, part } => {
                    self.start_job(plugin_id, kind, title, part)?;
                }
                CoreStep::Plugin { step } => {
                    let ctx = self.context(plugin_id)?;
                    self.plugin(plugin_id)?.run_step(&ctx, step)?;
                }
                CoreStep::ForgetFile { key } => self.forget_file(plugin_id, key)?,
                CoreStep::RemoveFile { key, entry } => self.remove_file(plugin_id, key, *entry)?,
            }
        }
        Ok(())
    }

    /// Stop an idle model runner, and give each plugin that is on and due its
    /// turn. A plugin turned on later is due at once. One plugin's error does not stop the others, and the
    /// next turn tries again.
    pub fn tick(&self, now: Instant) {
        self.runner.stop_if_idle(now);
        for plugin in &self.plugins {
            let id = &plugin.manifest().id;
            if self.tick_due(plugin, now) && self.require_on(id).is_ok() {
                if let Ok(mut ticked) = self.ticked.lock() {
                    ticked.insert(id.clone(), now);
                }
                let _ = self.tick_plugin(plugin);
            }
        }
    }

    fn tick_due(&self, plugin: &Arc<dyn Plugin>, now: Instant) -> bool {
        let Some(every) = plugin.tick_every() else {
            return false;
        };
        let Ok(ticked) = self.ticked.lock() else {
            return false;
        };
        ticked
            .get(&plugin.manifest().id)
            .is_none_or(|last| now.duration_since(*last) >= every)
    }

    fn tick_plugin(&self, plugin: &Arc<dyn Plugin>) -> Result<(), CoreError> {
        let id = &plugin.manifest().id;
        let ctx = self.context(id)?;
        let mut jobs = self.jobs()?;
        jobs.retain(|job| &job.plugin_id == id);
        let steps = plugin.tick(&ctx, &jobs)?;
        self.apply(id, &steps)
    }
}
