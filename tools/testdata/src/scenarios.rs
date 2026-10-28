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
    Scenario {
        name: "gmail-archive-noted",
        about: "A tiny Takeout is picked. Its name and size are shown, and it has not been read.",
        build: gmail_archive_noted,
    },
    Scenario {
        name: "gmail-archive-read",
        about: "The tiny Takeout has been read. Prepare opens on the size of the job.",
        build: gmail_archive_read,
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

fn note_tiny_archive(core: &Core) -> Result<std::path::PathBuf, CoreError> {
    gmail_prepare_started(core)?;
    let path = core.data_dir().join("Takeout-tiny.zip");
    let built = crate::takeout::build(crate::takeout::Profile::Tiny, crate::DEFAULT_SEED);
    crate::takeout::write_zip(&built, &path)
        .map_err(|err| CoreError::Io(std::io::Error::other(err)))?;
    core.note_file(GMAIL, gmail::FILE_KEY, &path)?;
    Ok(path)
}

fn gmail_archive_noted(core: &Core) -> Result<(), CoreError> {
    note_tiny_archive(core)?;
    Ok(())
}

fn gmail_archive_read(core: &Core) -> Result<(), CoreError> {
    note_tiny_archive(core)?;
    gmail::read_takeout(&core.context(GMAIL)?, &mut || false)?;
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

    #[test]
    fn gmail_archive_noted_names_the_file_and_does_not_read_it() {
        let (_dir, core) = build("gmail-archive-noted");
        let ctx = core.context(GMAIL).unwrap();
        let file = ctx.file(gmail::FILE_KEY).unwrap().unwrap();
        assert_eq!(file.name, "Takeout-tiny.zip");
        assert!(file.bytes > 0);
        assert!(gmail::takeout_summary(&ctx).unwrap().is_none());
        let jobs = core.jobs().unwrap();
        assert!(jobs.iter().all(|job| job.kind != gmail::JOB_KIND));
    }

    #[test]
    fn gmail_archive_read_has_the_tiny_summary() {
        let (dir, core) = build("gmail-archive-read");
        let ctx = core.context(GMAIL).unwrap();
        let summary = gmail::takeout_summary(&ctx).unwrap().unwrap();
        assert_eq!(summary.messages, 25);
        assert_eq!(summary.contacts, 6);
        assert_eq!(summary.calendars, 1);
        assert_eq!(summary.service_estimate, 8);
        assert!(!format!("{summary:?}").contains("DLPH-CANARY-BODY"));
        let path = dir.path().join("Takeout-tiny.zip");
        let before = std::fs::read(&path).unwrap();
        gmail::read_takeout(&ctx, &mut || false).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }
}
