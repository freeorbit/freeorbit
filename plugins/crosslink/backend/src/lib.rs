//! Crosslink: move passwords, passkeys, and two-factor codes to apps the user
//! picks. The plugin keeps the list of what is done and never holds a
//! password (D-APP-189). See docs/plugins/crosslink/architecture.md.

pub mod choice;
mod day;
mod migrations;
pub mod names;
pub mod overview;
pub mod shipped;
pub mod sources;

use std::sync::OnceLock;

use freeorbit_plugin_api::{Manifest, Migration, Plugin};

pub use choice::{choice, mark_set_up, pick_codes, pick_manager, Choice, MANAGER_CODES, OWN};
pub use freeorbit_plugin_api::JourneyStatus;
pub use names::{OWN_NAME_MAX, SOURCE_NAME_MAX};
pub use overview::{
    overview, Block, Next, Overview, Phase, Prepare, PrepareStep, SourceLine, State,
};
pub use shipped::{
    authenticators, managers, setup_guide, Authenticator, Guide, GuideSection, Manager, SourceLink,
};
pub use sources::{
    add as add_source, remove as remove_sources, rename as rename_source, sources, Product, Source,
    SourceKind, Step, StepRow, PRODUCTS,
};

pub const ID: &str = "crosslink";

const MANIFEST: &str = include_str!("../../manifest.toml");

#[derive(Debug, Default)]
pub struct Crosslink;

impl Crosslink {
    pub fn new() -> Self {
        Self
    }
}

impl Plugin for Crosslink {
    fn manifest(&self) -> &Manifest {
        static PARSED: OnceLock<Manifest> = OnceLock::new();
        PARSED.get_or_init(|| {
            Manifest::from_toml(MANIFEST).expect("plugins/crosslink/manifest.toml is valid")
        })
    }

    fn migrations(&self) -> &'static [Migration] {
        migrations::MIGRATIONS
    }
}

/// A core with this plugin installed, in a folder that goes with the handle.
#[cfg(test)]
pub(crate) fn installed() -> (tempfile::TempDir, freeorbit_core::Core) {
    use std::sync::Arc;

    use freeorbit_core::{Core, MemorySecrets};

    let dir = tempfile::tempdir().unwrap();
    let core = Core::open(
        dir.path(),
        vec![Arc::new(Crosslink::new())],
        Arc::new(MemorySecrets::default()),
    )
    .unwrap();
    core.install(ID, &[]).unwrap();
    (dir, core)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_is_valid_and_asks_for_no_account_host_or_ai_action() {
        let manifest = Crosslink::new().manifest().clone();
        assert_eq!(
            (manifest.id.as_str(), manifest.story_prefix.as_str()),
            (ID, "PW")
        );
        assert!(
            manifest.hosts.is_empty()
                && manifest.accounts.is_empty()
                && manifest.ai_actions.is_empty()
        );
        // PW-01.6: what it keeps says it never holds a password.
        assert!(manifest
            .storage
            .iter()
            .any(|line| line.contains("Never a password")));
    }

    #[test]
    fn a_fresh_plugin_starts_its_journey_once() {
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        assert_eq!(ctx.journey_status().unwrap(), JourneyStatus::NotStarted);
        assert_eq!(ctx.start_journey().unwrap(), JourneyStatus::InProgress);
        assert_eq!(ctx.start_journey().unwrap(), JourneyStatus::InProgress);
    }
}
