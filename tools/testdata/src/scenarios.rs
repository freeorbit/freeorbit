//! Seeded app states. The shell states that need no plugin live here. Each
//! plugin adds its own in `src/<plugin>/scenarios.rs`, and this list includes
//! them, with any app state built on that plugin's data.

use freeorbit_core::{Core, CoreError, SetupStep};

pub use freeorbit_testdata_base::{fresh, Scenario};

use crate::test_data_plugins;

/// The app on its own, with no plugin installed.
fn shell() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "first-run",
            about: "A new data folder: nothing accepted or installed. Opens on the privacy promise.",
            states: &["app-empty"],
            build: |_| Ok(()),
        },
        Scenario {
            name: "folder-missing",
            about: "The app was pointed at a moved data folder that is no longer there, so it opens on the missing-folder screen.",
            states: &[],
            build: folder_missing,
        },
        Scenario {
            name: "app-setup-look",
            about: "The privacy promise passed on a new install. Opens on the setup's first step, Look (APP-46).",
            states: &["app-setup-look"],
            build: |core| core.accept_privacy(),
        },
        Scenario {
            name: "app-setup-comfort",
            about: "The setup left at its second step, Comfort, then quit. Opens there (APP-46).",
            states: &["app-setup-comfort"],
            build: |core| setup_at(core, SetupStep::Comfort),
        },
        Scenario {
            name: "app-setup-updates",
            about: "The setup left at its third step, Updates. Opens there with the update check off (APP-46).",
            states: &["app-setup-updates"],
            build: |core| setup_at(core, SetupStep::Updates),
        },
        Scenario {
            name: "app-setup-assistant",
            about: "The setup left at its last step, the assistant note (APP-46).",
            states: &["app-setup-assistant"],
            build: |core| setup_at(core, SetupStep::Assistant),
        },
        Scenario {
            name: "app-support-due",
            about: "Uplink installed, first run 40 days ago and a job finished since, so the yearly support card shows above Settings (APP-47).",
            states: &["app-support-due"],
            build: support_due,
        },
        Scenario {
            name: "app-support-given",
            about: "The user said they already gave, so About thanks them and the card never shows (APP-47).",
            states: &["app-support-given"],
            build: |core| {
                fresh(core)?;
                core.set_support_given(true)?;
                Ok(())
            },
        },
        Scenario {
            name: "fresh",
            about:
                "First run finished, privacy promise accepted, nothing installed. Opens on the catalog.",
            states: &["app-catalog"],
            build: fresh,
        },
    ]
}

/// The privacy promise passed and the setup left at `step`, as after a quit (APP-46.12).
fn setup_at(core: &Core, step: SetupStep) -> Result<(), CoreError> {
    core.accept_privacy()?;
    core.set_setup_step(step)?;
    Ok(())
}

/// The support card due: the first run and a finished job moved back past the 30 days (APP-47.3).
fn support_due(core: &Core) -> Result<(), CoreError> {
    fresh(core)?;
    // Installed, as the app-support frames draw the catalog (Q-161).
    core.install(freeorbit_uplink::ID, &[])?;
    use freeorbit_core::storage::settings::{set_instant, FIRST_JOB_DONE, FIRST_RUN};
    let db = freeorbit_core::storage::open_app_db(core.data_dir())?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |time| time.as_secs());
    let day = 86_400;
    set_instant(&db, FIRST_RUN, now - 40 * day)?;
    set_instant(&db, FIRST_JOB_DONE, now - 39 * day)?;
    Ok(())
}

/// The app's own scenarios: the shell's, and the App spec's states.
pub fn app() -> Vec<Scenario> {
    let mut list = shell();
    list.extend(crate::app::states::all());
    list.extend(crate::app::models::all());
    list.extend(crate::app::folders::all());
    list.extend(crate::app::guides::all());
    list
}

/// Every scenario: the app's, then each plugin's.
pub fn all() -> Vec<Scenario> {
    let mut list = app();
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
    // The App spec's own states install both built-ins (D-APP-052), so they
    // say so, apart from the shell's (ARCH-011).
    let app_listed = |s: Scenario, plugin_name: &'static str| Listed {
        plugin: "app",
        plugin_name,
        name: s.name,
        about: s.about,
        mail_server: None,
    };
    let mut list: Vec<Listed> = shell()
        .into_iter()
        .map(|s| app_listed(s, "The app, no plugin"))
        .chain(
            crate::app::states::all()
                .into_iter()
                .chain(crate::app::models::all())
                .chain(crate::app::folders::all())
                .chain(crate::app::guides::all())
                .map(|s| app_listed(s, "The app, with Uplink and Downlink")),
        )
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

/// Point the app at another data folder, then take that folder away (APP-18).
/// The folder sits inside this data folder, so builds running side by side
/// never share it.
fn folder_missing(core: &Core) -> Result<(), CoreError> {
    fresh(core)?;
    let gone = core.data_dir().join("moved-away");
    std::fs::create_dir_all(&gone)?;
    drop(freeorbit_core::storage::open_app_db(&gone)?);
    freeorbit_core::data_folder::location::use_folder(core.data_dir(), &gone)?;
    std::fs::remove_dir_all(&gone)?;
    Ok(())
}

/// One scenario in a new folder, for a test, naming it if it fails. It is
/// built once a run and copied for each test (37i).
#[cfg(test)]
pub(crate) fn build(name: &str) -> (tempfile::TempDir, Core) {
    test_data_plugins();
    freeorbit_testdata_base::scenario_cache::build(name, find)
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

    #[test]
    fn the_list_gives_each_scenario_its_plugin_and_hint() {
        let listed = super::listed();
        let row = |name: &str| listed.iter().find(|s| s.name == name).unwrap();
        assert_eq!(row("fresh").plugin, "app");
        assert_eq!(row("update-ready").plugin, "uplink");
        assert_eq!(row("gmail-fresh").plugin, "uplink");
        assert_eq!(row("gmail-fresh").plugin_name, "Uplink");
        assert_eq!(row("gmail-fresh").mail_server, None);
        for name in [
            "gmail-imap-offered",
            "gmail-move-choosing",
            "gmail-watch-ready",
        ] {
            assert!(row(name).mail_server.unwrap().contains("{port}"), "{name}");
        }
    }
}

#[cfg(test)]
mod ai_off {
    /// The states that turn the assistant on, by name. Every other state is
    /// AI off with no model (Uplink R-GM-27, Downlink R-DR-29).
    fn ai_on(name: &str) -> bool {
        crate::app::models::ai_on(name)
            || crate::app::folders::ai_on(name)
            || crate::test_data_plugins()
                .iter()
                .any(|plugin| (plugin.scenario_ai_on)(name))
    }

    #[test]
    fn every_state_but_the_ai_ones_opens_with_ai_off() {
        let names: Vec<&str> = super::all()
            .into_iter()
            .map(|s| s.name)
            // A `-live` state starts the shared screen mail server; its
            // settings are those of the state it copies, checked here.
            .filter(|name| !ai_on(name) && !name.ends_with("-live"))
            .collect();
        assert!(names.len() > 100, "{}", names.len());
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
        // Each thread takes the next state as it finishes one, so a slow
        // build holds up only its own thread (37i).
        let next = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|scope| {
            for _ in 0..threads {
                let (names, next) = (&names, &next);
                scope.spawn(move || {
                    while let Some(name) =
                        names.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
                    {
                        let (_dir, core) = super::build(name);
                        assert!(!core.app_state().unwrap().assistant_on, "{name}");
                        assert!(core.tool_servers().unwrap().is_empty(), "{name}");
                    }
                });
            }
        });
    }
}
