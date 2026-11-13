//! Seeded app states. The shell states that need no plugin live here. Each
//! plugin adds its own in `src/<plugin>/scenarios.rs`, and this list includes
//! them, with any app state built on that plugin's data.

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

/// The app on its own, with no plugin installed.
fn shell() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "first-run",
            about: "A new data folder: nothing accepted or installed. Opens on the privacy promise.",
            states: &[],
            build: |_| Ok(()),
        },
        Scenario {
            name: "folder-missing",
            about: "The app was pointed at a moved data folder that is no longer there, so it opens on the missing-folder screen.",
            states: &[],
            build: folder_missing,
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
