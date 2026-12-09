//! The App's launch and plugin states: DS-APP-1 and DS-APP-2 in
//! docs/app/test-data/launch.md and plugins.md (D-APP-057). Each builds on
//! `app-small`: the promise passed, Uplink and Downlink installed and on,
//! Uplink paused in Accounts on item 0007 of 24 services, and Downlink paused
//! in Requests on 12 companies, used last.
//!
//! `app-medium` and the hand-over preview (DS-APP-3) come with the model
//! stand-ins in 38i2, which `app-medium` also holds.

use std::sync::Arc;

use freeorbit_core::{Core, CoreError, LaunchWhenPaused, MemorySecrets};
use freeorbit_plugin_api::Plugin;

use crate::scenarios::Scenario;

const UPLINK: &str = freeorbit_uplink::ID;
const DOWNLINK: &str = freeorbit_downlink::ID;

/// Services and companies in `app-small`.
pub const SERVICES: u32 = 24;
pub const COMPANIES: u32 = 12;
/// The Uplink item `app-small` leaves open, the 7th service.
pub const OPEN_ITEM: &str = "APPMARK-uplink-0007";

/// The App spec's launch and plugin states, each built on `app-small`.
pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "app-small",
            about: "Promise passed; Uplink paused in Accounts on item 0007 of 24 services, Downlink paused in Requests on 12 companies and used last.",
            states: &["app-small"],
            build: small,
        },
        Scenario {
            name: "app-uplink-mid-step",
            about: "app-small with Uplink used last: 6 services marked done, item 0007 open. Launch offers Uplink and lists Downlink.",
            states: &["app-uplink-mid-step"],
            build: uplink_mid_step,
        },
        Scenario {
            name: "app-paused-off",
            about: "app-small with Uplink used last, then turned off. Launch offers to turn it on, and lists Downlink.",
            states: &["app-paused-off"],
            build: paused_off,
        },
        Scenario {
            name: "app-paused-waiting",
            about: "app-small with Uplink used last, then updated to ask for a new line, so it is off until approved.",
            states: &["app-paused-waiting"],
            build: paused_waiting,
        },
        Scenario {
            name: "app-paused-uninstalled",
            about: "app-small with Uplink used last, then uninstalled with its data kept. Launch offers Downlink only.",
            states: &["app-paused-uninstalled"],
            build: paused_uninstalled,
        },
        Scenario {
            name: "app-paused-resume",
            about: "app-uplink-mid-step with When a move is paused set to Resume: launch opens Uplink's Accounts at item 0007.",
            states: &["app-paused-resume"],
            build: paused_resume,
        },
        Scenario {
            name: "app-paused-catalog",
            about: "app-uplink-mid-step with When a move is paused set to Go to the catalog: launch opens the catalog.",
            states: &["app-paused-catalog"],
            build: paused_catalog,
        },
        Scenario {
            name: "app-paused-off-resume",
            about: "app-paused-off with Resume chosen: launch still offers to turn Uplink on.",
            states: &["app-paused-off-resume"],
            build: paused_off_resume,
        },
        Scenario {
            name: "app-paused-waiting-resume",
            about: "app-paused-waiting with Resume chosen: launch still offers Review in the catalog.",
            states: &["app-paused-waiting-resume"],
            build: paused_waiting_resume,
        },
        Scenario {
            name: "app-downlink-listed",
            about: "app-small with Downlink uninstalled and its data deleted: listed in the catalog, not installed.",
            states: &["app-downlink-listed"],
            build: downlink_listed,
        },
        Scenario {
            name: "app-uplink-off",
            about: "app-small with Uplink turned off, paused at item 0007.",
            states: &["app-uplink-off"],
            build: uplink_off,
        },
        Scenario {
            name: "app-look-system-bar",
            about: "app-small with Use the system title bar on (APP-39.14): on Linux and Windows the next launch draws the system's frame.",
            states: &["app-look-system-bar"],
            build: look_system_bar,
        },
        Scenario {
            name: "app-uplink-kept",
            about: "app-small with Uplink uninstalled and its data kept.",
            states: &["app-uplink-kept"],
            build: uplink_kept,
        },
    ]
}

/// `app-small`, on `core`.
pub(crate) fn small(core: &Core) -> Result<(), CoreError> {
    crate::scenarios::fresh(core)?;
    core.install(UPLINK, &[])?;
    seed_uplink(core)?;
    seed_downlink(core)
}

/// Seed Uplink, which the caller has installed: 24 services, and item 0007 as its place.
fn seed_uplink(core: &Core) -> Result<(), CoreError> {
    let ctx = core.context(UPLINK)?;
    for n in 1..=SERVICES {
        freeorbit_uplink::add_service(&ctx, &format!("APPMARK-uplink-{n:04}"))?;
    }
    core.set_journey_place(UPLINK, "accounts", OPEN_ITEM)?;
    Ok(())
}

/// Downlink installed with 12 companies, and its journey used last.
pub(crate) fn seed_downlink(core: &Core) -> Result<(), CoreError> {
    core.install(DOWNLINK, &[])?;
    for n in 1..=COMPANIES {
        let name = format!("APPMARK-downlink-{n:04}");
        let email = format!("privacy@appmark-downlink-{n:04}.test");
        crate::downlink::shared::add_own(core, &name, &email, "", "")?;
    }
    core.set_journey_place(DOWNLINK, "requests", "")?;
    Ok(())
}

/// Use Uplink again, so it is the journey launch offers first.
fn use_uplink(core: &Core) -> Result<(), CoreError> {
    core.set_journey_place(UPLINK, "accounts", OPEN_ITEM)?;
    Ok(())
}

fn uplink_mid_step(core: &Core) -> Result<(), CoreError> {
    small(core)?;
    let ctx = core.context(UPLINK)?;
    for n in 1..=6 {
        freeorbit_uplink::set_status(&ctx, &organization(core, n)?, "done")?;
    }
    use_uplink(core)
}

fn paused_off(core: &Core) -> Result<(), CoreError> {
    small(core)?;
    use_uplink(core)?;
    core.set_enabled(UPLINK, false)
}

/// Uplink is installed through the version before its last network line, so
/// the app on this folder sees that line as new and keeps Uplink off.
fn paused_waiting(core: &Core) -> Result<(), CoreError> {
    crate::scenarios::fresh(core)?;
    let plugins: Vec<Arc<dyn Plugin>> = vec![
        crate::uplink::shared_states::older_uplink()?,
        Arc::new(freeorbit_downlink::Downlink::new()),
    ];
    let then = Core::open(core.data_dir(), plugins, Arc::new(MemorySecrets::default()))?;
    then.install(UPLINK, &[])?;
    seed_uplink(&then)?;
    seed_downlink(&then)?;
    use_uplink(&then)
}

fn paused_uninstalled(core: &Core) -> Result<(), CoreError> {
    small(core)?;
    use_uplink(core)?;
    core.uninstall(UPLINK, false)
}

// APP-11.6: each sets the choice, then the scenario's folder is quit and opened again at launch.
fn paused_resume(core: &Core) -> Result<(), CoreError> {
    uplink_mid_step(core)?;
    core.set_launch_when_paused(LaunchWhenPaused::Resume)?;
    Ok(())
}

fn paused_catalog(core: &Core) -> Result<(), CoreError> {
    uplink_mid_step(core)?;
    core.set_launch_when_paused(LaunchWhenPaused::Catalog)?;
    Ok(())
}

fn paused_off_resume(core: &Core) -> Result<(), CoreError> {
    paused_off(core)?;
    core.set_launch_when_paused(LaunchWhenPaused::Resume)?;
    Ok(())
}

/// The choice is saved through `core`, which opens the same folder as the older Uplink did.
fn paused_waiting_resume(core: &Core) -> Result<(), CoreError> {
    paused_waiting(core)?;
    core.set_launch_when_paused(LaunchWhenPaused::Resume)?;
    Ok(())
}

fn downlink_listed(core: &Core) -> Result<(), CoreError> {
    small(core)?;
    core.uninstall(DOWNLINK, true)
}

fn uplink_off(core: &Core) -> Result<(), CoreError> {
    small(core)?;
    core.set_enabled(UPLINK, false)
}

fn look_system_bar(core: &Core) -> Result<(), CoreError> {
    small(core)?;
    let mut look = core.app_state()?.look;
    look.title_bar = freeorbit_core::TitleBar::System;
    core.set_look(&look).map(|_| ())
}

fn uplink_kept(core: &Core) -> Result<(), CoreError> {
    small(core)?;
    core.uninstall(UPLINK, false)
}

/// The checklist key of the `n`th `APPMARK-uplink-` service.
fn organization(core: &Core, n: u32) -> Result<String, CoreError> {
    let name = format!("APPMARK-uplink-{n:04}");
    let ctx = core.context(UPLINK)?;
    freeorbit_uplink::scan_status(&ctx, None)?
        .services
        .into_iter()
        .find(|row| row.name == name)
        .map(|row| row.organization)
        .ok_or_else(|| CoreError::Refused(format!("no service {name}")))
}

#[cfg(test)]
mod tests {
    use freeorbit_core::PluginReady;

    use super::*;
    use crate::scenarios::build;

    fn offered(core: &Core) -> Vec<(String, PluginReady)> {
        core.paused_journeys()
            .unwrap()
            .into_iter()
            .map(|j| (j.place.plugin_id, j.state))
            .collect()
    }

    #[test]
    fn app_small_holds_both_journeys_downlink_last() {
        let (_dir, core) = build("app-small");
        assert!(core.app_state().unwrap().privacy_accepted);
        let ctx = core.context(UPLINK).unwrap();
        assert_eq!(
            freeorbit_uplink::scan_status(&ctx, None)
                .unwrap()
                .services
                .len(),
            SERVICES as usize
        );
        let companies = freeorbit_downlink::my_companies(&core.context(DOWNLINK).unwrap()).unwrap();
        assert_eq!(companies.len(), COMPANIES as usize);
        assert_eq!(
            offered(&core),
            [
                (DOWNLINK.into(), PluginReady::On),
                (UPLINK.into(), PluginReady::On)
            ]
        );
    }

    #[test]
    fn each_paused_state_offers_as_its_row_says() {
        // APP-11.4, APP-11.5: launch.md's journey states.
        use LaunchWhenPaused::{Ask, Catalog, Resume};
        // A scenario, the journeys its launch offers, and its launch choice.
        type Row = (
            &'static str,
            &'static [(&'static str, PluginReady)],
            LaunchWhenPaused,
        );
        let rows: [Row; 8] = [
            (
                "app-uplink-mid-step",
                &[(UPLINK, PluginReady::On), (DOWNLINK, PluginReady::On)],
                Ask,
            ),
            (
                "app-paused-off",
                &[(UPLINK, PluginReady::Off), (DOWNLINK, PluginReady::On)],
                Ask,
            ),
            (
                "app-paused-waiting",
                &[(UPLINK, PluginReady::Waiting), (DOWNLINK, PluginReady::On)],
                Ask,
            ),
            (
                "app-paused-uninstalled",
                &[(DOWNLINK, PluginReady::On)],
                Ask,
            ),
            (
                "app-paused-resume",
                &[(UPLINK, PluginReady::On), (DOWNLINK, PluginReady::On)],
                Resume,
            ),
            (
                "app-paused-catalog",
                &[(UPLINK, PluginReady::On), (DOWNLINK, PluginReady::On)],
                Catalog,
            ),
            (
                "app-paused-off-resume",
                &[(UPLINK, PluginReady::Off), (DOWNLINK, PluginReady::On)],
                Resume,
            ),
            (
                "app-paused-waiting-resume",
                &[(UPLINK, PluginReady::Waiting), (DOWNLINK, PluginReady::On)],
                Resume,
            ),
        ];
        for (name, want, choice) in rows {
            // A launch opens the folder again, which is when an update's new line shows.
            let (dir, core) = build(name);
            drop(core);
            let core = crate::open(dir.path()).unwrap();
            let want: Vec<(String, PluginReady)> = want
                .iter()
                .map(|(id, state)| ((*id).to_owned(), *state))
                .collect();
            assert_eq!(offered(&core), want, "{name}");
            assert_eq!(
                core.app_state().unwrap().launch_when_paused,
                choice,
                "{name}"
            );
        }
    }

    #[test]
    fn each_plugin_state_is_as_its_row_says() {
        let flags = |core: &Core, id: &str| {
            let p = core
                .plugins()
                .unwrap()
                .into_iter()
                .find(|p| p.manifest.id == id)
                .unwrap();
            (p.installed, p.enabled)
        };
        let (dir, core) = build("app-downlink-listed");
        assert_eq!(flags(&core, DOWNLINK), (false, false));
        assert!(
            !dir.path().join("plugins").join(DOWNLINK).exists(),
            "its data is deleted"
        );
        let (_dir, core) = build("app-uplink-off");
        assert_eq!(flags(&core, UPLINK), (true, false));
        let (dir, core) = build("app-uplink-kept");
        assert_eq!(flags(&core, UPLINK), (false, false));
        assert!(
            dir.path().join("plugins").join(UPLINK).exists(),
            "its data is kept"
        );
    }

    #[test]
    fn neither_plugins_storage_holds_the_others_markers() {
        // R-APP-18, APP-37.4: each plugin's folder holds only its own markers.
        let (dir, core) = build("app-small");
        drop(core);
        let read_all = |id: &str| -> String {
            let mut text = String::new();
            let mut stack = vec![dir.path().join("plugins").join(id)];
            while let Some(path) = stack.pop() {
                if path.is_dir() {
                    stack.extend(std::fs::read_dir(&path).unwrap().map(|e| e.unwrap().path()));
                } else {
                    text.push_str(&String::from_utf8_lossy(&std::fs::read(&path).unwrap()));
                }
            }
            text
        };
        let uplink = read_all(UPLINK);
        let downlink = read_all(DOWNLINK);
        assert!(
            uplink.contains("APPMARK-uplink-0001"),
            "the check reads the files"
        );
        assert!(
            downlink.contains("APPMARK-downlink-0001"),
            "the check reads the files"
        );
        assert!(!uplink.contains("APPMARK-downlink-"));
        assert!(!downlink.contains("APPMARK-uplink-"));
    }
}
