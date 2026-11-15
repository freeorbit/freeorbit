//! App states built on Uplink's data: a backup to restore, a staged restore,
//! and an update offered. They hold the app's screens, so they keep the real
//! day (see `scenarios::today`).

use freeorbit_core::{Core, CoreError};

use crate::scenarios::Scenario;

/// The passphrase of the test backups. Test data only.
pub const BACKUP_PASSPHRASE: &str = "dlph-test-passphrase";
/// The test backup's name in the data folder, which a Reach picks through the file stub.
pub const BACKUP_FILE: &str = "test-backup.age";

/// The names of these states, which keep the real day.
pub const NAMES: &[&str] = &["backup-to-restore", "restored", "update-ready"];

/// Uplink's app scenarios, each a state its test-data spec names.
pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "backup-to-restore",
            about: "As gmail-updates-midway, with a backup of it saved as test-backup.age in the data folder, passphrase dlph-test-passphrase, for Restore in Settings.",
            states: &[],
            build: backup_to_restore,
        },
        Scenario {
            name: "restored",
            about: "A restore of a gmail-fresh backup is staged, so the next launch applies it and shows what came back over the catalog.",
            states: &[],
            build: restored,
        },
        Scenario {
            name: "update-ready",
            about: "As gmail-fresh, with the app pointed at the stand-in's update feed, which offers a newer version.",
            states: &[],
            build: |core| {
                super::scenarios::gmail_fresh(core)?;
                crate::stand_in::use_update_feed(core)
            },
        },
    ]
}

fn backup_to_restore(core: &Core) -> Result<(), CoreError> {
    super::updates::midway(core)?;
    let file = core.data_dir().join(BACKUP_FILE);
    core.back_up(BACKUP_PASSPHRASE, &file)
}

/// A restore staged as Restore leaves it, for the dialog after the restart (APP-21).
fn restored(core: &Core) -> Result<(), CoreError> {
    let file = tempfile::tempdir()?;
    let backup = file.path().join(BACKUP_FILE);
    super::scenarios::gmail_fresh(core)?;
    core.back_up(BACKUP_PASSPHRASE, &backup)?;
    core.stage_restore(&backup, BACKUP_PASSPHRASE)
}

#[cfg(test)]
mod tests {
    use crate::scenarios::build;

    #[test]
    fn a_staged_restore_is_applied_at_the_next_open() {
        let (dir, core) = build("restored");
        drop(core);
        freeorbit_core::data_folder::location::locate(dir.path()).unwrap();
        let core = crate::open(dir.path()).unwrap();
        assert!(core.take_restored_from().unwrap().is_some());
    }
}
