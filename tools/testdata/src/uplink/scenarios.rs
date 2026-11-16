//! Journey points for Uplink. Built through core and plugin calls. The two
//! shared states that hold no data are here; every other state is in the
//! module of its flow's dataset.

use freeorbit_core::{Core, CoreError};

use crate::scenarios::Scenario;

const UPLINK: &str = freeorbit_uplink::ID;

/// Every Uplink scenario, gathered from its flow areas' state lists.
pub fn all() -> Vec<Scenario> {
    let mut list = vec![
        Scenario {
            name: "gmail-fresh",
            about: "Uplink installed with every line approved. Journey not started.",
            states: &["gmail-fresh"],
            build: gmail_fresh,
        },
        Scenario {
            name: "gmail-prepare-started",
            about: "Uplink journey in progress, left on the Prepare part. Launch offers to resume there.",
            states: &["gmail-prepare-started"],
            build: gmail_prepare_started,
        },
    ];
    list.extend(super::app_states::all());
    list.extend(super::shared_states::all());
    list.extend(super::model_states::all());
    list.extend(super::live_states::all());
    list.extend(super::updates::all());
    list.extend(super::guides_tab::all());
    list.extend(super::ask::all());
    list.extend(super::assess::all());
    list.extend(super::discover::all());
    list.extend(super::provider::all());
    list.extend(super::move_mail::states::all());
    list.extend(super::forwarding::states::all());
    list.extend(super::notify::states::all());
    list.extend(super::retire::states::all());
    list
}

/// The fixed today of every Uplink state but the app's own: the
/// assistant model states, `gmail-update-asks-more`, and the app states,
/// which keep the real day. Check existing's states open a year later
/// (`CHECK_TODAY`).
pub fn today(name: &str) -> Option<&'static str> {
    let app = name.starts_with("gmail-model-")
        || name == "gmail-update-asks-more"
        || super::app_states::NAMES.contains(&name);
    if name.starts_with("gmail-gtab-check") {
        return Some(super::guides_tab::CHECK_TODAY);
    }
    (!app && all().iter().any(|s| s.name == name)).then_some(super::checklist_mailbox::TODAY)
}

pub fn fresh(core: &Core) -> Result<(), CoreError> {
    crate::scenarios::fresh(core)
}

pub(crate) fn gmail_fresh(core: &Core) -> Result<(), CoreError> {
    fresh(core)?;
    core.install(UPLINK, &[])
}

/// `gmail-prepare-started`: a fresh app with the journey started.
pub(crate) fn gmail_prepare_started(core: &Core) -> Result<(), CoreError> {
    gmail_fresh(core)?;
    core.context(UPLINK)?.start_journey()?;
    core.set_journey_place(UPLINK, "prepare", "")?;
    Ok(())
}

/// What to type where in a scenario that needs the GreenMail mail server,
/// for `pnpm try`. `{port}` is GreenMail's IMAP port.
pub fn mail_server(name: &str) -> Option<&'static str> {
    match name {
        "gmail-imap-offered" => Some(
            "Prepare > Bring in your mail > Or connect to Gmail with IMAP, to read DS-GM-28 small:\n\
             \x20  Server 127.0.0.1:{port}   Sign in as tomas.okafor@gmail.test   App password DLPH-D28-CANARY-APPPW-1",
        ),
        "gmail-move-choosing" => Some(
            "Move > Mail, to copy into the new mailbox:\n\
             \x20  Server 127.0.0.1:{port}   Sign in as mara.lindqvist@newmail.example.net   App password dlph-app-password-1",
        ),
        "gmail-watch-ready"
        | "gmail-finished-kept-dormant"
        | "gmail-finished-delete-started"
        | "gmail-watch-stopped" => Some(
            "Move > Mail, to connect the new mailbox the watch reads, which holds DS-GM-37's mail:\n\
             \x20  Server 127.0.0.1:{port}   Sign in as watch@newmail.example.net   App password dlph-app-password-1\n\
             Then Finish > Watch for services you missed > Check now.",
        ),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenarios::build;
    use freeorbit_uplink::JourneyStatus;

    #[test]
    fn gmail_fresh_has_not_started() {
        let (_dir, core) = build("gmail-fresh");
        let plugins = core.plugins().unwrap();
        let gmail = plugins.iter().find(|p| p.manifest.id == UPLINK).unwrap();
        assert!(gmail.installed && gmail.enabled);
        let status = core.context(UPLINK).unwrap().journey_status().unwrap();
        assert_eq!(status, JourneyStatus::NotStarted);
    }

    #[test]
    fn gmail_prepare_started_resumes_on_prepare() {
        let (_dir, core) = build("gmail-prepare-started");
        let place = core.journey_place().unwrap().unwrap();
        assert_eq!(
            (place.plugin_id.as_str(), place.part.as_str()),
            (UPLINK, "prepare")
        );
        let status = core.context(UPLINK).unwrap().journey_status().unwrap();
        assert_eq!(status, JourneyStatus::InProgress);
    }

    #[test]
    fn every_state_but_the_apps_opens_on_the_fixed_today() {
        let today = crate::scenarios::today_for;
        for name in [
            "gmail-fresh",
            "gmail-prepare-started",
            "gmail-notify-ready",
            "gmail-updates-typical",
            "gmail-ask-why",
            "gmail-copy-live",
        ]
        .into_iter()
        .chain(crate::uplink::assess::states::NAMES.iter().copied())
        {
            assert_eq!(today(name), Some("2026-11-13"), "{name}");
        }
        for name in [
            "gmail-model-cloud",
            "gmail-update-asks-more",
            "fresh",
            "update-ready",
        ] {
            assert_eq!(today(name), None, "{name}");
        }
    }

    #[test]
    fn the_list_gives_each_scenario_its_plugin_and_hint() {
        let listed = crate::scenarios::listed();
        let row = |name: &str| listed.iter().find(|s| s.name == name).unwrap();
        assert_eq!(row("fresh").plugin, "app");
        assert_eq!(row("update-ready").plugin, UPLINK);
        assert_eq!(row("gmail-fresh").plugin, UPLINK);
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
