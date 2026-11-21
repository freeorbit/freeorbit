//! What the app asks of jobs: start, pause, resume, and drop them (APP-06,
//! APP-10, APP-11).

use std::time::Duration;

use freeorbit_plugin_api::JobSnapshot;

use crate::{Core, CoreError};

/// How long a pause waits for a job to reach its next checkpoint.
const IDLE_WAIT: Duration = Duration::from_secs(30);
/// How long dropping a job waits for it to stop. The row is gone, so a job
/// still running ends at its next checkpoint either way.
const DELETE_WAIT: Duration = Duration::from_secs(2);

impl Core {
    /// Every job the app knows, with its progress.
    pub fn jobs(&self) -> Result<Vec<JobSnapshot>, CoreError> {
        let db = self.app_db()?;
        crate::storage::jobs::list(&db)
    }

    /// Start a job, or start it again from the beginning of the shell's row.
    /// The plugin keeps its own checkpoint unless it clears that itself.
    pub fn start_job(
        &self,
        plugin_id: &str,
        kind: &str,
        title: &str,
        part: &str,
    ) -> Result<JobSnapshot, CoreError> {
        self.require_on(plugin_id)?;
        let id = crate::storage::jobs::job_id(plugin_id, kind);
        self.gate.clear_pause(&id);
        let snap = {
            let db = self.app_db()?;
            crate::storage::jobs::start(&db, plugin_id, kind, title, part)?
        };
        self.gate.wake();
        Ok(snap)
    }

    /// Record a job as paused without running it, for a saved test state. The
    /// plugin's own checkpoint says how far it got.
    pub fn add_paused_job(
        &self,
        plugin_id: &str,
        kind: &str,
        title: &str,
        part: &str,
    ) -> Result<(), CoreError> {
        self.require_on(plugin_id)?;
        let db = self.app_db()?;
        crate::storage::jobs::start(&db, plugin_id, kind, title, part)?;
        crate::storage::jobs::pause_plugin(&db, plugin_id)
    }

    /// Continue paused jobs for one plugin (APP-11).
    pub fn resume_jobs(&self, plugin_id: &str) -> Result<(), CoreError> {
        self.require_on(plugin_id)?;
        self.gate.clear_plugin(plugin_id);
        {
            let db = self.app_db()?;
            crate::storage::jobs::resume_plugin(&db, plugin_id)?;
        }
        self.gate.wake();
        Ok(())
    }

    /// Ask this plugin's running jobs to stop at their next checkpoint
    /// (APP-06, APP-10). It does not wait; a caller that must waits on the gate.
    pub fn pause_plugin_jobs(&self, plugin_id: &str) -> Result<(), CoreError> {
        let ids: Vec<String> = {
            let db = self.app_db()?;
            crate::storage::jobs::list(&db)?
                .into_iter()
                .filter(|job| job.plugin_id == plugin_id)
                .map(|job| job.id)
                .collect()
        };
        for id in &ids {
            self.gate.pause(id);
        }
        {
            let db = self.app_db()?;
            crate::storage::jobs::pause_plugin(&db, plugin_id)?;
        }
        Ok(())
    }

    /// Pause a plugin's jobs and refuse unless they have stopped, before its
    /// data or secrets go (SEC-057). A job stops at its next checkpoint, so a
    /// long one is waited for, as for a backup.
    pub(crate) fn stop_plugin_jobs(&self, plugin_id: &str) -> Result<(), CoreError> {
        self.pause_plugin_jobs(plugin_id)?;
        if !self.gate.wait_idle(plugin_id, IDLE_WAIT) {
            return Err(CoreError::Refused(
                "A job is still stopping. Try again in a moment.".into(),
            ));
        }
        Ok(())
    }

    /// Pause every plugin's jobs and wait until none is running.
    pub fn pause_all_jobs(&self) -> Result<(), CoreError> {
        let ids: Vec<String> = self
            .plugins
            .iter()
            .map(|plugin| plugin.manifest().id.clone())
            .collect();
        for id in &ids {
            self.pause_plugin_jobs(id)?;
        }
        self.pause_download();
        let waited = std::time::Instant::now();
        // One wait for every plugin and the model download together.
        while ids.iter().any(|id| self.gate.busy_plugin(id)) || self.download.is_running() {
            if waited.elapsed() > IDLE_WAIT {
                return Err(CoreError::Refused(
                    "A job is still stopping. Try again in a moment.".into(),
                ));
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        Ok(())
    }

    /// Drop one job row after it has stopped.
    pub fn delete_job(&self, plugin_id: &str, kind: &str) -> Result<(), CoreError> {
        let id = crate::storage::jobs::job_id(plugin_id, kind);
        self.gate.pause(&id);
        {
            let db = self.app_db()?;
            crate::storage::jobs::delete_job(&db, plugin_id, kind)?;
        }
        self.gate.wait_idle(plugin_id, DELETE_WAIT);
        Ok(())
    }
}
