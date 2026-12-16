//! The data Crosslink ships, compiled in from `data/`: the managers
//! (PW-03), the authenticators (PW-11), and the guides (PW-04). Each fact has
//! a source link and the day it was checked.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use specta::Type;

include!(concat!(env!("OUT_DIR"), "/guide_files.rs"));

const MANAGERS: &str = include_str!("../../../data/managers.toml");
const AUTHENTICATORS: &str = include_str!("../../../data/authenticators.toml");

/// A page a fact or a guide was checked against.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Type)]
#[serde(deny_unknown_fields)]
#[serde(rename = "CrosslinkSourceLink")]
pub struct SourceLink {
    pub label: String,
    pub address: String,
}

/// One password manager, as the comparison shows it (PW-03.2).
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "CrosslinkManager")]
pub struct Manager {
    pub id: String,
    pub name: String,
    /// The card's line under its name, such as "A file you keep".
    pub detail: String,
    pub plans: String,
    /// Where the passwords are kept, such as "A file on your computer".
    pub kept: String,
    pub open_source: String,
    pub runs_on: String,
    pub syncs: String,
    /// What the card says about two-factor codes, such as "Premium only".
    pub codes: String,
    /// It can hold the user's two-factor codes (PW-11.1).
    pub holds_codes: bool,
    /// The paid plan codes need, with its price, such as "Premium, $19.80 a
    /// year". None: on every plan.
    pub codes_plan: Option<String>,
    pub passkeys: String,
    pub checked: String,
    pub sources: Vec<SourceLink>,
}

/// One authenticator app, as Where codes go shows it (PW-11.3).
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "CrosslinkAuthenticator")]
pub struct Authenticator {
    pub id: String,
    pub name: String,
    pub runs_on: String,
    pub open_source: String,
    pub backup: String,
    pub takes_from: String,
    pub checked: String,
    pub sources: Vec<SourceLink>,
}

/// The data files' own shapes, in TOML's snake_case, read into the types
/// above, which the page gets in camelCase.
mod file {
    use serde::Deserialize;

    use super::SourceLink;

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    pub(super) struct Managers {
        pub manager: Vec<Manager>,
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    pub(super) struct Manager {
        pub id: String,
        pub name: String,
        pub detail: String,
        pub plans: String,
        pub kept: String,
        pub open_source: String,
        pub runs_on: String,
        pub syncs: String,
        pub codes: String,
        pub holds_codes: bool,
        #[serde(default)]
        pub codes_plan: Option<String>,
        pub passkeys: String,
        pub checked: String,
        pub source: Vec<SourceLink>,
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    pub(super) struct Authenticators {
        pub authenticator: Vec<Authenticator>,
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    pub(super) struct Authenticator {
        pub id: String,
        pub name: String,
        pub runs_on: String,
        pub open_source: String,
        pub backup: String,
        pub takes_from: String,
        pub checked: String,
        pub source: Vec<SourceLink>,
    }
}

impl From<file::Manager> for Manager {
    fn from(m: file::Manager) -> Self {
        Manager {
            id: m.id,
            name: m.name,
            detail: m.detail,
            plans: m.plans,
            kept: m.kept,
            open_source: m.open_source,
            runs_on: m.runs_on,
            syncs: m.syncs,
            codes: m.codes,
            holds_codes: m.holds_codes,
            codes_plan: m.codes_plan,
            passkeys: m.passkeys,
            checked: m.checked,
            sources: m.source,
        }
    }
}

impl From<file::Authenticator> for Authenticator {
    fn from(a: file::Authenticator) -> Self {
        Authenticator {
            id: a.id,
            name: a.name,
            runs_on: a.runs_on,
            open_source: a.open_source,
            backup: a.backup,
            takes_from: a.takes_from,
            checked: a.checked,
            sources: a.source,
        }
    }
}

/// One guide section: a paragraph or numbered steps, and its link buttons.
/// Its field names are one word, so the file and the page read alike.
#[derive(Debug, Clone, Deserialize, Serialize, Type)]
#[serde(deny_unknown_fields)]
#[serde(rename = "CrosslinkGuideSection")]
pub struct GuideSection {
    pub heading: String,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub steps: Vec<String>,
    #[serde(default)]
    pub links: Vec<SourceLink>,
}

/// A guide, such as setting up a manager (PW-04). Drafts until a person
/// follows each one on its system (Q-171).
#[derive(Debug, Clone, Deserialize, Serialize, Type)]
#[serde(deny_unknown_fields)]
#[serde(rename = "CrosslinkGuide")]
pub struct Guide {
    pub id: String,
    pub title: String,
    pub checked: String,
    pub sources: Vec<SourceLink>,
    pub sections: Vec<GuideSection>,
}

/// The managers, in their fixed order, which is not a ranking (PW-03.1).
pub fn managers() -> &'static [Manager] {
    static PARSED: OnceLock<Vec<Manager>> = OnceLock::new();
    PARSED.get_or_init(|| {
        toml::from_str::<file::Managers>(MANAGERS)
            .expect("data/managers.toml is valid")
            .manager
            .into_iter()
            .map(Manager::from)
            .collect()
    })
}

/// The authenticators, in their fixed order (PW-11.1).
pub fn authenticators() -> &'static [Authenticator] {
    static PARSED: OnceLock<Vec<Authenticator>> = OnceLock::new();
    PARSED.get_or_init(|| {
        toml::from_str::<file::Authenticators>(AUTHENTICATORS)
            .expect("data/authenticators.toml is valid")
            .authenticator
            .into_iter()
            .map(Authenticator::from)
            .collect()
    })
}

/// Every shipped guide, by its file name.
pub(crate) fn guides() -> &'static [Guide] {
    static PARSED: OnceLock<Vec<Guide>> = OnceLock::new();
    PARSED.get_or_init(|| {
        GUIDE_FILES
            .iter()
            .map(|(file, text)| {
                toml::from_str::<Guide>(text).unwrap_or_else(|e| panic!("data/guides/{file}: {e}"))
            })
            .collect()
    })
}

/// The manager with this id.
pub(crate) fn manager(id: &str) -> Option<&'static Manager> {
    managers().iter().find(|m| m.id == id)
}

/// The guide with this id.
pub(crate) fn guide(id: &str) -> Option<&'static Guide> {
    guides().iter().find(|g| g.id == id)
}

/// The set-up guide for a manager id, or the general one for "own" (PW-03.4).
pub fn setup_guide(manager_id: &str) -> Option<&'static Guide> {
    guide(&format!("setup-{manager_id}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_day(day: &str) -> bool {
        crate::day::check_day(day).is_ok()
    }

    fn sound_links(what: &str, links: &[SourceLink]) {
        for link in links {
            assert!(
                link.address.starts_with("https://"),
                "{what}: {} is not https",
                link.address
            );
            assert!(!link.label.trim().is_empty(), "{what}: a link has no label");
        }
    }

    #[test]
    fn managers_are_the_three_in_their_fixed_order_each_with_a_source() {
        // PW-03.1, PW-03.3
        let ids: Vec<&str> = managers().iter().map(|m| m.id.as_str()).collect();
        assert_eq!(ids, ["bitwarden", "keepassxc", "proton-pass"]);
        for m in managers() {
            assert!(is_day(&m.checked), "{}", m.id);
            assert!(!m.sources.is_empty(), "{}", m.id);
            sound_links(&m.id, &m.sources);
            assert!(
                m.holds_codes || m.codes_plan.is_none(),
                "{}: a plan for codes it cannot hold",
                m.id
            );
        }
    }

    #[test]
    fn authenticators_are_the_four_in_their_fixed_order_each_with_a_source() {
        // PW-11.1, PW-11.3
        let ids: Vec<&str> = authenticators().iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids, ["ente-auth", "2fas", "aegis", "proton-authenticator"]);
        for a in authenticators() {
            assert!(is_day(&a.checked), "{}", a.id);
            assert!(!a.sources.is_empty(), "{}", a.id);
            sound_links(&a.id, &a.sources);
        }
    }

    #[test]
    fn every_manager_and_one_i_already_use_has_a_setup_guide() {
        // PW-03.4, PW-04.1
        for id in managers().iter().map(|m| m.id.as_str()).chain(["own"]) {
            let guide = setup_guide(id).unwrap_or_else(|| panic!("no setup-{id}"));
            assert!(is_day(&guide.checked), "{id}");
            assert!(!guide.sources.is_empty(), "{id}");
            sound_links(&guide.id, &guide.sources);
            for section in &guide.sections {
                assert!(
                    section.text.is_some() != !section.steps.is_empty(),
                    "{id}: {} needs text or steps, not both",
                    section.heading
                );
                sound_links(&guide.id, &section.links);
            }
        }
    }

    #[test]
    fn guide_ids_are_their_file_names_and_unique() {
        for ((file, _), guide) in GUIDE_FILES.iter().zip(guides()) {
            assert_eq!(format!("{}.toml", guide.id), *file);
        }
    }

    #[test]
    fn each_setup_guide_says_the_main_password_is_not_kept() {
        // PW-04.3
        for id in ["bitwarden", "keepassxc", "proton-pass", "own"] {
            let text: String = setup_guide(id)
                .unwrap()
                .sections
                .iter()
                .flat_map(|s| s.text.iter().chain(&s.steps))
                .cloned()
                .collect::<Vec<_>>()
                .join(" ");
            assert!(text.contains("main password"), "{id}");
        }
        // PW-04.2: KeePassXC's says where the file is and that backing it up is yours.
        let keepass: String = setup_guide("keepassxc")
            .unwrap()
            .sections
            .iter()
            .flat_map(|s| s.text.iter().chain(&s.steps))
            .cloned()
            .collect::<Vec<_>>()
            .join(" ");
        let keepass = keepass.to_lowercase();
        assert!(
            keepass.contains("backing it up is yours")
                || keepass.contains("backing up the file is yours"),
            "{keepass}"
        );
        assert!(keepass.contains("save the file where"));
    }
}
