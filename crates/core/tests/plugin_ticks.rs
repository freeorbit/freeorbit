//! A plugin's periodic turn, and carrying out the steps it returns.

use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use dealphabet_core::{Core, MemorySecrets};
use dealphabet_plugin_api::{
    CoreStep, JobRun, JobSnapshot, Manifest, Plugin, PluginContext, PluginError,
};

const EVERY: Duration = Duration::from_secs(60);

struct Ticker {
    manifest: Manifest,
    every: Option<Duration>,
    fails: bool,
    ticks: Arc<AtomicU32>,
}

impl Ticker {
    fn new(id: &str, every: Option<Duration>, fails: bool) -> (Arc<Self>, Arc<AtomicU32>) {
        let toml = format!(
            r#"
            id = "{id}"
            name = "{id}"
            version = "0.1.0"
            story_prefix = "TK"
            summary = "A plugin with a periodic turn."
            "#
        );
        let ticks = Arc::new(AtomicU32::default());
        let plugin = Self {
            manifest: Manifest::from_toml(&toml).unwrap(),
            every,
            fails,
            ticks: ticks.clone(),
        };
        (Arc::new(plugin), ticks)
    }
}

impl Plugin for Ticker {
    fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    fn run_job(
        &self,
        _ctx: &PluginContext,
        _kind: &str,
        _pause: &mut dyn FnMut() -> bool,
    ) -> Result<JobRun, PluginError> {
        Ok(JobRun::Finished)
    }

    fn tick_every(&self) -> Option<Duration> {
        self.every
    }

    fn tick(
        &self,
        _ctx: &PluginContext,
        _jobs: &[JobSnapshot],
    ) -> Result<Vec<CoreStep>, PluginError> {
        self.ticks.fetch_add(1, Ordering::SeqCst);
        if self.fails {
            return Err(PluginError::Other("no".into()));
        }
        Ok(vec![CoreStep::StartJob {
            kind: "check".into(),
            title: "Checking".into(),
            part: "finish".into(),
        }])
    }
}

fn open(dir: &Path, plugins: Vec<Arc<dyn Plugin>>) -> Core {
    Core::open(dir, plugins, Arc::new(MemorySecrets::default())).unwrap()
}

#[test]
fn a_plugin_ticks_at_once_and_then_when_due() {
    let dir = tempfile::tempdir().unwrap();
    let (plugin, ticks) = Ticker::new("sample", Some(EVERY), false);
    let core = open(dir.path(), vec![plugin]);
    core.install("sample", &[]).unwrap();

    let start = Instant::now();
    core.tick(start);
    assert_eq!(ticks.load(Ordering::SeqCst), 1);
    assert_eq!(core.jobs().unwrap()[0].kind, "check");

    core.tick(start + EVERY - Duration::from_secs(1));
    assert_eq!(ticks.load(Ordering::SeqCst), 1);

    core.tick(start + EVERY);
    assert_eq!(ticks.load(Ordering::SeqCst), 2);
}

#[test]
fn only_a_plugin_that_is_on_and_has_an_interval_ticks() {
    let dir = tempfile::tempdir().unwrap();
    let (later, later_ticks) = Ticker::new("later", Some(EVERY), false);
    let (never, never_ticks) = Ticker::new("never", None, false);
    let core = open(dir.path(), vec![later, never]);
    core.install("never", &[]).unwrap();

    let start = Instant::now();
    core.tick(start);
    assert_eq!(later_ticks.load(Ordering::SeqCst), 0);
    assert_eq!(never_ticks.load(Ordering::SeqCst), 0);

    core.install("later", &[]).unwrap();
    core.tick(start + Duration::from_secs(1));
    assert_eq!(later_ticks.load(Ordering::SeqCst), 1);
}

#[test]
fn one_plugins_error_does_not_stop_the_next() {
    let dir = tempfile::tempdir().unwrap();
    let (bad, bad_ticks) = Ticker::new("bad", Some(EVERY), true);
    let (good, good_ticks) = Ticker::new("good", Some(EVERY), false);
    let core = open(dir.path(), vec![bad, good]);
    core.install("bad", &[]).unwrap();
    core.install("good", &[]).unwrap();

    core.tick(Instant::now());
    assert_eq!(bad_ticks.load(Ordering::SeqCst), 1);
    assert_eq!(good_ticks.load(Ordering::SeqCst), 1);
}

#[test]
fn steps_run_in_order() {
    let dir = tempfile::tempdir().unwrap();
    let (plugin, _) = Ticker::new("sample", None, false);
    let core = open(dir.path(), vec![plugin]);
    core.install("sample", &[]).unwrap();
    let file = dir.path().join("picked.txt");
    std::fs::write(&file, "x").unwrap();
    core.note_file("sample", "picked", &file).unwrap();

    let start = |kind: &str, title: &str| CoreStep::StartJob {
        kind: kind.into(),
        title: title.into(),
        part: "finish".into(),
    };
    core.apply("sample", &[start("old", "Old")]).unwrap();
    core.apply(
        "sample",
        &[
            CoreStep::DeleteJob { kind: "old".into() },
            CoreStep::ForgetFile {
                key: "picked".into(),
            },
            start("new", "New"),
        ],
    )
    .unwrap();

    let jobs = core.jobs().unwrap();
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].kind, "new");
    assert!(core
        .context("sample")
        .unwrap()
        .file("picked")
        .unwrap()
        .is_none());
}
