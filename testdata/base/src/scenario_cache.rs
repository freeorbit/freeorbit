//! Each scenario built once a test run, and copied for every test that starts
//! from it (37i, D-APP-074). A copy is the app opened again on the built
//! folder, moved to a folder of its own: its sign-ins are in the folder's
//! `test-secrets.json`, a path into the built folder is rewritten to the
//! copy's, and its day is set on the copy's Core as the build left it. The
//! cache lives in memory for one run only, so nothing stale is ever read.
//!
//! Every scenario is checked once a run before it is copied. A probe copy
//! must name the built folder nowhere, and show what the building Core
//! showed, from its settings, plugins, jobs, and day to the rows in each
//! database. One that does not, such as a state with a job still running in
//! memory, is built fresh for each test instead, and says why on stderr.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use freeorbit_core::{Core, CoreError};
use freeorbit_plugin_api::rusqlite::{self, Connection, OpenFlags};
use tempfile::TempDir;

use crate::Scenario;

/// One scenario as built: its folder, with the Core closed, and its day.
struct Built {
    dir: TempDir,
    today: Option<String>,
}

/// What the first build of a name left: a folder to copy, or none when a
/// copy would not be the same.
enum Entry {
    Copyable(Built),
    Fresh,
}

type Slot = Arc<OnceLock<Entry>>;

fn slots() -> &'static Mutex<HashMap<String, Slot>> {
    static SLOTS: OnceLock<Mutex<HashMap<String, Slot>>> = OnceLock::new();
    SLOTS.get_or_init(Default::default)
}

/// A scenario in a new folder for one test, built once a run and copied.
/// `find` gives the scenario by name, from the caller's list.
pub fn build(name: &str, find: fn(&str) -> Option<Scenario>) -> (TempDir, Core) {
    let slot = slots()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .entry(name.to_owned())
        .or_default()
        .clone();
    // Two tests asking for the same scenario at once: one builds, the other
    // waits for it. Different scenarios build side by side.
    match slot.get_or_init(|| first_build(name, find)) {
        Entry::Copyable(built) => copy(name, built),
        Entry::Fresh => fresh(name, find),
    }
}

/// A scenario built in a new folder, with no cache.
fn fresh(name: &str, find: fn(&str) -> Option<Scenario>) -> (TempDir, Core) {
    fresh_in(name, find, tempfile::tempdir().unwrap())
}

fn fresh_in(name: &str, find: fn(&str) -> Option<Scenario>, dir: TempDir) -> (TempDir, Core) {
    let core = crate::open_for_app(dir.path()).unwrap();
    let scenario = find(name).unwrap_or_else(|| panic!("no scenario {name}"));
    (scenario.build)(&core).unwrap_or_else(|err| panic!("{name}: {err}"));
    (dir, core)
}

/// Where this run keeps its built folders. A static is never dropped, so
/// the folders stay until a later run removes them: each run removes the
/// run folders left more than an hour ago (MOD-211).
fn run_folder() -> &'static Path {
    static RUN: OnceLock<PathBuf> = OnceLock::new();
    RUN.get_or_init(|| {
        let root = std::env::temp_dir().join("freeorbit-scenario-cache");
        let hour_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
        for entry in std::fs::read_dir(&root).into_iter().flatten().flatten() {
            let old = entry
                .metadata()
                .and_then(|meta| meta.modified())
                .is_ok_and(|modified| modified < hour_ago);
            if old {
                // Another run's leftovers; one still in use is never an hour old.
                let _ = std::fs::remove_dir_all(entry.path());
            }
        }
        let run = root.join(format!("run-{}", std::process::id()));
        std::fs::create_dir_all(&run).unwrap();
        run
    })
}

fn first_build(name: &str, find: fn(&str) -> Option<Scenario>) -> Entry {
    let dir = tempfile::Builder::new().tempdir_in(run_folder()).unwrap();
    let (dir, core) = fresh_in(name, find, dir);
    let today = core.today();
    let before = fingerprint(&core, dir.path());
    // Closed, so its databases are whole on disk before any copy.
    drop(core);
    let built = Built { dir, today };
    let (probe_dir, probe) = copy(name, &built);
    let after = fingerprint(&probe, probe_dir.path());
    drop(probe);
    let why = match (before, after, naming(probe_dir.path(), built.dir.path())) {
        (Err(err), _, _) | (_, Err(err), _) | (_, _, Err(err)) => {
            format!("a read failed: {err}")
        }
        (_, _, Ok(Some(file))) => format!("{file} still names the built folder"),
        (Ok(before), Ok(after), Ok(None)) if after != before => {
            format!("a copy differs from the build:\n  built:  {before}\n  copied: {after}")
        }
        _ => return Entry::Copyable(built),
    };
    eprintln!("scenario cache: {name} is built fresh for each test, as {why}");
    Entry::Fresh
}

fn copy(name: &str, built: &Built) -> (TempDir, Core) {
    let dir = tempfile::tempdir().unwrap();
    copy_tree(built.dir.path(), dir.path()).unwrap_or_else(|err| panic!("{name}: {err}"));
    relocate(dir.path(), built.dir.path()).unwrap_or_else(|err| panic!("{name}: {err}"));
    let core = crate::open_for_app(dir.path()).unwrap();
    core.set_today(built.today.as_deref()).unwrap();
    (dir, core)
}

fn copy_tree(from: &Path, to: &Path) -> Result<(), CoreError> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let dest = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &dest)?;
        } else {
            std::fs::copy(entry.path(), dest)?;
        }
    }
    Ok(())
}

/// Rewrite each path into `from` to the same path in `dir`: in every text
/// value of each database, and in every other file that is UTF-8 text.
fn relocate(dir: &Path, from: &Path) -> Result<(), String> {
    let (old, new) = (from.to_string_lossy(), dir.to_string_lossy());
    for path in files(dir)? {
        if is_database(&path) {
            relocate_database(&path, &old, &new).map_err(|err| err.to_string())?;
        } else if let Ok(text) = std::fs::read_to_string(&path) {
            if text.contains(old.as_ref()) {
                std::fs::write(&path, text.replace(old.as_ref(), &new))
                    .map_err(|err| err.to_string())?;
            }
        }
    }
    Ok(())
}

fn relocate_database(path: &Path, old: &str, new: &str) -> rusqlite::Result<()> {
    let conn = Connection::open(path)?;
    for table in tables(&conn)? {
        let columns: Vec<String> = conn
            .prepare(&format!("SELECT name FROM pragma_table_info('{table}')"))?
            .query_map([], |row| row.get(0))?
            .collect::<Result<_, _>>()?;
        for column in columns {
            conn.execute(
                &format!(
                    "UPDATE \"{table}\" SET \"{column}\" = replace(\"{column}\", ?1, ?2)
                     WHERE typeof(\"{column}\") = 'text' AND instr(\"{column}\", ?1) > 0"
                ),
                [old, new],
            )?;
        }
    }
    Ok(())
}

/// The first file under `dir` that holds `other`'s path, if any.
fn naming(dir: &Path, other: &Path) -> Result<Option<String>, String> {
    let needle = other.to_string_lossy().into_owned().into_bytes();
    for path in files(dir)? {
        let bytes = std::fs::read(&path).map_err(|err| format!("{}: {err}", path.display()))?;
        if bytes.windows(needle.len()).any(|w| w == needle) {
            return Ok(Some(relative(dir, &path)));
        }
    }
    Ok(None)
}

/// What a test can see of a Core: its settings, plugins, jobs, and day, and
/// the row count of every table in each database under its folder, with
/// its own folder's path written as `<dir>`. Any read that fails is an
/// error, so a check never passes on what it could not read (ERR-073).
fn fingerprint(core: &Core, dir: &Path) -> Result<String, String> {
    let text = |err: CoreError| err.to_string();
    // A plugin's stored size drops once the closed Core folds its write-ahead
    // log in, so it is left out.
    let plugins: Vec<_> = core
        .plugins()
        .map_err(text)?
        .into_iter()
        .map(|mut plugin| {
            plugin.stored_label = String::new();
            plugin
        })
        .collect();
    let mut out = format!(
        "{:?} {plugins:?} {:?} {:?}",
        core.app_state().map_err(text)?,
        core.jobs().map_err(text)?,
        core.today()
    );
    for (path, counts) in row_counts(dir)? {
        out.push_str(&format!(" {path}={counts:?}"));
    }
    Ok(out.replace(dir.to_string_lossy().as_ref(), "<dir>"))
}

fn row_counts(dir: &Path) -> Result<BTreeMap<String, Vec<(String, i64)>>, String> {
    let mut out = BTreeMap::new();
    for path in files(dir)?.into_iter().filter(|path| is_database(path)) {
        let at = |err: rusqlite::Error| format!("{}: {err}", path.display());
        let conn =
            Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(at)?;
        let mut counts = Vec::new();
        for table in tables(&conn).map_err(at)? {
            let n = conn
                .query_row(&format!("SELECT count(*) FROM \"{table}\""), [], |row| {
                    row.get(0)
                })
                .map_err(at)?;
            counts.push((table, n));
        }
        out.insert(relative(dir, &path), counts);
    }
    Ok(out)
}

fn tables(conn: &Connection) -> rusqlite::Result<Vec<String>> {
    conn.prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")?
        .query_map([], |row| row.get(0))?
        .collect()
}

fn is_database(path: &Path) -> bool {
    use std::io::Read;
    let mut head = [0u8; 16];
    std::fs::File::open(path)
        .and_then(|mut file| file.read_exact(&mut head))
        .is_ok_and(|()| &head == b"SQLite format 3\0")
}

fn relative(dir: &Path, path: &Path) -> String {
    path.strip_prefix(dir).unwrap_or(path).display().to_string()
}

/// Every file under `dir`.
fn files(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let at = |folder: &Path, err: std::io::Error| format!("{}: {err}", folder.display());
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(folder) = stack.pop() {
        for entry in std::fs::read_dir(&folder).map_err(|err| at(&folder, err))? {
            let path = entry.map_err(|err| at(&folder, err))?.path();
            if path.is_dir() {
                stack.push(path);
            } else {
                out.push(path);
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A state that keeps its own folder's path in a file, as Uplink keeps
    /// its archive's path.
    fn names_its_folder(core: &Core) -> Result<(), CoreError> {
        crate::fresh(core)?;
        let dir = core.data_dir();
        std::fs::write(
            dir.join("where.txt"),
            dir.join("archive.zip").to_string_lossy().as_bytes(),
        )?;
        Ok(())
    }

    fn find(name: &str) -> Option<Scenario> {
        (name == "names-its-folder").then_some(Scenario {
            name: "names-its-folder",
            about: "Keeps its folder's path in a file.",
            states: &[],
            build: names_its_folder,
        })
    }

    // 37i: two tests from one state get folders of their own; neither names
    // the other's, each names its own, and a change in one is not in the other.
    #[test]
    fn each_copy_is_its_own() {
        let name = "names-its-folder";
        let (a, core_a) = build(name, find);
        let (b, core_b) = build(name, find);
        assert_ne!(a.path(), b.path());
        assert_eq!(naming(a.path(), b.path()), Ok(None));
        assert_eq!(naming(b.path(), a.path()), Ok(None));
        assert_eq!(
            std::fs::read_to_string(b.path().join("where.txt")).unwrap(),
            b.path().join("archive.zip").to_string_lossy()
        );
        assert_eq!(core_a.today(), core_b.today());
        let before = core_b.app_state().unwrap();
        core_a.reset_appearance().unwrap();
        std::fs::write(a.path().join("where.txt"), "changed in a").unwrap();
        assert_eq!(core_b.app_state().unwrap(), before);
        assert_ne!(
            std::fs::read_to_string(b.path().join("where.txt")).unwrap(),
            "changed in a"
        );
    }
}
