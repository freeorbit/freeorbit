//! Where the data folder is, and moving it (APP-18). `app.sqlite` moves with
//! the data, so a small file in the default folder names where it went.

use std::fs;
use std::path::{Path, PathBuf};

use crate::data_folder::backup::apply_pending_restore;
use crate::data_folder::copy::{
    copy_data, data_size, is_data_entry, remove_data, verify_copy, write_whole, LOCATION_FILE,
    MOVE_DONE_FILE, STAGING,
};
use crate::error::CoreError;
use crate::{storage, Core};

/// A folder the user picked to move the data to (APP-18.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum MoveTarget {
    /// Empty, or new, with room for the data: the move can go ahead.
    Ready,
    /// It already holds Freeorbit data, which is offered to use instead.
    /// Nothing is copied over it.
    Freeorbit,
}

/// The marker a move writes in the default folder while it copies.
pub use super::copy::MOVING_FILE;

/// A debug build reads a stand-in disk's free space from this file at its
/// top, so a test can fill a disk (D-APP-068). A release build never does.
pub const TEST_FREE_SPACE_FILE: &str = ".freeorbit-test-free-space";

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
    drop_cut_off_copy(default_dir)?;
    let Some(dir) = named_folder(default_dir)? else {
        return ready(default_dir, default_dir);
    };
    if !storage::paths::app_db_path(&dir).is_file() {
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

/// A move the app quit during leaves a partial copy and a marker naming it.
/// The app is still on the old folder, so the copy is removed (APP-18.6).
fn drop_cut_off_copy(default_dir: &Path) -> Result<(), CoreError> {
    let marker = default_dir.join(MOVING_FILE);
    let Ok(target) = fs::read_to_string(&marker) else {
        return Ok(());
    };
    let target = PathBuf::from(target.trim_end_matches('\n'));
    if named_folder(default_dir)?.as_deref() != Some(target.as_path()) && target.is_dir() {
        remove_data(&target)?;
        let _ = fs::remove_dir(&target);
    }
    fs::remove_file(marker)?;
    Ok(())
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
    if !storage::paths::app_db_path(folder).is_file() {
        return Err(CoreError::Refused(
            "That folder has no Freeorbit data in it.".into(),
        ));
    }
    carry_secret_list(default_dir, folder);
    point_at(default_dir, folder)
}

/// The sign-ins the folder in use saved stay in the keychain, so the chosen
/// folder notes them too, and Remove all still finds them (SEC-126). A folder
/// that is gone has nothing to carry. A failure here does not stop the
/// switch: the notes only help an uninstall.
fn carry_secret_list(default_dir: &Path, folder: &Path) {
    let current = match named_folder(default_dir) {
        Ok(named) => named.unwrap_or_else(|| default_dir.to_owned()),
        Err(_) => return,
    };
    if current == folder || !storage::paths::app_db_path(&current).is_file() {
        return;
    }
    let carried = rusqlite::Connection::open(storage::paths::app_db_path(folder))
        .map_err(CoreError::from)
        .and_then(|conn| crate::data_folder::backup::keep_secret_list(&conn, &current));
    if let Err(err) = carried {
        eprintln!("Could not carry the keychain list to the chosen folder: {err}");
    }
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
        if self.move_target(default_dir, target)? == MoveTarget::Freeorbit {
            return Err(CoreError::Refused(
                "That folder already holds Freeorbit data. Use it instead, or pick an empty folder."
                    .into(),
            ));
        }
        self.pause_all_jobs()?;
        let moving = default_dir.join(MOVING_FILE);
        fs::create_dir_all(default_dir)?;
        write_whole(&moving, &target.display().to_string())?;
        let result = copy_data(&self.data_dir, target)
            .and_then(|()| verify_copy(&self.data_dir, target))
            .and_then(|()| point_at(default_dir, target));
        if let Err(error) = result {
            let _ = remove_data(target);
            let _ = fs::remove_dir(target);
            let _ = fs::remove_file(&moving);
            return Err(error);
        }
        write_whole(
            &default_dir.join(MOVE_DONE_FILE),
            &self.data_dir.display().to_string(),
        )?;
        Ok(fs::remove_file(moving)?)
    }

    /// Whether the data can move to `target`, checked before anything is
    /// copied: a folder that is not empty is refused, unless it holds
    /// Freeorbit data, and so is a disk without room (APP-18.7).
    pub fn move_target(&self, default_dir: &Path, target: &Path) -> Result<MoveTarget, CoreError> {
        if check_target(&self.data_dir, default_dir, target)? == MoveTarget::Freeorbit {
            return Ok(MoveTarget::Freeorbit);
        }
        let need = data_size(&self.data_dir)?;
        if room_for(target).is_some_and(|free| free < need) {
            return Err(CoreError::Refused(format!(
                "That disk has less free space than your data, {}. Free some space, or pick another disk.",
                crate::storage::sizes::format_bytes(need)
            )));
        }
        Ok(MoveTarget::Ready)
    }
}

/// Free bytes on the disk that would hold `target`, which may not exist yet.
/// None when it cannot be read, which never refuses.
fn room_for(target: &Path) -> Option<u64> {
    let existing = target.ancestors().find(|path| path.is_dir())?;
    #[cfg(debug_assertions)]
    if let Some(free) = existing
        .ancestors()
        .find_map(|path| fs::read_to_string(path.join(TEST_FREE_SPACE_FILE)).ok())
    {
        return free.trim().parse().ok();
    }
    crate::ai::local::machine::free_space(existing)
}

/// Entries the system keeps at the top of a disk. A folder holding only these
/// counts as empty, and the move leaves them alone (D-APP-067).
fn kept_by_the_system(name: &str) -> bool {
    name == "lost+found" || name.starts_with(".Trash-") || name == TEST_FREE_SPACE_FILE
}

/// The target must be a new or empty folder, apart from the current one, or
/// hold Freeorbit data to be offered instead.
fn check_target(
    current: &Path,
    default_dir: &Path,
    target: &Path,
) -> Result<MoveTarget, CoreError> {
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
        if target != default_dir && storage::paths::app_db_path(target).is_file() {
            return Ok(MoveTarget::Freeorbit);
        }
        // The default folder always holds WebKit's files, and no data after a move.
        let is_default = target == default_dir;
        for entry in fs::read_dir(target)? {
            let name = entry?.file_name();
            let name = name.to_string_lossy();
            if kept_by_the_system(&name) {
                continue;
            }
            if !is_default || is_data_entry(&name) {
                return Err(CoreError::Refused("Pick an empty folder.".into()));
            }
        }
    }
    Ok(MoveTarget::Ready)
}
