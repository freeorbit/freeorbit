//! Long jobs. Quitting pauses them. The next launch finds them paused, and
//! resuming continues from the plugin's last checkpoint.

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use dealphabet_plugin_api::{JobProgress, JobRun, JobSnapshot, JobState, Plugin, PluginError};
use rusqlite::{params, Connection, OptionalExtension};

use crate::error::CoreError;
use crate::files::FileStore;
use crate::permissions::PluginFlags;
use crate::secrets::SecretStore;

pub struct Gate {
    pub quit: AtomicBool,
    lock: Mutex<GateInner>,
    wake: Condvar,
}

struct GateInner {
    paused: HashSet<String>,
    busy: Option<String>,
}

impl Gate {
    pub fn new() -> Self {
        Self {
            quit: AtomicBool::new(false),
            lock: Mutex::new(GateInner {
                paused: HashSet::new(),
                busy: None,
            }),
            wake: Condvar::new(),
        }
    }

    pub fn wake(&self) {
        self.wake.notify_one();
    }

    pub fn pause(&self, job_id: &str) {
        if let Ok(mut inner) = self.lock.lock() {
            inner.paused.insert(job_id.to_owned());
        }
        self.wake.notify_one();
    }

    pub fn clear_pause(&self, job_id: &str) {
        if let Ok(mut inner) = self.lock.lock() {
            inner.paused.remove(job_id);
        }
    }

    pub fn clear_plugin(&self, plugin_id: &str) {
        let prefix = format!("{plugin_id}:");
        if let Ok(mut inner) = self.lock.lock() {
            inner.paused.retain(|id| !id.starts_with(&prefix));
        }
    }

    fn is_paused(&self, job_id: &str) -> bool {
        self.lock
            .lock()
            .map(|inner| inner.paused.contains(job_id))
            .unwrap_or(true)
    }

    fn set_busy(&self, job_id: Option<String>) {
        if let Ok(mut inner) = self.lock.lock() {
            inner.busy = job_id;
        }
    }

    pub fn busy_plugin(&self, plugin_id: &str) -> bool {
        self.lock
            .lock()
            .map(|inner| {
                inner
                    .busy
                    .as_deref()
                    .is_some_and(|id| id.starts_with(&format!("{plugin_id}:")))
            })
            .unwrap_or(false)
    }

    fn wait(&self) {
        let guard = match self.lock.lock() {
            Ok(guard) => guard,
            Err(_) => return,
        };
        let _ = self.wake.wait_timeout(guard, Duration::from_secs(2));
    }
}

struct Report {
    app_db: Arc<Mutex<Connection>>,
    job_id: String,
}

impl JobProgress for Report {
    fn report(&self, done: u64, total: u64, message: &str) {
        let Ok(db) = self.app_db.lock() else {
            return;
        };
        let _ = report(&db, &self.job_id, done, total, message);
    }
}

pub struct JobEnv {
    pub app_db: Arc<Mutex<Connection>>,
    pub plugins: Vec<Arc<dyn Plugin>>,
    pub plugin_dbs: Arc<Mutex<std::collections::HashMap<String, Arc<Mutex<Connection>>>>>,
    pub secrets: Arc<dyn SecretStore>,
    pub files: Arc<FileStore>,
    pub data_dir: std::path::PathBuf,
    pub gate: Arc<Gate>,
}

pub fn spawn(env: JobEnv) -> JoinHandle<()> {
    std::thread::Builder::new()
        .name("dealphabet-jobs".into())
        .spawn(move || run(env))
        .expect("spawn the job thread")
}

fn run(env: JobEnv) {
    while !env.gate.quit.load(Ordering::Relaxed) {
        let Some(job) = next_running(&env) else {
            env.gate.wait();
            continue;
        };
        if env.gate.quit.load(Ordering::Relaxed)
            || env.gate.is_paused(&job.id)
            || !enabled(&env, &job.plugin_id)
        {
            let _ = set_state(&env, &job.id, JobState::Paused);
            continue;
        }
        env.gate.set_busy(Some(job.id.clone()));
        let outcome = match job_context(&env, &job) {
            Ok(ctx) => {
                let plugin = env
                    .plugins
                    .iter()
                    .find(|p| p.manifest().id == job.plugin_id);
                match plugin {
                    Some(plugin) => {
                        let mut pause = || {
                            env.gate.quit.load(Ordering::Relaxed)
                                || env.gate.is_paused(&job.id)
                                || !enabled(&env, &job.plugin_id)
                        };
                        // A plugin panic fails this job; the thread goes on.
                        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            plugin.run_job(&ctx, &job.kind, &mut pause)
                        }))
                        .unwrap_or_else(|panic| Err(PluginError::Other(panic_text(&*panic))))
                    }
                    None => Err(PluginError::Other("that plugin is not in this app".into())),
                }
            }
            Err(err) => Err(PluginError::Other(err.to_string())),
        };
        env.gate.set_busy(None);
        match outcome {
            Ok(JobRun::Finished) => {
                let _ = set_state(&env, &job.id, JobState::Done);
            }
            Ok(JobRun::Paused) => {
                let _ = set_state(&env, &job.id, JobState::Paused);
            }
            Err(err) => {
                let _ = fail(&env, &job.id, &err.to_string());
            }
        }
    }
}

/// The failure text for a job that panicked.
fn panic_text(panic: &(dyn std::any::Any + Send)) -> String {
    let detail = panic
        .downcast_ref::<&str>()
        .map(|text| (*text).to_owned())
        .or_else(|| panic.downcast_ref::<String>().cloned())
        .unwrap_or_default();
    format!("This job stopped on an internal error. {detail}")
        .trim_end()
        .to_owned()
}

/// Record how far a job has got.
pub(crate) fn report(
    db: &Connection,
    id: &str,
    done: u64,
    total: u64,
    message: &str,
) -> Result<(), CoreError> {
    db.execute(
        "UPDATE job SET done = ?2, total = ?3, message = ?4 WHERE id = ?1",
        params![id, done as i64, total as i64, message],
    )?;
    Ok(())
}

/// Mark a job failed, with the reason the user sees.
pub(crate) fn set_failed(db: &Connection, id: &str, message: &str) -> Result<(), CoreError> {
    db.execute(
        "UPDATE job SET state = 'failed', message = ?2 WHERE id = ?1",
        params![id, message],
    )?;
    Ok(())
}

/// Mark a job paused, so it can carry on later.
pub(crate) fn set_paused(db: &Connection, id: &str) -> Result<(), CoreError> {
    db.execute("UPDATE job SET state = 'paused' WHERE id = ?1", params![id])?;
    Ok(())
}

/// A quit leaves a running job paused, so the next launch can resume it.
pub fn pause_interrupted(db: &Connection) -> Result<(), CoreError> {
    db.execute(
        "UPDATE job SET state = 'paused' WHERE state = 'running'",
        [],
    )?;
    Ok(())
}

pub fn list(db: &Connection) -> Result<Vec<JobSnapshot>, CoreError> {
    let mut stmt = db.prepare(
        "SELECT id, plugin_id, kind, title, part, state, done, total, message FROM job ORDER BY id",
    )?;
    let rows = stmt
        .query_map([], |row| {
            Ok(JobSnapshot {
                id: row.get(0)?,
                plugin_id: row.get(1)?,
                kind: row.get(2)?,
                title: row.get(3)?,
                part: row.get(4)?,
                state: parse_state(&row.get::<_, String>(5)?),
                done: row.get::<_, i64>(6)? as u64,
                total: row.get::<_, i64>(7)? as u64,
                message: row.get(8)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn start(
    db: &Connection,
    plugin_id: &str,
    kind: &str,
    title: &str,
    part: &str,
) -> Result<JobSnapshot, CoreError> {
    let id = job_id(plugin_id, kind);
    db.execute(
        "INSERT INTO job (id, plugin_id, kind, state, title, part, done, total, message)
         VALUES (?1, ?2, ?3, 'running', ?4, ?5, 0, 0, '')
         ON CONFLICT(id) DO UPDATE SET
            state = 'running', title = ?4, part = ?5, done = 0, total = 0, message = ''",
        params![id, plugin_id, kind, title, part],
    )?;
    Ok(snapshot(db, &id)?.expect("the job was just written"))
}

pub fn resume_plugin(db: &Connection, plugin_id: &str) -> Result<(), CoreError> {
    db.execute(
        "UPDATE job SET state = 'running' WHERE plugin_id = ?1 AND state = 'paused'",
        params![plugin_id],
    )?;
    Ok(())
}

pub fn pause_plugin(db: &Connection, plugin_id: &str) -> Result<(), CoreError> {
    db.execute(
        "UPDATE job SET state = 'paused' WHERE plugin_id = ?1 AND state = 'running'",
        params![plugin_id],
    )?;
    Ok(())
}

pub fn delete_plugin(db: &Connection, plugin_id: &str) -> Result<(), CoreError> {
    db.execute("DELETE FROM job WHERE plugin_id = ?1", params![plugin_id])?;
    Ok(())
}

pub fn delete_job(db: &Connection, plugin_id: &str, kind: &str) -> Result<(), CoreError> {
    db.execute(
        "DELETE FROM job WHERE id = ?1",
        params![job_id(plugin_id, kind)],
    )?;
    Ok(())
}

pub fn job_id(plugin_id: &str, kind: &str) -> String {
    format!("{plugin_id}:{kind}")
}

fn snapshot(db: &Connection, id: &str) -> Result<Option<JobSnapshot>, CoreError> {
    Ok(list(db)?.into_iter().find(|job| job.id == id))
}

fn next_running(env: &JobEnv) -> Option<JobSnapshot> {
    let db = env.app_db.lock().ok()?;
    list(&db)
        .ok()?
        .into_iter()
        .find(|job| job.state == JobState::Running && job.plugin_id != crate::ai::models::APP_JOBS)
}

fn set_state(env: &JobEnv, id: &str, state: JobState) -> Result<(), CoreError> {
    let db = env.app_db.lock().map_err(|_| CoreError::StorageLock)?;
    let label = match state {
        JobState::Paused => "paused",
        JobState::Done => "done",
        JobState::Running => "running",
        JobState::Failed => "failed",
        JobState::Queued => "queued",
    };
    db.execute(
        "UPDATE job SET state = ?2 WHERE id = ?1",
        params![id, label],
    )?;
    Ok(())
}

fn fail(env: &JobEnv, id: &str, message: &str) -> Result<(), CoreError> {
    let db = env.app_db.lock().map_err(|_| CoreError::StorageLock)?;
    set_failed(&db, id, message)
}

fn enabled(env: &JobEnv, plugin_id: &str) -> bool {
    let Ok(db) = env.app_db.lock() else {
        return false;
    };
    let flags = flags_query(&db, plugin_id).unwrap_or(PluginFlags {
        installed: false,
        enabled: false,
    });
    flags.installed && flags.enabled
}

fn job_context(
    env: &JobEnv,
    job: &JobSnapshot,
) -> Result<dealphabet_plugin_api::PluginContext, CoreError> {
    let plugin = env
        .plugins
        .iter()
        .find(|p| p.manifest().id == job.plugin_id)
        .ok_or_else(|| {
            CoreError::Plugin(PluginError::Other("that plugin is not in this app".into()))
        })?;
    let db = open_plugin_db(env, plugin.as_ref())?;
    let progress = Arc::new(Report {
        app_db: env.app_db.clone(),
        job_id: job.id.clone(),
    });
    Ok(dealphabet_plugin_api::PluginContext::new(
        job.plugin_id.clone(),
        db,
        env.secrets.clone(),
        env.files.clone(),
        env.files.clone(),
        progress,
    ))
}

fn open_plugin_db(env: &JobEnv, plugin: &dyn Plugin) -> Result<Arc<Mutex<Connection>>, CoreError> {
    let id = &plugin.manifest().id;
    let mut dbs = env.plugin_dbs.lock().map_err(|_| CoreError::StorageLock)?;
    if let Some(db) = dbs.get(id) {
        return Ok(db.clone());
    }
    let conn = crate::storage::open_plugin_db(&env.data_dir, id, plugin.migrations())?;
    let db = Arc::new(Mutex::new(conn));
    dbs.insert(id.clone(), db.clone());
    Ok(db)
}

fn parse_state(value: &str) -> JobState {
    match value {
        "queued" => JobState::Queued,
        "running" => JobState::Running,
        "paused" => JobState::Paused,
        "failed" => JobState::Failed,
        "done" => JobState::Done,
        _ => JobState::Failed,
    }
}

/// Used by `enabled` without making `Core::flags` public.
pub fn flags_query(db: &Connection, plugin_id: &str) -> Result<PluginFlags, CoreError> {
    let row = db
        .query_row(
            "SELECT installed, enabled FROM plugin_state WHERE id = ?1",
            params![plugin_id],
            |row| Ok((row.get::<_, bool>(0)?, row.get::<_, bool>(1)?)),
        )
        .optional()?;
    let (installed, enabled) = row.unwrap_or((false, false));
    Ok(PluginFlags { installed, enabled })
}
