//! Seeded app states: a data folder set to a point in a journey, so the app
//! can be started there. Each is built through core and plugin calls, never
//! raw SQL, so it keeps working after migrations.
//!
//! A scenario is added in the chunk that adds the rows it needs. Plugin
//! scenarios use the journey-state names in that plugin's `test-data.md`.
//! `fresh` and `gmail-prepare-started` are shell states (APP-03, APP-11).

use dealphabet_core::{Core, CoreError};
use dealphabet_degoogle_gmail as gmail;

const GMAIL: &str = "degoogle-gmail";

pub struct Scenario {
    pub name: &'static str,
    pub about: &'static str,
    pub build: fn(&Core) -> Result<(), CoreError>,
}

pub const SCENARIOS: &[Scenario] = &[
    Scenario {
        name: "fresh",
        about: "First run finished, privacy promise accepted, nothing installed. Opens on the catalog.",
        build: fresh,
    },
    Scenario {
        name: "gmail-fresh",
        about: "De-Google Gmail installed with every line approved. Journey not started.",
        build: gmail_fresh,
    },
    Scenario {
        name: "gmail-prepare-started",
        about: "De-Google Gmail journey in progress, left on the Prepare part. Launch offers to resume there.",
        build: gmail_prepare_started,
    },
    Scenario {
        name: "gmail-provider-list",
        about: "Prepare is open on the provider list, with nothing picked.",
        build: gmail_prepare_started,
    },
    Scenario {
        name: "gmail-provider-chosen",
        about: "Prepare is open on the provider list, and Proton Mail was picked.",
        build: gmail_provider_chosen,
    },
];

pub fn find(name: &str) -> Option<&'static Scenario> {
    SCENARIOS.iter().find(|s| s.name == name)
}

fn fresh(core: &Core) -> Result<(), CoreError> {
    core.accept_privacy()
}

fn gmail_fresh(core: &Core) -> Result<(), CoreError> {
    fresh(core)?;
    core.install(GMAIL, &[])
}

fn gmail_prepare_started(core: &Core) -> Result<(), CoreError> {
    gmail_fresh(core)?;
    gmail::start_journey(&core.context(GMAIL)?)?;
    core.set_journey_place(GMAIL, "prepare", "")?;
    Ok(())
}

fn gmail_provider_chosen(core: &Core) -> Result<(), CoreError> {
    gmail_prepare_started(core)?;
    gmail::pick_provider(&core.context(GMAIL)?, "proton")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use gmail::JourneyStatus;

    fn build(name: &str) -> (tempfile::TempDir, Core) {
        let dir = tempfile::tempdir().unwrap();
        let core = crate::open(dir.path()).unwrap();
        (find(name).unwrap().build)(&core).unwrap();
        (dir, core)
    }

    #[test]
    fn names_are_unique_and_kebab_case() {
        let mut seen = std::collections::HashSet::new();
        for s in SCENARIOS {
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
    fn gmail_fresh_has_not_started() {
        let (_dir, core) = build("gmail-fresh");
        let gmail = core.plugins().unwrap();
        let gmail = gmail.iter().find(|p| p.manifest.id == GMAIL).unwrap();
        assert!(gmail.installed && gmail.enabled);
        let status = gmail::journey_status(&core.context(GMAIL).unwrap()).unwrap();
        assert_eq!(status, JourneyStatus::NotStarted);
    }

    #[test]
    fn gmail_prepare_started_resumes_on_prepare() {
        let (_dir, core) = build("gmail-prepare-started");
        let place = core.journey_place().unwrap().unwrap();
        assert_eq!(
            (place.plugin_id.as_str(), place.part.as_str()),
            (GMAIL, "prepare")
        );
        let status = gmail::journey_status(&core.context(GMAIL).unwrap()).unwrap();
        assert_eq!(status, JourneyStatus::InProgress);
    }

    #[test]
    fn gmail_provider_list_has_every_provider_and_no_pick() {
        let (_dir, core) = build("gmail-provider-list");
        let choice = gmail::provider_choice(&core.context(GMAIL).unwrap()).unwrap();
        assert_eq!(choice.picked_id, None);
        assert!(!choice.providers.is_empty());
    }

    #[test]
    fn gmail_provider_chosen_has_proton_picked() {
        let (_dir, core) = build("gmail-provider-chosen");
        let choice = gmail::provider_choice(&core.context(GMAIL).unwrap()).unwrap();
        assert_eq!(choice.picked_id.as_deref(), Some("proton"));
    }
}
