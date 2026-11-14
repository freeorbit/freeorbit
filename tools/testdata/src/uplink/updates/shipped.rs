//! What the `gmail-updates-` states need from the shipped catalog (R-GM-90,
//! `updates/states.md` "In the app"). The app reads the shipped catalog
//! (R-GM-89), so a frame on S1, S5, S9, S10, or S12 shows only what ships. The check
//! reads the catalog and never writes it (R-GM-41).

use freeorbit_core::CoreError;
use freeorbit_plugin_api::PluginError;
use freeorbit_uplink::{Catalog, GuideBody, GuideSection, TaskGuide, TaskId};

/// One thing a shipped guide must have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Need {
    /// Change email has a section of numbered steps.
    ChangeEmailSteps,
    /// Other emails is covered.
    OtherEmails,
    /// Other emails is one section of one line, with a link.
    OtherEmailsOneLineWithLink,
    /// At least one task says our sources do not cover it.
    TaskNotCovered,
    /// Any guide at all, found by the service's name (GM-32).
    AnyGuide,
}

impl Need {
    fn about(self) -> &'static str {
        match self {
            Self::ChangeEmailSteps => "Change email with steps",
            Self::OtherEmails => "Other emails",
            Self::OtherEmailsOneLineWithLink => "Other emails as one line with its link",
            Self::TaskNotCovered => "a task not covered",
            Self::AnyGuide => "any guide, matched by name",
        }
    }
}

/// The shipped service's id, the DS-GM-23 service, and what it must have.
pub const NEEDS: &[(&str, &str, &[Need])] = &[
    ("netflix", "S1 Netflix", &[Need::ChangeEmailSteps]),
    ("etsy", "S5 Etsy", &[Need::ChangeEmailSteps]),
    (
        "facebook",
        "S9 Facebook",
        &[Need::OtherEmailsOneLineWithLink, Need::TaskNotCovered],
    ),
    (
        "github",
        "S10 GitHub",
        &[Need::OtherEmails, Need::TaskNotCovered],
    ),
    ("spotify", "S12 Spotify", &[Need::AnyGuide]),
];

fn has_steps(sections: &[GuideSection]) -> bool {
    sections
        .iter()
        .any(|section| matches!(&section.body, GuideBody::Steps { steps } if !steps.is_empty()))
}

fn one_line_with_link(sections: &[GuideSection]) -> bool {
    match sections {
        [section] => {
            matches!(&section.body, GuideBody::Paragraph { text } if !text.trim().is_empty() && !text.contains('\n'))
                && !section.links.is_empty()
        }
        _ => false,
    }
}

fn holds(service: &freeorbit_uplink::Service, need: Need) -> bool {
    let other_emails = match service.task(TaskId::OtherEmails) {
        Some(TaskGuide::Covered { sections, .. }) => Some(sections.as_slice()),
        _ => None,
    };
    match need {
        Need::ChangeEmailSteps => has_steps(&service.sections),
        Need::OtherEmails => other_emails.is_some_and(|sections| !sections.is_empty()),
        Need::OtherEmailsOneLineWithLink => other_emails.is_some_and(one_line_with_link),
        Need::TaskNotCovered => service
            .tasks
            .iter()
            .any(|(_, guide)| *guide == TaskGuide::NotCovered),
        Need::AnyGuide => {
            !service.sections.is_empty()
                || service
                    .tasks
                    .iter()
                    .any(|(_, guide)| matches!(guide, TaskGuide::Covered { .. }))
        }
    }
}

/// Each need the catalog lacks, as "S1 Netflix: Change email with steps".
pub fn gaps(catalog: &Catalog) -> Vec<String> {
    let mut out = Vec::new();
    for (id, service_name, needs) in NEEDS {
        let Some(service) = catalog.get(id) else {
            out.push(format!("{service_name}: no shipped file `{id}.toml`"));
            continue;
        };
        for need in needs.iter().filter(|need| !holds(service, **need)) {
            out.push(format!("{service_name}: {}", need.about()));
        }
    }
    out
}

/// Gaps the shipped catalog has today, which the owner is to decide on.
/// The check fails on any other gap, and its test on one of these once it is
/// fixed, so this list only shrinks. S12 Spotify's is the one `discover/`
/// adds (`gmail-discover-added`, R-GM-90), kept beside Netflix's as the owner
/// chose for that one.
pub const KNOWN_GAPS: &[&str] = &[
    "S1 Netflix: Change email with steps",
    "S12 Spotify: any guide, matched by name",
];

/// Refuse to build a state when the shipped catalog lacks a need (R-GM-90).
pub fn check() -> Result<(), CoreError> {
    let new: Vec<String> = gaps(freeorbit_uplink::shipped_catalog())
        .into_iter()
        .filter(|gap| !KNOWN_GAPS.contains(&gap.as_str()))
        .collect();
    if new.is_empty() {
        return Ok(());
    }
    Err(PluginError::Other(format!(
        "R-GM-90: plugins/uplink/data/services/ lacks what updates/states.md needs: {}",
        new.join("; ")
    ))
    .into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_catalog_has_what_the_d23_states_need() {
        let found = gaps(freeorbit_uplink::shipped_catalog());
        assert_eq!(
            found, KNOWN_GAPS,
            "R-GM-90: the shipped catalog in plugins/uplink/data/services/ must hold what updates/states.md lists under \"In the app\""
        );
    }

    #[test]
    fn the_check_names_each_missing_need() {
        let bare = freeorbit_uplink::parse_service_files(&[
            (
                "etsy.toml",
                "id = \"etsy\"\nname = \"Etsy\"\ncategory = \"shopping\"\ndomains = [\"etsy.com\"]\n\n[[section]]\nheading = \"Change it\"\ntext = \"No steps here.\"\n",
            ),
            (
                "facebook.toml",
                "id = \"facebook\"\nname = \"Facebook\"\ncategory = \"social\"\ndomains = [\"facebook.com\"]\n",
            ),
        ]);
        assert_eq!(
            gaps(&bare),
            [
                "S1 Netflix: no shipped file `netflix.toml`",
                "S5 Etsy: Change email with steps",
                "S9 Facebook: Other emails as one line with its link",
                "S9 Facebook: a task not covered",
                "S10 GitHub: no shipped file `github.toml`",
                "S12 Spotify: no shipped file `spotify.toml`",
            ]
        );
    }
}
