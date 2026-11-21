//! The vetted model list and downloads (APP-13). Every file is pinned by size
//! and checksum, so a changed file is refused. A download has its own thread,
//! because a job on the shared runner would hold up every plugin's jobs for
//! as long as a model takes. It still shows in the job list, and it carries
//! on after a quit from what is already on disk.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use reqwest::blocking::Client;
use rusqlite::Connection;
use serde::Serialize;
use specta::Type;

use crate::ai::local::catalog::{Catalog, CatalogModel, CatalogRunner};
use crate::ai::local::fetch::{download_client, fetch, find_server, unpack_runner, Stop};
use crate::ai::local::runner::check_model;
use crate::data_folder::copy::MODELS;
use crate::storage::sizes::format_bytes;
use crate::{jobs, storage::settings, Core, CoreError};

const DOWNLOAD_KIND: &str = "model-download";

/// One line of the Download row.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ModelOption {
    pub id: String,
    pub label: String,
    pub size_label: String,
    pub memory_label: String,
    pub recommended: bool,
    pub downloaded: bool,
    /// This computer has less memory than the model needs: warned, never
    /// blocked (APP-13.11).
    pub short_of_memory: bool,
    /// The data folder's disk has less free space than the download: warned,
    /// never blocked (D-APP-061).
    pub short_of_disk: bool,
}

/// A download under way, or one that stopped with a reason.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DownloadState {
    pub model_id: String,
    pub label: String,
    /// The whole download's size, such as "5.2 GB"; empty until it is known.
    pub size: String,
    pub percent: u32,
    pub message: String,
    pub failed: bool,
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ModelStatus {
    /// False on a platform the app has no runner for.
    pub can_download: bool,
    pub options: Vec<ModelOption>,
    pub download: Option<DownloadState>,
}

/// What a download thread and core share.
#[derive(Default)]
pub struct DownloadControl {
    running: AtomicBool,
    cancel: AtomicBool,
    pause: AtomicBool,
}

impl DownloadControl {
    pub(crate) fn pause(&self) {
        self.pause.store(true, Ordering::SeqCst);
    }

    pub(crate) fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    /// Claim the one download slot, given back when the guard drops. Two
    /// commands can run at once on the blocking pool, so only the one that
    /// flips the flag goes on (SEC-102).
    fn claim(self: &Arc<Self>) -> Option<NotRunning> {
        self.running
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
            .then(|| NotRunning(self.clone()))
    }

    pub(crate) fn should_stop(&self) -> bool {
        self.cancel.load(Ordering::SeqCst) || self.pause.load(Ordering::SeqCst)
    }
}

fn models_dir(data_dir: &Path) -> PathBuf {
    data_dir.join(MODELS)
}

fn model_path(data_dir: &Path, model: &CatalogModel) -> PathBuf {
    models_dir(data_dir).join(&model.id).join(&model.file_name)
}

fn runner_dir(data_dir: &Path, runner: &CatalogRunner) -> PathBuf {
    models_dir(data_dir).join("runner").join(&runner.build)
}

/// Where a model the plugin picked runs.
pub(crate) enum ModelHome {
    /// Not on the app's list, so Ollama has it.
    Ollama,
    /// Downloaded and checked, with the runner and the model file.
    Downloaded { server: PathBuf, file: PathBuf },
    /// On the app's list, without a checked download or a runner to run it.
    Missing,
}

/// The job row of the download.
fn job_id() -> String {
    crate::storage::jobs::job_id(crate::storage::jobs::APP_JOBS, DOWNLOAD_KIND)
}

/// The whole percent of `total` that `done` is, 0 while the total is unknown.
fn percent(done: u64, total: u64) -> u32 {
    let whole = done.saturating_mul(100).checked_div(total).unwrap_or(0);
    u32::try_from(whole).unwrap_or(u32::MAX)
}

/// The whole percent fetched, as the throttle's phase, so each new percent is
/// written at once.
fn percent_phase(done: u64, total: u64) -> String {
    percent(done, total).to_string()
}

/// What a download thread needs from core.
struct DownloadRun {
    app_db: Arc<Mutex<Connection>>,
    data_dir: PathBuf,
    runner: Option<CatalogRunner>,
    model: CatalogModel,
    control: Arc<DownloadControl>,
    /// One write per quarter second, not one per network read (PERF-016).
    throttle: jobs::Throttle,
    /// The download slot, given back however the run ends, or when a thread
    /// that never started drops it (ERR-023, ERR-080).
    _slot: NotRunning,
}

impl DownloadRun {
    /// Show the bytes fetched so far on the job row.
    fn report(&self, done: u64, total: u64) {
        // Each whole percent is written, so a download that stalls shows
        // where it got to; between them, at most four writes a second
        // (PERF-016).
        if !self.throttle.due(done, total, &percent_phase(done, total)) {
            return;
        }
        let Ok(db) = self.app_db.lock() else {
            return;
        };
        let message = format!("{} of {}", format_bytes(done), format_bytes(total));
        let _ = crate::storage::jobs::report(&db, &job_id(), done, total, &message);
    }

    /// The runner program, fetched and unpacked unless it is already here.
    fn fetch_runner(&self, client: &Client) -> Result<PathBuf, Stop> {
        let Some(runner) = &self.runner else {
            return Err(Stop::Failed(
                "The app has no model runner for this computer.".into(),
            ));
        };
        let folder = runner_dir(&self.data_dir, runner);
        if let Some(found) = find_server(&folder) {
            return Ok(found);
        }
        let name = runner
            .file
            .url
            .rsplit('/')
            .next()
            .unwrap_or("runner.tar.gz");
        let archive = models_dir(&self.data_dir).join("runner").join(name);
        if !archive.is_file() {
            fetch(client, &runner.file, &archive, &self.control, &|done| {
                self.report(done, runner.file.bytes)
            })?;
        }
        unpack_runner(&archive, &folder)?;
        fs::remove_file(&archive)?;
        find_server(&folder)
            .ok_or_else(|| Stop::Failed("The runner archive had no server in it.".into()))
    }

    /// Fetch what is missing, then see the model answer.
    fn work(&self) -> Result<(), Stop> {
        let client = download_client()?;
        let server = self.fetch_runner(&client)?;
        let model = model_path(&self.data_dir, &self.model);
        if !model.is_file() {
            fetch(&client, &self.model.file, &model, &self.control, &|done| {
                self.report(done, self.model.file.bytes)
            })?;
        }
        check_model(&server, &model, &self.control)
    }

    /// Run to the end, and leave the job list and settings saying how it went.
    fn run(self) {
        // A panic here must not leave the job looking as if it still runs.
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.work()))
            .unwrap_or_else(|_| {
                Err(Stop::Failed(
                    "The download stopped on an internal error.".into(),
                ))
            });
        let Ok(db) = self.app_db.lock() else { return };
        let cancelled = self.control.cancel.load(Ordering::SeqCst);
        match outcome {
            Ok(()) => {
                let _ = settings::set_model_ready(&db, &self.model.id, true);
                if matches!(settings::get(&db, settings::DEFAULT_MODEL), Ok(None)) {
                    let _ = settings::set(&db, settings::DEFAULT_MODEL, &self.model.id);
                }
                finish(&db);
            }
            Err(Stop::Asked) if cancelled => {
                let part = model_path(&self.data_dir, &self.model).with_extension("part");
                let _ = fs::remove_file(part);
                finish(&db);
            }
            Err(Stop::Asked) => {
                let _ = crate::storage::jobs::set_paused(&db, &job_id());
            }
            Err(Stop::Failed(message)) => {
                let _ = crate::storage::jobs::set_failed(&db, &job_id(), &message);
            }
        }
    }
}

/// Clears the running flag when dropped, so no early return leaves a download
/// that looks under way and blocks the next one (ERR-023).
struct NotRunning(Arc<DownloadControl>);

impl Drop for NotRunning {
    fn drop(&mut self) {
        self.0.running.store(false, Ordering::SeqCst);
    }
}

/// Clear the job row and the note of which model it was for.
fn finish(db: &Connection) {
    let _ = crate::storage::jobs::delete_job(db, crate::storage::jobs::APP_JOBS, DOWNLOAD_KIND);
    let _ = settings::clear(db, settings::DOWNLOADING_MODEL);
}

impl Core {
    /// A model on the list, or a refusal.
    fn catalog_model(&self, model_id: &str) -> Result<CatalogModel, CoreError> {
        let catalog = self.catalog()?;
        catalog
            .models
            .into_iter()
            .find(|model| model.id == model_id)
            .ok_or_else(|| CoreError::Refused("That model is not on the app's list.".into()))
    }

    /// The list in use, shipped or from a test.
    fn catalog(&self) -> Result<Catalog, CoreError> {
        Ok(self
            .catalog
            .lock()
            .map_err(|_| CoreError::StorageLock)?
            .clone())
    }

    /// Use another list. A test points this at a local server.
    pub fn use_catalog(&self, catalog: Catalog) -> Result<(), CoreError> {
        *self.catalog.lock().map_err(|_| CoreError::StorageLock)? = catalog;
        Ok(())
    }

    /// Where a model runs. One on the app's list never goes to Ollama, so what
    /// the user asks stays on this computer even when its runner has gone.
    pub(crate) fn model_home(&self, model_id: &str) -> Result<ModelHome, CoreError> {
        let catalog = self.catalog()?;
        let Some(model) = catalog.models.iter().find(|model| model.id == model_id) else {
            return Ok(ModelHome::Ollama);
        };
        let ready = self.ready_models()?.iter().any(|(id, _)| id == model_id);
        let server = catalog
            .runner
            .as_ref()
            .and_then(|runner| find_server(&runner_dir(&self.data_dir, runner)));
        Ok(match server {
            Some(server) if ready => ModelHome::Downloaded {
                server,
                file: model_path(&self.data_dir, model),
            },
            _ => ModelHome::Missing,
        })
    }

    /// Whether the model runner is up, to tell a stopped one from a running one.
    pub fn model_runner_running(&self) -> bool {
        self.runner.is_running()
    }

    /// Stop the model runner now, as the app quits or restarts.
    pub fn stop_model_runner(&self) {
        self.runner.stop();
    }

    /// Models the app has downloaded and seen answer, with their names.
    pub(crate) fn ready_models(&self) -> Result<Vec<(String, String)>, CoreError> {
        let mut ready = Vec::new();
        for model in self.catalog()?.models {
            let flagged = settings::is_model_ready(&*self.app_db()?, &model.id)?;
            if flagged && model_path(&self.data_dir, &model).is_file() {
                ready.push((model.id, model.label));
            }
        }
        Ok(ready)
    }

    /// The Download row, and any download under way (APP-13).
    pub fn model_status(&self) -> Result<ModelStatus, CoreError> {
        let catalog = self.catalog()?;
        let ready = self.ready_models()?;
        // The warnings matter before a download starts, so a download under
        // way, read again on each job change, skips reading the machine.
        let (memory, disk) = if self.download.is_running() {
            (None, None)
        } else {
            (
                super::machine::total_memory(),
                super::machine::free_space(&self.data_dir),
            )
        };
        let options = catalog
            .models
            .iter()
            .map(|model| ModelOption {
                short_of_memory: super::machine::short_of(
                    super::machine::memory_needed(&model.memory_label),
                    memory,
                ),
                short_of_disk: !ready.iter().any(|(id, _)| id == &model.id)
                    && super::machine::short_of(Some(model.file.bytes), disk),
                id: model.id.clone(),
                label: model.label.clone(),
                size_label: format_bytes(model.file.bytes),
                memory_label: model.memory_label.clone(),
                recommended: model.recommended,
                downloaded: ready.iter().any(|(id, _)| id == &model.id),
            })
            .collect();
        let db = self.app_db()?;
        let model_id = settings::get(&db, settings::DOWNLOADING_MODEL)?;
        let job = crate::storage::jobs::list(&db)?
            .into_iter()
            .find(|job| job.id == job_id());
        let download = model_id.zip(job).map(|(id, job)| {
            let label = catalog
                .models
                .iter()
                .find(|model| model.id == id)
                .map_or_else(|| id.clone(), |model| model.label.clone());
            DownloadState {
                model_id: id,
                label,
                size: if job.total > 0 {
                    format_bytes(job.total)
                } else {
                    String::new()
                },
                percent: percent(job.done, job.total),
                message: job.message,
                failed: job.state == freeorbit_plugin_api::JobState::Failed,
            }
        });
        Ok(ModelStatus {
            can_download: catalog.runner.is_some(),
            options,
            download,
        })
    }

    /// Start downloading a listed model, only because the user pressed Download.
    pub fn start_model_download(&self, model_id: &str) -> Result<(), CoreError> {
        let model = self.catalog_model(model_id)?;
        if !self.assistant_settings()?.on {
            return Err(CoreError::Refused("Turn the assistant on first.".into()));
        }
        if self.download.is_running() {
            return Err(CoreError::Refused("A download is already running.".into()));
        }
        self.begin_download(model)
    }

    /// Note the download and start its thread, unless one is under way.
    fn begin_download(&self, model: CatalogModel) -> Result<(), CoreError> {
        let Some(slot) = self.download.claim() else {
            return Err(CoreError::Refused("A download is already running.".into()));
        };
        // Anything that fails from here drops the slot (ERR-023, SEC-102).
        // The catalog is read before the job row is written, so its failure
        // leaves no row behind (ERR-080).
        let runner = self.catalog()?.runner;
        {
            let db = self.app_db()?;
            crate::storage::jobs::delete_job(&db, crate::storage::jobs::APP_JOBS, DOWNLOAD_KIND)?;
            crate::storage::jobs::start(
                &db,
                crate::storage::jobs::APP_JOBS,
                DOWNLOAD_KIND,
                "Downloading model",
                "",
            )?;
            settings::set(&db, settings::DOWNLOADING_MODEL, &model.id)?;
        }
        self.download.cancel.store(false, Ordering::SeqCst);
        self.download.pause.store(false, Ordering::SeqCst);
        let run = DownloadRun {
            app_db: self.app_db.clone(),
            data_dir: self.data_dir.clone(),
            runner,
            model,
            control: self.download.clone(),
            throttle: jobs::Throttle::default(),
            _slot: slot,
        };
        let started = std::thread::Builder::new()
            .name("freeorbit-download".into())
            .spawn(move || run.run());
        if let Err(error) = started {
            // The run was dropped with its slot. Clear the row it started, so
            // no Download looks under way, unless another start has claimed
            // the slot and written its own row since (ERR-080). The spawn's
            // error is what is returned.
            if let (Some(_slot), Ok(db)) = (self.download.claim(), self.app_db()) {
                finish(&db);
            }
            return Err(error.into());
        }
        Ok(())
    }

    /// Carry on a download a quit interrupted, if the assistant is still on.
    pub(crate) fn resume_model_download(&self) -> Result<(), CoreError> {
        let model_id = settings::get(&*self.app_db()?, settings::DOWNLOADING_MODEL)?;
        let job = crate::storage::jobs::list(&*self.app_db()?)?
            .into_iter()
            .find(|job| job.id == job_id());
        let paused = job.is_some_and(|job| job.state == freeorbit_plugin_api::JobState::Paused);
        if let (Some(id), true) = (model_id, paused) {
            if self.assistant_settings()?.on {
                if let Ok(model) = self.catalog_model(&id) {
                    self.begin_download(model)?;
                }
            }
        }
        Ok(())
    }

    /// Stop a download and delete what it fetched of the model (APP-13).
    pub fn cancel_model_download(&self) -> Result<(), CoreError> {
        if self.download.is_running() {
            self.download.cancel.store(true, Ordering::SeqCst);
            return Ok(());
        }
        let db = self.app_db()?;
        if let Some(id) = settings::get(&db, settings::DOWNLOADING_MODEL)? {
            drop(db);
            if let Ok(model) = self.catalog_model(&id) {
                let part = model_path(&self.data_dir, &model).with_extension("part");
                let _ = fs::remove_file(part);
            }
            finish(&*self.app_db()?);
        }
        Ok(())
    }

    /// Delete a downloaded model to get the space back (APP-13).
    pub fn remove_model(&self, model_id: &str) -> Result<settings::AppState, CoreError> {
        let model = self.catalog_model(model_id)?;
        // Hold the download slot while the files go, so no download starts
        // into the folder being removed (SEC-102).
        let Some(slot) = self.download.claim() else {
            return Err(CoreError::Refused(
                "Wait for the download to finish.".into(),
            ));
        };
        let removed = self.remove_model_files(model_id, &model);
        drop(slot);
        removed?;
        self.clear_plugin_models(model_id)?;
        settings::app_state(&*self.app_db()?)
    }

    /// The files and settings of one downloaded model.
    fn remove_model_files(&self, model_id: &str, model: &CatalogModel) -> Result<(), CoreError> {
        // A running model's file cannot go while the runner holds it.
        self.runner.stop();
        let folder = models_dir(&self.data_dir).join(&model.id);
        if folder.exists() {
            fs::remove_dir_all(folder)?;
        }
        let db = self.app_db()?;
        settings::set_model_ready(&db, &model.id, false)?;
        if settings::get(&db, settings::DEFAULT_MODEL)?.as_deref() == Some(model_id) {
            settings::clear(&db, settings::DEFAULT_MODEL)?;
        }
        Ok(())
    }

    /// Ask a running download to stop and keep its place, for a folder move.
    pub(crate) fn pause_download(&self) {
        self.download.pause();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // SEC-102: of two starts at once, only one claims the download slot.
    // ERR-080: the slot comes back when its guard drops, and only then.
    #[test]
    fn only_one_start_claims_the_download() {
        let control = Arc::new(DownloadControl::default());
        let claims: Vec<Option<NotRunning>> = (0..8)
            .map(|_| {
                let control = control.clone();
                std::thread::spawn(move || control.claim())
            })
            .collect::<Vec<_>>()
            .into_iter()
            .map(|thread| thread.join().unwrap())
            .collect();
        assert_eq!(claims.iter().filter(|claimed| claimed.is_some()).count(), 1);
        assert!(control.is_running());
        drop(claims);
        assert!(!control.is_running());
        assert!(control.claim().is_some());
    }

    // PERF-016 and APP-13: a new whole percent is written at once, so a
    // download that stalls shows where it got to; the same percent waits.
    #[test]
    fn each_new_percent_is_written_and_the_same_one_waits() {
        let throttle = jobs::Throttle::default();
        let total = 1_000;
        assert!(throttle.due(410, total, &percent_phase(410, total)));
        assert!(
            !throttle.due(415, total, &percent_phase(415, total)),
            "still 41%"
        );
        assert!(
            throttle.due(420, total, &percent_phase(420, total)),
            "42% at once"
        );
        assert_eq!(percent_phase(5, 0), "0", "no total yet");
    }
}
