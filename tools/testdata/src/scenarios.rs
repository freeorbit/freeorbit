//! Seeded app states. The shell states live here. Each plugin adds its own
//! in `src/<plugin>/scenarios.rs`, and this list includes them.

use freeorbit_core::{Core, CoreError};

use crate::test_data_plugins;

pub struct Scenario {
    pub name: &'static str,
    pub about: &'static str,
    /// The journey states from the plugin's test-data spec that this
    /// scenario holds, so `journeys` can say which journey starts here.
    pub states: &'static [&'static str],
    pub build: fn(&Core) -> Result<(), CoreError>,
}

/// The app on its own, with no plugin.
fn shell() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "first-run",
            about: "A new data folder: nothing accepted or installed. Opens on the privacy promise.",
            states: &[],
            build: |_| Ok(()),
        },
        Scenario {
            name: "backup-to-restore",
            about: "As gmail-checklist-mixed, with a backup of it saved as test-backup.age in the data folder, passphrase dlph-test-passphrase, for Restore in Settings.",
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
            name: "folder-missing",
            about: "The app was pointed at a moved data folder that is no longer there, so it opens on the missing-folder screen.",
            states: &[],
            build: folder_missing,
        },
        Scenario {
            name: "update-ready",
            about: "As gmail-fresh, with the app pointed at the stand-in's update feed, which offers a newer version.",
            states: &[],
            build: |core| {
                crate::uplink::scenarios::gmail_fresh(core)?;
                crate::stand_in::use_update_feed(core)
            },
        },
        Scenario {
            name: "fresh",
            about:
                "First run finished, privacy promise accepted, nothing installed. Opens on the catalog.",
            states: &[],
            build: fresh,
        },
    ]
}

pub fn all() -> Vec<Scenario> {
    let mut list = shell();
    for plugin in test_data_plugins() {
        list.extend((plugin.scenarios)());
    }
    list
}

/// One scenario as `list --tsv` prints it for `pnpm try`.
pub struct Listed {
    /// The plugin it belongs to, or `app` for the app on its own.
    pub plugin: &'static str,
    pub plugin_name: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    /// What to type where, when the scenario needs the GreenMail mail
    /// server. `{port}` is GreenMail's IMAP port.
    pub mail_server: Option<&'static str>,
}

/// Every scenario with its plugin, app ones first.
pub fn listed() -> Vec<Listed> {
    let mut list: Vec<Listed> = shell()
        .into_iter()
        .map(|s| Listed {
            plugin: "app",
            plugin_name: "The app, no plugin",
            name: s.name,
            about: s.about,
            mail_server: None,
        })
        .collect();
    for plugin in test_data_plugins() {
        list.extend((plugin.scenarios)().into_iter().map(|s| Listed {
            plugin: plugin.id,
            plugin_name: plugin.name,
            name: s.name,
            about: s.about,
            mail_server: (plugin.scenario_hint)(s.name),
        }));
    }
    list
}

/// The day a scenario is built around, when its plugin names one.
pub fn today_for(name: &str) -> Option<&'static str> {
    test_data_plugins()
        .into_iter()
        .find(|plugin| (plugin.scenarios)().iter().any(|s| s.name == name))
        .and_then(|plugin| (plugin.scenario_today)(name))
}

pub fn find(name: &str) -> Option<Scenario> {
    all().into_iter().find(|s| s.name == name)
}

pub fn fresh(core: &Core) -> Result<(), CoreError> {
    core.accept_privacy()
}

/// The passphrase of the test backups. Test data only.
pub const BACKUP_PASSPHRASE: &str = "dlph-test-passphrase";
/// The test backup's name in the data folder, which a Reach picks through the file stub.
pub const BACKUP_FILE: &str = "test-backup.age";

fn backup_to_restore(core: &Core) -> Result<(), CoreError> {
    crate::uplink::scenarios::gmail_checklist_mixed(core)?;
    let file = core.data_dir().join(BACKUP_FILE);
    core.back_up(BACKUP_PASSPHRASE, &file)
}

/// A restore staged as Restore leaves it, for the dialog after the restart (APP-21).
fn restored(core: &Core) -> Result<(), CoreError> {
    let file = tempfile::tempdir()?;
    let backup = file.path().join(BACKUP_FILE);
    crate::uplink::scenarios::gmail_fresh(core)?;
    core.back_up(BACKUP_PASSPHRASE, &backup)?;
    core.stage_restore(&backup, BACKUP_PASSPHRASE)
}

/// Point the app at a data folder beside this one, then take that folder away (APP-18).
fn folder_missing(core: &Core) -> Result<(), CoreError> {
    fresh(core)?;
    let gone = core.data_dir().with_file_name("freeorbit-moved-away");
    std::fs::create_dir_all(&gone)?;
    drop(freeorbit_core::storage::open_app_db(&gone)?);
    freeorbit_core::data_folder::location::use_folder(core.data_dir(), &gone)?;
    std::fs::remove_dir_all(&gone)?;
    Ok(())
}

/// Build one scenario in a new folder, for a test, naming it if it fails.
#[cfg(test)]
pub(crate) fn build(name: &str) -> (tempfile::TempDir, Core) {
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    let scenario = find(name).unwrap_or_else(|| panic!("no scenario {name}"));
    (scenario.build)(&core).unwrap_or_else(|err| panic!("{name}: {err}"));
    (dir, core)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_missing_folder_is_named_and_gone() {
        let (dir, _core) = build("folder-missing");
        match freeorbit_core::data_folder::location::locate(dir.path()).unwrap() {
            freeorbit_core::data_folder::location::Located::Missing(path) => {
                assert!(!path.exists())
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_staged_restore_is_applied_at_the_next_open() {
        let (dir, core) = build("restored");
        drop(core);
        freeorbit_core::data_folder::location::locate(dir.path()).unwrap();
        let core = crate::open(dir.path()).unwrap();
        assert!(core.take_restored_from().unwrap().is_some());
    }

    #[test]
    fn names_are_unique_and_kebab_case() {
        let mut seen = std::collections::HashSet::new();
        for s in all() {
            assert!(seen.insert(s.name), "duplicate scenario {}", s.name);
            assert!(s
                .name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'));
        }
    }

    #[test]
    fn fresh_opens_on_the_catalog() {
        let (_dir, core) = build("fresh");
        assert!(core.app_state().unwrap().privacy_accepted);
        assert!(core.plugins().unwrap().iter().all(|p| !p.installed));
        assert_eq!(core.journey_place().unwrap(), None);
    }
}
