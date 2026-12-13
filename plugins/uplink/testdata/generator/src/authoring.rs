//! `gmail-catalog-authoring`, DS-GM-41: a checklist of the services the
//! shipped catalog should cover next, from `catalog-targets.toml`, so a
//! developer build's Guides tab can find, check, and ship their guides
//! (GM-35 to GM-41, D-GM-229). Synthetic mail from public service domains
//! to the persona; no person, address, or real mail.
//!
//! Claude is not connected and no stand-in is set, so the key the developer
//! connects stays in the keychain and every run is a real, paid one that
//! the Fetch confirmation asks about.

use freeorbit_core::{Core, CoreError};
use freeorbit_plugin_api::PluginError;
use freeorbit_uplink::{self as uplink, GuideWhich};
use serde::Deserialize;

use crate::checklist_mailbox::{self, Service, Style};
use crate::scenarios::gmail_prepare_started;
use crate::takeout;
use crate::testkit::Scenario;
use crate::Rng;

const UPLINK: &str = freeorbit_uplink::ID;
const TARGETS: &str = include_str!("../catalog-targets.toml");
/// DS-GM-41's seed.
pub const SEED: u64 = 20_261_202;
/// The S numbers of the targets start here, past DS-GM-23's.
const FIRST_NUMBER: u32 = 1_000;
/// Account mail, so each row reads as an account and is ticked first.
const SUBJECTS: &[&str] = &[
    "Please verify your email address",
    "Security notice",
    "Your account",
];

/// One service the catalog should cover.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Target {
    pub name: String,
    pub domain: String,
    pub category: String,
    pub wave: u8,
    #[serde(default)]
    pub countries: Vec<String>,
    #[serde(default)]
    pub also: Vec<String>,
    #[serde(default)]
    pub flag: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Targets {
    target: Vec<Target>,
}

/// Every target, in the file's order. A file that does not parse names
/// itself and the place, as the plugin's own errors do (ERR-102).
pub fn targets() -> Result<Vec<Target>, CoreError> {
    toml::from_str::<Targets>(TARGETS)
        .map(|file| file.target)
        .map_err(|err| PluginError::Other(format!("catalog-targets.toml: {err}")).into())
}

/// The authoring state.
pub fn all() -> Vec<Scenario> {
    vec![Scenario {
        name: "gmail-catalog-authoring",
        about: "DS-GM-41: every catalog target scanned with 3 account mails each and placed in its category, AI on, Claude not connected; for a developer build's Find new, Review, and Ship many (D-GM-229).",
        states: &["gmail-catalog-authoring"],
        build: authoring,
    }]
}

fn service(number: u32, target: &Target) -> Service {
    Service {
        number,
        name: target.name.clone(),
        catalog_id: None,
        hosts: vec![target.domain.clone()],
        category: "unsorted",
        guide: false,
        style: Style::Plain(SUBJECTS),
        added_task: None,
    }
}

fn authoring(core: &Core) -> Result<(), CoreError> {
    let targets = targets()?;
    gmail_prepare_started(core)?;
    let mut messages = Vec::new();
    for (at, target) in targets.iter().enumerate() {
        let number = FIRST_NUMBER + at as u32;
        let mut rng = Rng::new(SEED ^ (u64::from(number) << 20));
        messages.extend(checklist_mailbox::for_service(
            &service(number, target),
            &mut rng,
            Some(3),
        ));
    }
    let built = checklist_mailbox::takeout(&messages, "d41", targets.len(), SEED);
    let path = core.data_dir().join("Takeout-d41.zip");
    takeout::write_zip(&built, &path).map_err(|err| CoreError::Io(std::io::Error::other(err)))?;
    core.note_file(UPLINK, uplink::FILE_KEY, &path)?;
    let ctx = core.context(UPLINK)?;
    uplink::read_takeout(&ctx, &mut || false)?;
    crate::read_scan(&ctx, &mut || false)?;
    for target in &targets {
        uplink::set_category(&ctx, &target.domain, &target.category)?;
        if let Some(reason) = &target.flag {
            uplink::flag_guide(
                &ctx,
                &target.domain,
                uplink::TaskId::ChangeEmail,
                GuideWhich::Ours,
                Some(reason),
            )?;
        }
    }
    core.set_assistant_on(true)?;
    core.set_journey_place(UPLINK, "accounts", "checklist")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn every_target_is_well_formed() {
        let targets = targets().expect("the targets file parses");
        let mut domains = BTreeSet::new();
        for t in &targets {
            assert!(
                uplink::Category::parse(&t.category).is_some(),
                "{}: no category {}",
                t.name,
                t.category
            );
            assert!(
                domains.insert(t.domain.clone()),
                "{} is listed twice",
                t.domain
            );
            assert!(
                !t.domain.ends_with(".test"),
                "{}: a target is a real public service",
                t.name
            );
            assert!((1..=3).contains(&t.wave), "{}: wave {}", t.name, t.wave);
            for code in &t.countries {
                assert!(
                    code.len() == 2 && code.chars().all(|c| c.is_ascii_uppercase()),
                    "{}: {code}",
                    t.name
                );
            }
        }
    }

    #[test]
    fn each_target_waits_in_find_new_or_ships() {
        let (_dir, core) = built();
        let ctx = core.context(UPLINK).expect("uplink");
        let find = uplink::guides_view(&ctx)
            .expect("the Guides tab")
            .lists
            .find_new;
        let catalog = uplink::shipped_catalog();
        for t in targets()
            .expect("targets")
            .iter()
            .filter(|t| t.flag.is_none())
        {
            match find.iter().find(|r| r.organization == t.domain) {
                Some(row) => assert_eq!(row.category_id, t.category, "{}", t.domain),
                // A target with a shipped guide has left Find new.
                None => assert!(
                    catalog
                        .hit(
                            &t.domain,
                            &BTreeSet::from([t.domain.clone()]),
                            &BTreeSet::new()
                        )
                        .is_some(),
                    "{} is in Find new or has a shipped guide",
                    t.domain
                ),
            }
        }
        assert!(
            !core.claude().expect("claude state").connected,
            "no key is seeded"
        );
        // The real day, so a shipped guide's checked date is true.
        assert_eq!(crate::scenarios::today("gmail-catalog-authoring"), None);
    }

    fn built() -> (tempfile::TempDir, Core) {
        let dir = tempfile::tempdir().expect("a temp dir");
        let core = crate::open(dir.path()).expect("an app");
        authoring(&core).expect("the authoring state");
        (dir, core)
    }
}
