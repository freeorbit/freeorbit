//! Each app runs on its own day (37g): two apps in one process never share
//! one, and a job's context carries its app's day as a call's does.

use std::path::Path;
use std::sync::{Arc, Mutex};

use freeorbit_core::{Core, MemorySecrets};
use freeorbit_plugin_api::{JobRun, JobState, Manifest, Plugin, PluginContext, PluginError};

/// A plugin whose job writes down the day its context holds.
struct Recorder {
    manifest: Manifest,
    seen: Arc<Mutex<Vec<Option<String>>>>,
}

impl Plugin for Recorder {
    fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    fn run_job(
        &self,
        ctx: &PluginContext,
        _kind: &str,
        _pause: &mut dyn FnMut() -> bool,
    ) -> Result<JobRun, PluginError> {
        self.seen.lock().unwrap().push(ctx.today());
        Ok(JobRun::Finished)
    }
}

fn open(dir: &Path) -> (Core, Arc<Mutex<Vec<Option<String>>>>) {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let manifest = Manifest::from_toml(
        r#"
        id = "sample"
        name = "sample"
        version = "0.1.0"
        story_prefix = "AD"
        summary = "A plugin that reads its day."
        "#,
    )
    .unwrap();
    let plugin = Arc::new(Recorder {
        manifest,
        seen: seen.clone(),
    });
    let core = Core::open(dir, vec![plugin], Arc::new(MemorySecrets::default())).unwrap();
    core.install("sample", &[]).unwrap();
    (core, seen)
}

fn settled(core: &Core) -> JobState {
    for _ in 0..250 {
        let state = core.jobs().unwrap()[0].state;
        if state != JobState::Running {
            return state;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    JobState::Running
}

// 37g, TEST-041: two apps keep their own days; a call's context and a job's
// context both read their app's day; a day not in YYYY-MM-DD form is refused
// (ERR-072).
#[test]
fn each_app_keeps_its_own_day() {
    let (a_dir, b_dir) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let (a, seen) = open(a_dir.path());
    let (b, _) = open(b_dir.path());
    a.set_today(Some("2026-01-02")).unwrap();
    b.set_today(Some("2027-03-04")).unwrap();
    assert_eq!(
        a.context("sample").unwrap().today().as_deref(),
        Some("2026-01-02")
    );
    assert_eq!(
        b.context("sample").unwrap().today().as_deref(),
        Some("2027-03-04")
    );

    let ctx = a.context("sample").unwrap();
    a.set_today(Some("2026-05-06")).unwrap();
    assert_eq!(
        ctx.today().as_deref(),
        Some("2026-05-06"),
        "a context follows its app's day"
    );

    a.start_job("sample", "record", "Recording", "part")
        .unwrap();
    assert_eq!(settled(&a), JobState::Done);
    assert_eq!(
        seen.lock().unwrap().as_slice(),
        [Some("2026-05-06".to_owned())]
    );

    for bad in ["2026-1-13", "13-11-2026", "2026-13-01", "today"] {
        assert!(a.set_today(Some(bad)).is_err(), "{bad}");
    }
    assert_eq!(a.today().as_deref(), Some("2026-05-06"));
    a.set_today(None).unwrap();
    assert_eq!(a.context("sample").unwrap().today(), None);
}
