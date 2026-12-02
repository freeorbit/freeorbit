//! The App's folder and backup states, DS-APP-9 and DS-APP-10 in
//! docs/app/test-data/backup.md and settings.md. The second disk is a folder:
//! unplugged by renaming it away, filled by a debug-only free-space file at its
//! top (D-APP-068). It and the backup sit inside the data folder, which is all a
//! screen run copies, as `folder-missing` does; a move there is set up by hand,
//! since the app refuses to move into its own folder.

use std::fs;
use std::path::{Path, PathBuf};

use freeorbit_core::data_folder::location::{MOVING_FILE, TEST_FREE_SPACE_FILE};
use freeorbit_core::{Core, CoreError};

use crate::scenarios::Scenario;

use super::models::medium;
use super::states::small;

const UPLINK: &str = freeorbit_uplink::ID;

/// `app-large`'s size: services and companies beyond `app-medium`'s.
pub const LARGE_SERVICES: u32 = 2700;
pub const LARGE_COMPANIES: u32 = 540;
/// DS-APP-9's passphrase and the two keys a backup leaves out.
pub const PASSPHRASE: &str = "APPCANARY-pass-0201";
pub const KEYS: [&str; 2] = ["APPCANARY-key-0001", "APPCANARY-key-0002"];

/// The App spec's folder and backup states.
pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "app-sign-ins",
            about: "app-small with Uplink's Gmail app password, its new mailbox's password, and the Claude key saved in the keychain, for Remove all (APP-49).",
            states: &["app-sign-ins"],
            build: sign_ins,
        },
        Scenario {
            name: "app-large",
            about: "app-medium with 2,700 more services and 540 more companies, for the move's copy.",
            states: &["app-large"],
            build: large,
        },
        Scenario {
            name: "app-moving",
            about: "app-large cut off mid-move to the second disk: a partial copy there and the move's marker. The next launch opens the old folder and removes the copy (st-01).",
            states: &["app-moving"],
            build: moving,
        },
        Scenario {
            name: "app-folder-missing",
            about: "app-small moved to the second disk, then the disk unplugged. Launch says the folder is missing; plugging it back in is renaming it back (st-02).",
            states: &["app-folder-missing"],
            build: folder_missing,
        },
        Scenario {
            name: "app-other-folder",
            about: "app-small in current/, with Freeorbit data from another time in other/Freeorbit, so a move there is offered to use it instead (APP-18.7).",
            states: &[],
            build: other_folder,
        },
        Scenario {
            name: "app-backup-made",
            about: "app-medium with Uplink's two keys, backed up with APPCANARY-pass-0201 to app-backup-made.age in the data folder.",
            states: &["app-backup-made"],
            build: backup_made,
        },
    ]
}

/// The states built on `app-medium`, which has the assistant on (ARCH-011).
pub fn ai_on(name: &str) -> bool {
    matches!(name, "app-large" | "app-moving" | "app-backup-made")
}

/// The second disk, in the data folder so a screen run's copy keeps it.
pub fn second_disk(data_dir: &Path) -> PathBuf {
    data_dir.join("second-disk")
}

/// Where the second disk goes when it is unplugged.
pub fn unplugged_disk(data_dir: &Path) -> PathBuf {
    data_dir.join("second-disk-unplugged")
}

/// The backup `app-backup-made` writes, in the data folder for the same reason.
pub fn backup_file(data_dir: &Path) -> PathBuf {
    data_dir.join("app-backup-made.age")
}

/// Where `app-other-folder` keeps the data in use, inside the scenario's
/// folder, so the other Freeorbit folder can sit beside it and both are copied.
pub fn current_folder(data_dir: &Path) -> PathBuf {
    data_dir.join("current")
}

/// The other folder holding Freeorbit data, outside the one in use.
pub fn other_folder_path(data_dir: &Path) -> PathBuf {
    data_dir.join("other").join("Freeorbit")
}

/// A second disk with `free` bytes of room, as a debug build reads it.
pub fn fill_disk(disk: &Path, free: u64) -> Result<(), CoreError> {
    fs::create_dir_all(disk)?;
    fs::write(disk.join(TEST_FREE_SPACE_FILE), free.to_string())?;
    Ok(())
}

fn large(core: &Core) -> Result<(), CoreError> {
    medium(core)?;
    let uplink = core.context(UPLINK)?;
    for n in 1..=LARGE_SERVICES {
        freeorbit_uplink::add_service(&uplink, &format!("APPMARK-uplink-l{n:04}"))?;
    }
    for n in 1..=LARGE_COMPANIES {
        let name = format!("APPMARK-downlink-l{n:04}");
        let email = format!("privacy@appmark-downlink-l{n:04}.test");
        crate::downlink::shared::add_own(core, &name, &email, "", "")?;
    }
    Ok(())
}

/// The app quit halfway through copying to the second disk.
fn moving(core: &Core) -> Result<(), CoreError> {
    large(core)?;
    let target = second_disk(core.data_dir()).join("Freeorbit");
    fs::create_dir_all(target.join("plugins"))?;
    fs::copy(
        freeorbit_core::storage::paths::app_db_path(core.data_dir()),
        target.join("app.sqlite"),
    )?;
    fs::write(
        core.data_dir().join(MOVING_FILE),
        target.display().to_string(),
    )?;
    Ok(())
}

/// `app-small` on the second disk, then the disk unplugged. The data is
/// copied there by hand, as a finished move leaves it.
fn folder_missing(core: &Core) -> Result<(), CoreError> {
    small(core)?;
    let target = second_disk(core.data_dir()).join("Freeorbit");
    copy_data_to(core, &target)?;
    freeorbit_core::data_folder::location::use_folder(core.data_dir(), &target)?;
    fs::rename(
        second_disk(core.data_dir()),
        unplugged_disk(core.data_dir()),
    )?;
    Ok(())
}

fn copy_tree(from: &Path, to: &Path) -> Result<(), CoreError> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let dest = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &dest)?;
        } else {
            fs::copy(entry.path(), dest)?;
        }
    }
    Ok(())
}

/// `app-small` in `current`, and Freeorbit data from another time in
/// `other/Freeorbit`. A move to the other folder offers to use it.
fn other_folder(core: &Core) -> Result<(), CoreError> {
    small(core)?;
    let current = current_folder(core.data_dir());
    copy_data_to(core, &current)?;
    freeorbit_core::data_folder::location::use_folder(core.data_dir(), &current)?;
    let other = other_folder_path(core.data_dir());
    fs::create_dir_all(&other)?;
    drop(freeorbit_core::storage::open_app_db(&other)?);
    Ok(())
}

/// The data as a finished move leaves it in `target`.
fn copy_data_to(core: &Core, target: &Path) -> Result<(), CoreError> {
    copy_tree(&core.data_dir().join("plugins"), &target.join("plugins"))?;
    // The database and its write-ahead log, which holds what is not yet merged.
    for name in ["app.sqlite", "app.sqlite-wal", "app.sqlite-shm"] {
        let from = core.data_dir().join(name);
        if from.exists() {
            fs::copy(from, target.join(name))?;
        }
    }
    Ok(())
}

/// `app-sign-ins`: Uplink's two passwords and the Claude key saved, for
/// Remove all (APP-49). Test keys only.
fn sign_ins(core: &Core) -> Result<(), CoreError> {
    small(core)?;
    let uplink = core.context(UPLINK)?;
    uplink.set_secret("gmail-imap-password", KEYS[0])?;
    uplink.set_secret("new-mailbox-password", KEYS[1])?;
    crate::stand_in::use_claude(core)?;
    core.connect_claude(super::models::CLAUDE_KEY)?;
    Ok(())
}

fn backup_made(core: &Core) -> Result<(), CoreError> {
    medium(core)?;
    let uplink = core.context(UPLINK)?;
    uplink.set_secret("app-password", KEYS[0])?;
    uplink.set_secret("imap-token", KEYS[1])?;
    core.back_up(PASSPHRASE, &backup_file(core.data_dir()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenarios::build;

    #[test]
    fn the_second_disk_is_beside_the_data_folder() {
        let dir = Path::new("/scratch/app");
        assert_eq!(second_disk(dir), Path::new("/scratch/app/second-disk"));
        assert_eq!(
            backup_file(dir),
            Path::new("/scratch/app/app-backup-made.age")
        );
        assert_eq!(
            other_folder_path(dir),
            Path::new("/scratch/app/other/Freeorbit")
        );
    }

    #[test]
    fn a_folder_moved_to_an_unplugged_disk_is_missing() {
        // APP-18.4: the app says so and does not start empty.
        use freeorbit_core::data_folder::location::{locate, Located};
        let (dir, core) = build("app-folder-missing");
        drop(core);
        let missing = match locate(dir.path()).unwrap() {
            Located::Missing(path) => path,
            other => panic!("{other:?}"),
        };
        assert_eq!(missing, second_disk(dir.path()).join("Freeorbit"));
        assert!(!missing.exists(), "not recreated");
        // st-02: plugged back in, it opens as usual.
        fs::rename(unplugged_disk(dir.path()), second_disk(dir.path())).unwrap();
        assert_eq!(locate(dir.path()).unwrap(), Located::Ready(missing));
    }
}
