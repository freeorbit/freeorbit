//! Where the data folder is, and moving it (APP-18). `app.sqlite` moves with
//! the data, so a small file in the default folder names where it went.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::data_folder::backup::apply_pending_restore;
use crate::data_folder::copy::{
    copy_data, is_data_entry, remove_data, verify_copy, write_whole, LOCATION_FILE, MOVE_DONE_FILE,
    STAGING,
};
use crate::error::CoreError;
use crate::{storage, Core};

/// How long a move waits for a job to reach its next checkpoint.
const IDLE_WAIT: Duration = Duration::from_secs(30);

/// Where the data folder is, or the one that should be there and is not.
#[derive(Debug, PartialEq, Eq)]
pub enum Located {
    Ready(PathBuf),
    Missing(PathBuf),
}

/// Find the data folder from `default_dir` and finish a move or a restore
/// left for this launch. A folder that is gone stays gone: this does not
/// create an empty one, so an unplugged disk does not look like lost data.
pub fn locate(default_dir: &Path) -> Result<Located, CoreError> {
    let Some(dir) = named_folder(default_dir)? else {
        return ready(default_dir, default_dir);
    };
    if !storage::app_db_path(&dir).is_file() {
        return Ok(Located::Missing(dir));
    }
    ready(default_dir, &dir)
}

fn ready(default_dir: &Path, dir: &Path) -> Result<Located, CoreError> {
    finish_move(default_dir, dir)?;
    if dir.is_dir() {
        let staging = dir.join(STAGING);
        if staging.exists() {
            fs::remove_dir_all(staging)?;
        }
        apply_pending_restore(dir)?;
    }
    Ok(Located::Ready(dir.to_owned()))
}

fn named_folder(default_dir: &Path) -> Result<Option<PathBuf>, CoreError> {
    match fs::read_to_string(default_dir.join(LOCATION_FILE)) {
        Ok(text) => Ok(Some(PathBuf::from(text.trim_end_matches('\n')))),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

/// Point the app at a folder the user found again (APP-18). The next launch
/// reads it, so a folder with no data in it stays refused there.
pub fn use_folder(default_dir: &Path, folder: &Path) -> Result<(), CoreError> {
    if !storage::app_db_path(folder).is_file() {
        return Err(CoreError::Refused(
            "That folder has no Dealphabet data in it.".into(),
        ));
    }
    point_at(default_dir, folder)
}

fn point_at(default_dir: &Path, folder: &Path) -> Result<(), CoreError> {
    if folder == default_dir {
        let location = default_dir.join(LOCATION_FILE);
        if location.exists() {
            fs::remove_file(location)?;
        }
        return Ok(());
    }
    fs::create_dir_all(default_dir)?;
    write_whole(
        &default_dir.join(LOCATION_FILE),
        &folder.display().to_string(),
    )
}

/// Delete the folder a move left behind, now the app has found the new one.
fn finish_move(default_dir: &Path, dir: &Path) -> Result<(), CoreError> {
    let marker = default_dir.join(MOVE_DONE_FILE);
    let Ok(old) = fs::read_to_string(&marker) else {
        return Ok(());
    };
    let old = PathBuf::from(old.trim_end_matches('\n'));
    if old != dir && old.exists() {
        remove_data(&old)?;
        // Empty once the data has gone, unless the user put something there.
        let _ = fs::remove_dir(&old);
    }
    fs::remove_file(marker)?;
    Ok(())
}

impl Core {
    /// Move the data to `target`: pause, copy, check, and point at the copy.
    /// The shell restarts the app next, and that launch deletes the old
    /// folder. If anything fails, the app stays on the folder it has.
    pub fn move_folder(&self, default_dir: &Path, target: &Path) -> Result<(), CoreError> {
        check_target(&self.data_dir, default_dir, target)?;
        self.pause_all_jobs()?;
        let result = copy_data(&self.data_dir, target)
            .and_then(|()| verify_copy(&self.data_dir, target))
            .and_then(|()| point_at(default_dir, target));
        if let Err(error) = result {
            let _ = remove_data(target);
            let _ = fs::remove_dir(target);
            return Err(error);
        }
        write_whole(
            &default_dir.join(MOVE_DONE_FILE),
            &self.data_dir.display().to_string(),
        )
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
}

/// The target must be a new or empty folder, apart from the current one.
fn check_target(current: &Path, default_dir: &Path, target: &Path) -> Result<(), CoreError> {
    if !target.is_absolute() {
        return Err(CoreError::Refused("Pick a full folder path.".into()));
    }
    if target == current {
        return Err(CoreError::Refused("Your data is already there.".into()));
    }
    if target.starts_with(current) || current.starts_with(target) {
        return Err(CoreError::Refused(
            "Pick a folder outside the current data folder.".into(),
        ));
    }
    if target.exists() {
        if !target.is_dir() {
            return Err(CoreError::Refused("That is a file, not a folder.".into()));
        }
        // The default folder always holds WebKit's files, and no data after a move.
        let is_default = target == default_dir;
        for entry in fs::read_dir(target)? {
            let name = entry?.file_name();
            if !is_default || is_data_entry(&name.to_string_lossy()) {
                return Err(CoreError::Refused("Pick an empty folder.".into()));
            }
        }
    }
    Ok(())
}
