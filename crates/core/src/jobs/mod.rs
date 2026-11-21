//! Long jobs. Quitting pauses them. The next launch finds them paused, and
//! resuming continues from the plugin's last checkpoint.

mod control;

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use freeorbit_plugin_api::{JobProgress, JobRun, JobSnapshot, JobState, Plugin, PluginError};
use rusqlite::{params, Connection, OptionalExtension};

use crate::app::secrets::SecretStore;
use crate::error::CoreError;
use crate::plugin_host::files::FileStore;
use crate::plugin_host::permissions::PluginFlags;

/// Pauses, quitting, and which job runs, shared by core and the job thread.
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
    /// A gate with nothing paused, no job running, and no quit asked.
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

    /// Wake the job thread, so it looks again at its jobs and what is paused.
    /// It takes the lock, so a wake sent as the thread starts to wait is not lost.
    pub fn wake(&self) {
        let _guard = self.lock.lock();
        self.wake.notify_one();
    }

    /// Ask a running job to stop at its next check.
    pub fn pause(&self, job_id: &str) {
        if let Ok(mut inner) = self.lock.lock() {
            inner.paused.insert(job_id.to_owned());
        }
        self.wake.notify_one();
    }

    /// Let a job run again.
    pub fn clear_pause(&self, job_id: &str) {
        if let Ok(mut inner) = self.lock.lock() {
            inner.paused.remove(job_id);
        }
    }

    /// Drop a plugin's pause requests.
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

    /// True while one of this plugin's jobs is running on the thread.
    pub fn busy_plugin(&self, plugin_id: &str) -> bool {
        self.lock
            .lock()
            .map(|inner| {
                inner
                    .busy
                    .as_deref()
                    .is_some_and(|id| id.starts_with(&format!("{plugin_id}:")))
            })
            // A poisoned lock cannot say the job stopped, so it reads as busy (SEC-057).
            .unwrap_or(true)
    }

    /// Wait until none of this plugin's jobs is running, for at most `limit`.
    /// False when one still is, so a caller can refuse instead of going on.
    pub fn wait_idle(&self, plugin_id: &str, limit: Duration) -> bool {
        let started = std::time::Instant::now();
        while self.busy_plugin(plugin_id) {
            if started.elapsed() >= limit {
                return false;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        true
    }

    fn wait(&self) {
        let guard = match self.lock.lock() {
            Ok(guard) => guard,
            Err(_) => return,
        };
        // Checked under the lock: a quit stored before this wait is seen here,
        // and one stored after it is woken, so a shutdown never waits the 2 s.
        if self.quit.load(Ordering::Relaxed) {
            return;
        }
        let _ = self.wake.wait_timeout(guard, Duration::from_secs(2));
    }
}

struct Report {
    app_db: Arc<Mutex<Connection>>,
    job_id: String,
    throttle: Throttle,
}

impl JobProgress for Report {
    fn report(&self, done: u64, total: u64, message: &str) {
        if !self.throttle.due(done, total, message) {
            return;
        }
        let Ok(db) = self.app_db.lock() else {
            return;
        };
        let _ = report(&db, &self.job_id, done, total, message);
    }
}

/// How often a job's progress is written to the app database at most. The
/// job list polls once a second, so more writes only cost syncs and lock
/// waits (PERF-003, PERF-016).
const REPORT_EVERY: Duration = Duration::from_millis(250);

/// Lets through the first report, each new phase, the first that reaches a
/// known total, and at most one report per `REPORT_EVERY` between. A total of
/// 0 means no end is known, and a report past its total is no new end: both
/// wait for the time limit like any other (PERF-003).
#[derive(Default)]
pub(crate) struct Throttle {
    last: Mutex<Option<Written>>,
}

/// The report last let through.
struct Written {
    at: Instant,
    phase: String,
    done: u64,
}

impl Throttle {
    /// Whether this report should be written. `phase` is what changing
    /// writes at once, such as a job's message.
    pub(crate) fn due(&self, done: u64, total: u64, phase: &str) -> bool {
        let Ok(mut last) = self.last.lock() else {
            return true;
        };
        let now = Instant::now();
        let due = match &*last {
            None => true,
            Some(seen) => {
                let reaches_end = total > 0 && done >= total && seen.done < total;
                reaches_end || seen.phase != phase || now.duration_since(seen.at) >= REPORT_EVERY
            }
        };
        if due {
            *last = Some(Written {
                at: now,
                phase: phase.to_owned(),
                done,
            });
        }
        due
    }
}

/// How often a running job reads its plugin's on/off flag at most. The flag
/// is a query under the app database lock, and a scan checks for a pause once
/// per message; an uninstall or a data delete pauses through the gate at once
/// (PERF-028).
const ENABLED_EVERY: Duration = Duration::from_millis(250);

/// The plugin's on/off flag, read again only once `ENABLED_EVERY` has passed.
#[derive(Default)]
struct EnabledCheck {
    last: Option<(Instant, bool)>,
}

impl EnabledCheck {
    fn check(&mut self, read: impl FnOnce() -> bool) -> bool {
        let now = Instant::now();
        match self.last {
            Some((at, on)) if now.duration_since(at) < ENABLED_EVERY => on,
            _ => {
                let on = read();
                self.last = Some((now, on));
                on
            }
        }
    }
}

/// What a job needs from core: the databases, the plugins, secrets, and files.
pub struct JobEnv {
    pub app_db: Arc<Mutex<Connection>>,
    pub plugins: Vec<Arc<dyn Plugin>>,
    pub plugin_dbs: crate::storage::PluginDbs,
    pub secrets: Arc<dyn SecretStore>,
    pub files: Arc<FileStore>,
    pub data_dir: std::path::PathBuf,
    pub gate: Arc<Gate>,
    pub claude_tasks: Arc<crate::ai::claude::ClaudeTasks>,
    /// The app's fixed day, if it has one (37g).
    pub today: freeorbit_plugin_api::AppDay,
    /// Hears every write, so pages refetch then (D-APP-081).
    pub changes: Arc<crate::changes::Changes>,
}

/// Start the thread that runs jobs, one at a time.
pub fn spawn(env: JobEnv) -> JoinHandle<()> {
    std::thread::Builder::new()
        .name("freeorbit-jobs".into())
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
                        let mut on = EnabledCheck::default();
                        let mut pause = || {
                            env.gate.quit.load(Ordering::Relaxed)
                                || env.gate.is_paused(&job.id)
                                || !on.check(|| enabled(&env, &job.plugin_id))
                        };
                        // A plugin panic fails this job; the thread goes on.
                        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            plugin.run_job(&ctx, &job.kind, &mut pause)
                        }))
                        .unwrap_or_else(|_| Err(PluginError::Other(PANICKED.to_owned())))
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

/// The failure text for a job that panicked. What the panic said helps no user.
const PANICKED: &str = "This job stopped on an internal error. Try again.";

/// Record how far a job has got.
pub(crate) fn report(
    db: &Connection,
    id: &str,
    done: u64,
    total: u64,
    message: &str,
) -> Result<(), CoreError> {
    let (owner, kind) = owner_kind(id);
    db.execute(
        "UPDATE job SET done_count = ?3, total_count = ?4, message = ?5
         WHERE ifnull(plugin_id, '') = ?1 AND kind = ?2",
        params![owner, kind, done as i64, total as i64, message],
    )?;
    Ok(())
}

/// Mark a job failed, with the reason the user sees.
pub(crate) fn set_failed(db: &Connection, id: &str, message: &str) -> Result<(), CoreError> {
    let (owner, kind) = owner_kind(id);
    db.execute(
        "UPDATE job SET state = 'failed', message = ?3 WHERE ifnull(plugin_id, '') = ?1 AND kind = ?2",
        params![owner, kind, message],
    )?;
    Ok(())
}

/// Mark a job paused, so it can carry on later.
pub(crate) fn set_paused(db: &Connection, id: &str) -> Result<(), CoreError> {
    let (owner, kind) = owner_kind(id);
    db.execute(
        "UPDATE job SET state = 'paused' WHERE ifnull(plugin_id, '') = ?1 AND kind = ?2",
        params![owner, kind],
    )?;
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

/// Every job, for the shell's status bar and the pages.
pub fn list(db: &Connection) -> Result<Vec<JobSnapshot>, CoreError> {
    let mut stmt = db.prepare(
        "SELECT ifnull(plugin_id, ?1), kind, title, part, state, done_count, total_count, message
         FROM job ORDER BY id",
    )?;
    let rows = stmt
        .query_map(params![APP_JOBS], |row| {
            let plugin_id: String = row.get(0)?;
            let kind: String = row.get(1)?;
            Ok(JobSnapshot {
                id: job_id(&plugin_id, &kind),
                plugin_id,
                kind,
                title: row.get(2)?,
                part: row.get(3)?,
                state: parse_state(&row.get::<_, String>(4)?),
                done: row.get::<_, i64>(5)? as u64,
                total: row.get::<_, i64>(6)? as u64,
                message: row.get(7)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

/// Put a job on the list as running, from no progress.
pub fn start(
    db: &Connection,
    plugin_id: &str,
    kind: &str,
    title: &str,
    part: &str,
) -> Result<JobSnapshot, CoreError> {
    let id = job_id(plugin_id, kind);
    db.execute(
        "INSERT INTO job (plugin_id, kind, state, title, part)
         VALUES (?1, ?2, 'running', ?3, ?4)
         ON CONFLICT(ifnull(plugin_id, ''), kind) DO UPDATE SET
            state = 'running', title = ?3, part = ?4, done_count = 0, total_count = 0, message = ''",
        params![owner(plugin_id), kind, title, part],
    )?;
    Ok(snapshot(db, &id)?.expect("the job was just written"))
}

/// Set this plugin's paused jobs running.
pub fn resume_plugin(db: &Connection, plugin_id: &str) -> Result<(), CoreError> {
    db.execute(
        "UPDATE job SET state = 'running' WHERE plugin_id = ?1 AND state = 'paused'",
        params![plugin_id],
    )?;
    Ok(())
}

/// Set this plugin's running jobs paused.
pub fn pause_plugin(db: &Connection, plugin_id: &str) -> Result<(), CoreError> {
    db.execute(
        "UPDATE job SET state = 'paused' WHERE plugin_id = ?1 AND state = 'running'",
        params![plugin_id],
    )?;
    Ok(())
}

/// Forget every job row of a plugin, for a delete or an uninstall (APP-08).
pub fn delete_plugin(db: &Connection, plugin_id: &str) -> Result<(), CoreError> {
    db.execute("DELETE FROM job WHERE plugin_id = ?1", params![plugin_id])?;
    Ok(())
}

/// Drop one job from the list.
pub fn delete_job(db: &Connection, plugin_id: &str, kind: &str) -> Result<(), CoreError> {
    db.execute(
        "DELETE FROM job WHERE ifnull(plugin_id, '') = ?1 AND kind = ?2",
        params![owner(plugin_id).unwrap_or(""), kind],
    )?;
    Ok(())
}

/// The owner of jobs that are the app's, not a plugin's. No plugin can use it.
pub(crate) const APP_JOBS: &str = freeorbit_plugin_api::RESERVED_ID;

/// A job's id outside the database, for a plugin's kind of job: one row per
/// kind. The row is keyed by its owner and kind (docs/app/data-model.md).
pub fn job_id(plugin_id: &str, kind: &str) -> String {
    format!("{plugin_id}:{kind}")
}

/// The job row's plugin: None for the app's own jobs.
fn owner(plugin_id: &str) -> Option<&str> {
    (plugin_id != APP_JOBS).then_some(plugin_id)
}

/// A job id's owner as the unique index reads it ('' for the app), and its kind.
fn owner_kind(id: &str) -> (&str, &str) {
    let (plugin_id, kind) = id.split_once(':').unwrap_or((id, ""));
    (owner(plugin_id).unwrap_or(""), kind)
}

fn snapshot(db: &Connection, id: &str) -> Result<Option<JobSnapshot>, CoreError> {
    Ok(list(db)?.into_iter().find(|job| job.id == id))
}

fn next_running(env: &JobEnv) -> Option<JobSnapshot> {
    let db = env.app_db.lock().ok()?;
    list(&db)
        .ok()?
        .into_iter()
        .find(|job| job.state == JobState::Running && job.plugin_id != APP_JOBS)
}

fn set_state(env: &JobEnv, id: &str, state: JobState) -> Result<(), CoreError> {
    let db = env.app_db.lock().map_err(|_| CoreError::StorageLock)?;
    let label = match state {
        JobState::Paused => "paused",
        JobState::Done => "done",
        JobState::Running => "running",
        JobState::Failed => "failed",
    };
    let (owner, kind) = owner_kind(id);
    db.execute(
        "UPDATE job SET state = ?3 WHERE ifnull(plugin_id, '') = ?1 AND kind = ?2",
        params![owner, kind, label],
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
) -> Result<freeorbit_plugin_api::PluginContext, CoreError> {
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
        throttle: Throttle::default(),
    });
    Ok(freeorbit_plugin_api::PluginContext::new(
        job.plugin_id.clone(),
        db,
        env.secrets.clone(),
        env.files.clone(),
        env.files.clone(),
        progress,
        env.claude_tasks.clone(),
    )
    .with_today(env.today.clone()))
}

fn open_plugin_db(env: &JobEnv, plugin: &dyn Plugin) -> Result<Arc<Mutex<Connection>>, CoreError> {
    crate::storage::shared_plugin_db(
        &env.plugin_dbs,
        &env.data_dir,
        &plugin.manifest().id,
        plugin.migrations(),
        &env.changes,
    )
}

fn parse_state(value: &str) -> JobState {
    match value {
        "running" => JobState::Running,
        "paused" => JobState::Paused,
        "failed" => JobState::Failed,
        "done" => JobState::Done,
        _ => JobState::Failed,
    }
}

/// Whether a plugin is installed and on.
pub fn flags_query(db: &Connection, plugin_id: &str) -> Result<PluginFlags, CoreError> {
    let row = db
        .query_row(
            "SELECT is_installed, is_enabled FROM plugin WHERE id = ?1",
            params![plugin_id],
            |row| Ok((row.get::<_, bool>(0)?, row.get::<_, bool>(1)?)),
        )
        .optional()?;
    let (installed, enabled) = row.unwrap_or((false, false));
    Ok(PluginFlags { installed, enabled })
}

#[cfg(test)]
mod gate_tests {
    use super::*;

    #[test]
    fn a_plugin_still_running_is_waited_for_then_reported() {
        let gate = Gate::new();
        gate.set_busy(Some("sample:copy".to_owned()));
        assert!(
            !gate.wait_idle("sample", Duration::from_millis(30)),
            "still running"
        );
        assert!(gate.wait_idle("other", Duration::from_millis(30)));
        gate.set_busy(None);
        assert!(gate.wait_idle("sample", Duration::from_millis(30)));
    }
}

#[cfg(test)]
mod enabled_check_tests {
    use super::EnabledCheck;

    // PERF-028: a pause check per message reads the plugin's flag once per
    // quarter second, not once per call, and a flag turned off is seen.
    #[test]
    fn the_flag_is_read_at_most_every_quarter_second() {
        let mut check = EnabledCheck::default();
        let mut reads = 0;
        for _ in 0..100_000 {
            assert!(check.check(|| {
                reads += 1;
                true
            }));
        }
        assert!(reads <= 2, "{reads} reads");
        std::thread::sleep(super::ENABLED_EVERY);
        assert!(!check.check(|| false), "the flag turned off");
    }
}

#[cfg(test)]
mod throttle_tests {
    use super::Throttle;

    // PERF-003: a report per message writes only the first, a new phase,
    // and the last, between the quarter-second marks.
    #[test]
    fn progress_is_written_at_most_every_quarter_second() {
        let throttle = Throttle::default();
        let written = (1..10_000u64)
            .filter(|n| throttle.due(*n, 10_000, "Scanning mail"))
            .count();
        assert!(written <= 3, "{written} writes");
        assert!(
            throttle.due(10_000, 10_000, "Scanning mail"),
            "the one that reaches the total"
        );
        assert!(
            !throttle.due(10_000, 10_000, "Scanning mail"),
            "the total again, at once"
        );
        assert!(throttle.due(1, 10, "Saving"), "a new phase");
    }

    // PERF-003: with no known total, or past it, only the time limit and a
    // new phase let a report through.
    #[test]
    fn an_unknown_or_passed_total_is_throttled_too() {
        let throttle = Throttle::default();
        let unknown = (1..=10_000u64)
            .filter(|n| throttle.due(*n, 0, "Reading the newer archive"))
            .count();
        assert!(unknown <= 3, "{unknown} writes with no total");
        let throttle = Throttle::default();
        let past = (1..=10_000u64)
            .filter(|n| throttle.due(*n, 100, "Scanning mail"))
            .count();
        assert!(past <= 4, "{past} writes past the total");
    }
}
