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

use crate::ai::fetch::{download_client, fetch, find_server, unpack_runner, Stop};
use crate::ai::runner::check_model;
use crate::data_folder::copy::MODELS;
use crate::storage::format_bytes;
use crate::{jobs, settings, Core, CoreError};

const DOWNLOAD_KIND: &str = "model-download";

/// One file the app will fetch, pinned so a changed file is refused.
#[derive(Debug, Clone)]
pub struct PinnedFile {
    pub url: String,
    pub bytes: u64,
    pub sha256: String,
}

#[derive(Debug, Clone)]
pub struct CatalogModel {
    pub id: String,
    pub label: String,
    /// How much memory it needs, in the words the screen uses.
    pub memory_label: String,
    pub recommended: bool,
    pub file_name: String,
    pub file: PinnedFile,
}

#[derive(Debug, Clone)]
pub struct CatalogRunner {
    pub build: String,
    pub file: PinnedFile,
}

/// What this app version can download.
#[derive(Debug, Clone)]
pub struct Catalog {
    pub runner: Option<CatalogRunner>,
    pub models: Vec<CatalogModel>,
}

/// A build of llama.cpp for this platform. None where the app has no build.
fn shipped_runner() -> Option<CatalogRunner> {
    let (asset, bytes, sha256) = if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        (
            "llama-b12017-bin-ubuntu-vulkan-x64.tar.gz",
            35_665_113,
            "e940a901831c2e157b6329b8738f6edd6b036889c07e4e39d4fc818831220f61",
        )
    } else if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        (
            "llama-b12017-bin-win-vulkan-x64.zip",
            37_514_219,
            "e3d43788fed7b2e5983320975cb21d91fbc2579698a497f0f8cecbe9c029312b",
        )
    } else {
        return None;
    };
    Some(CatalogRunner {
        build: "b12017".into(),
        file: PinnedFile {
            url: format!("https://github.com/ggml-org/llama.cpp/releases/download/b12017/{asset}"),
            bytes,
            sha256: sha256.into(),
        },
    })
}

/// A 1.2 MB model llama.cpp keeps for its own tests. A debug build lists only
/// this when `DEALPHABET_TEST_MODEL` is set, so a real run of the download, the
/// checksum, and the runner does not fetch gigabytes. A release build ignores it.
fn test_catalog() -> Option<Vec<CatalogModel>> {
    if !cfg!(debug_assertions) || std::env::var_os("DEALPHABET_TEST_MODEL").is_none() {
        return None;
    }
    let name = "stories260K-f32.gguf";
    let rev = "479896ec924af6d40fd419ab8f4d1eb2101de00d";
    Some(vec![CatalogModel {
        id: "test-stories".into(),
        label: "Test model".into(),
        memory_label: "very little".into(),
        recommended: true,
        file_name: name.into(),
        file: PinnedFile {
            url: format!(
                "https://huggingface.co/ggml-org/test-model-stories260K/resolve/{rev}/{name}"
            ),
            bytes: 1_185_376,
            sha256: "270cba1bd5109f42d03350f60406024560464db173c0e387d91f0426d3bd256d".into(),
        },
    }])
}

/// The list this app ships. Each address names a fixed revision of the file.
pub fn shipped_catalog() -> Catalog {
    let model = |id: &str,
                 label: &str,
                 memory: &str,
                 recommended,
                 repo: &str,
                 rev: &str,
                 name: &str,
                 bytes,
                 sha: &str| {
        CatalogModel {
            id: id.into(),
            label: label.into(),
            memory_label: memory.into(),
            recommended,
            file_name: name.into(),
            file: PinnedFile {
                url: format!("https://huggingface.co/google/{repo}/resolve/{rev}/{name}"),
                bytes,
                sha256: sha.into(),
            },
        }
    };
    Catalog {
        runner: shipped_runner(),
        models: test_catalog().unwrap_or_else(|| {
            vec![
                model(
                    "gemma-4-e4b",
                    "Gemma 4 E4B",
                    "about 8 GB",
                    true,
                    "gemma-4-E4B-it-qat-q4_0-gguf",
                    "4b4a2c1d584be7264f87aac328a1bc739ce81b6c",
                    "gemma-4-E4B_q4_0-it.gguf",
                    5_154_941_280,
                    "676c35070db6dbe52f93e9c864ee0fba4eddea94b9c875d9cb10daff453fbaee",
                ),
                model(
                    "gemma-4-26b",
                    "Gemma 4 26B",
                    "about 18 GB",
                    false,
                    "gemma-4-26B-A4B-it-qat-q4_0-gguf",
                    "d1c082be9cf3c8a514acf63b8761f4b41935842e",
                    "gemma-4-26B_q4_0-it.gguf",
                    14_439_363_584,
                    "3eca3b8f6d7baf218a7dd6bba5fb59a56ee25fe2d567b6f5f589b4f697eca51d",
                ),
            ]
        }),
    }
}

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
}

/// A download under way, or one that stopped with a reason.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DownloadState {
    pub model_id: String,
    pub label: String,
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
    jobs::job_id(jobs::APP_JOBS, DOWNLOAD_KIND)
}

/// What a download thread needs from core.
struct DownloadRun {
    app_db: Arc<Mutex<Connection>>,
    data_dir: PathBuf,
    runner: Option<CatalogRunner>,
    model: CatalogModel,
    control: Arc<DownloadControl>,
}

impl DownloadRun {
    /// Show the bytes fetched so far on the job row.
    fn report(&self, done: u64, total: u64) {
        let Ok(db) = self.app_db.lock() else {
            return;
        };
        let message = format!("{} of {}", format_bytes(done), format_bytes(total));
        let _ = jobs::report(&db, &job_id(), done, total, &message);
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
                let _ = settings::set(&db, &ready_key(&self.model.id), "true");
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
                let _ = jobs::set_paused(&db, &job_id());
            }
            Err(Stop::Failed(message)) => {
                let _ = jobs::set_failed(&db, &job_id(), &message);
            }
        }
        self.control.running.store(false, Ordering::SeqCst);
    }
}

/// The setting that says a model was downloaded and seen to answer.
fn ready_key(model_id: &str) -> String {
    format!("model_ready:{model_id}")
}

/// Clear the job row and the note of which model it was for.
fn finish(db: &Connection) {
    let _ = jobs::delete_job(db, jobs::APP_JOBS, DOWNLOAD_KIND);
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
            let key = ready_key(&model.id);
            let flagged = settings::get_flag(&*self.app_db()?, &key)?;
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
        let options = catalog
            .models
            .iter()
            .map(|model| ModelOption {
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
        let job = jobs::list(&db)?.into_iter().find(|job| job.id == job_id());
        let download = model_id.zip(job).map(|(id, job)| {
            let label = catalog
                .models
                .iter()
                .find(|model| model.id == id)
                .map_or_else(|| id.clone(), |model| model.label.clone());
            DownloadState {
                model_id: id,
                label,
                percent: job
                    .done
                    .saturating_mul(100)
                    .checked_div(job.total)
                    .unwrap_or(0) as u32,
                message: job.message,
                failed: job.state == dealphabet_plugin_api::JobState::Failed,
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
        {
            let db = self.app_db()?;
            jobs::delete_job(&db, jobs::APP_JOBS, DOWNLOAD_KIND)?;
            jobs::start(&db, jobs::APP_JOBS, DOWNLOAD_KIND, "Downloading model", "")?;
            settings::set(&db, settings::DOWNLOADING_MODEL, &model.id)?;
        }
        self.download.cancel.store(false, Ordering::SeqCst);
        self.download.pause.store(false, Ordering::SeqCst);
        self.download.running.store(true, Ordering::SeqCst);
        let run = DownloadRun {
            app_db: self.app_db.clone(),
            data_dir: self.data_dir.clone(),
            runner: self.catalog()?.runner,
            model,
            control: self.download.clone(),
        };
        std::thread::Builder::new()
            .name("dealphabet-download".into())
            .spawn(move || run.run())?;
        Ok(())
    }

    /// Carry on a download a quit interrupted, if the assistant is still on.
    pub(crate) fn resume_model_download(&self) -> Result<(), CoreError> {
        let model_id = settings::get(&*self.app_db()?, settings::DOWNLOADING_MODEL)?;
        let job = jobs::list(&*self.app_db()?)?
            .into_iter()
            .find(|job| job.id == job_id());
        let paused = job.is_some_and(|job| job.state == dealphabet_plugin_api::JobState::Paused);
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
        if self.download.is_running() {
            return Err(CoreError::Refused(
                "Wait for the download to finish.".into(),
            ));
        }
        // A running model's file cannot go while the runner holds it.
        self.runner.stop();
        let folder = models_dir(&self.data_dir).join(&model.id);
        if folder.exists() {
            fs::remove_dir_all(folder)?;
        }
        let db = self.app_db()?;
        settings::clear(&db, &ready_key(&model.id))?;
        if settings::get(&db, settings::DEFAULT_MODEL)?.as_deref() == Some(model_id) {
            settings::clear(&db, settings::DEFAULT_MODEL)?;
        }
        drop(db);
        self.clear_plugin_models(model_id)?;
        settings::app_state(&*self.app_db()?)
    }

    /// Ask a running download to stop and keep its place, for a folder move.
    pub(crate) fn pause_download(&self) {
        self.download.pause();
    }
}
