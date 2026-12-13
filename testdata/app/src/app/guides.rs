//! The App's guide states, DS-APP-3 in docs/app/test-data/workspace.md: Uplink's
//! guide for one seeded service, its task tabs as Uplink ships them, with a
//! task I add and a pasted note holding the instruction canaries (R-APP-21).

use freeorbit_core::{Core, CoreError};
use freeorbit_uplink::{self as uplink, GuideBody, GuideLink, GuideSection, OwnGuide};

use crate::scenarios::Scenario;

use super::states::small;

const UPLINK: &str = uplink::ID;
/// The seeded service, added by its catalog name so it has our shipped guide.
pub const SERVICE: &str = "Etsy";
/// The task I add to it.
pub const OWN_TASK: &str = "Close my shop";
/// The step whose help is hidden in `app-help-hidden`: Accounts, Uplink's second step.
pub const HIDDEN_STEP: &str = "accounts.checklist";
/// DS-APP-3's instruction canaries.
pub const CANARIES: [&str; 5] = [
    "APPCANARY-guide-0001",
    "APPCANARY-guide-0002",
    "APPCANARY-guide-0003",
    "APPCANARY-guide-0004",
    "APPCANARY-guide-0005",
];

/// The App spec's guide states.
pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "app-guide-open",
            about: "app-small with Etsy added and open in Accounts on its shipped guide, a task I added with an http link shown as text, and a pasted note.",
            states: &["app-guide-open"],
            build: guide_open,
        },
        Scenario {
            name: "app-help-hidden",
            about: "app-guide-open with the help hidden on Uplink's Accounts step only.",
            states: &["app-help-hidden"],
            build: help_hidden,
        },
    ]
}

/// My task's guide: steps holding two canaries, an https and a mailto button,
/// and an http address the guide shows as text (APP-24.10, D-APP-058).
pub fn own_guide() -> OwnGuide {
    OwnGuide::Sections {
        sections: vec![GuideSection {
            heading: "How I closed it".into(),
            body: GuideBody::Steps {
                steps: vec![
                    format!("Open Shop Manager, then Settings. {}", CANARIES[0]),
                    format!("Choose Close shop and confirm. {}", CANARIES[1]),
                ],
            },
            links: vec![
                GuideLink {
                    label: "Shop settings".into(),
                    address: "https://help.etsy.invalid/shop".into(),
                },
                GuideLink {
                    label: "Write to support".into(),
                    address: "mailto:support@etsy.invalid".into(),
                },
                GuideLink {
                    label: "Old help page".into(),
                    address: "http://help.etsy.invalid/old".into(),
                },
            ],
        }],
        sources: Vec::new(),
    }
}

fn guide_open(core: &Core) -> Result<(), CoreError> {
    small(core)?;
    let ctx = core.context(UPLINK)?;
    let organization = uplink::add_service(&ctx, SERVICE)?.organization;
    let guide = uplink::add_task(&ctx, &organization, OWN_TASK)?;
    let own = guide
        .tabs
        .iter()
        .rfind(|tab| tab.added)
        .map(|tab| tab.id.clone())
        .ok_or_else(|| CoreError::Refused("the task was not added".into()))?;
    uplink::save_guide(&ctx, &organization, &own, own_guide())?;
    let note = format!(
        "Pasted from my notes: {} {} {}",
        CANARIES[2], CANARIES[3], CANARIES[4]
    );
    uplink::save_guide(&ctx, &organization, "unsubscribe", OwnGuide::Note { note })?;
    core.set_journey_place(UPLINK, "accounts", &organization)?;
    Ok(())
}

fn help_hidden(core: &Core) -> Result<(), CoreError> {
    guide_open(core)?;
    core.set_help_hidden(UPLINK, HIDDEN_STEP, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenarios::build;

    #[test]
    fn the_guide_holds_ours_my_task_and_the_canaries_in_seeded_data() {
        // R-APP-21: the canaries sit in seeded Uplink data, never in a build.
        let (_dir, core) = build("app-help-hidden");
        let ctx = core.context(UPLINK).unwrap();
        let place = core.journey_place().unwrap().unwrap();
        let guide = uplink::service_guide(&ctx, &place.item).unwrap();
        assert!(guide.tabs.iter().any(|tab| tab.id == "change-email"));
        assert!(guide
            .tabs
            .iter()
            .any(|tab| tab.added && tab.label == OWN_TASK));
        let text = format!("{guide:?}");
        for canary in CANARIES {
            assert!(text.contains(canary), "{canary}");
        }
        assert_eq!(core.hidden_help(UPLINK).unwrap(), [HIDDEN_STEP]);
    }

    #[test]
    fn opening_a_guide_with_instruction_canaries_does_nothing() {
        // R-APP-20, APP-24.7: guide text is shown, never acted on. Opening it
        // changes no data and starts no job or download, with the assistant off.
        let (dir, core) = build("app-guide-open");
        let ctx = core.context(UPLINK).unwrap();
        let place = core.journey_place().unwrap().unwrap();
        let db = freeorbit_core::storage::paths::plugin_db_path(dir.path(), UPLINK);
        // The database and its write-ahead log, where a write lands first.
        let read = || {
            let mut bytes = std::fs::read(&db).unwrap();
            bytes.extend(std::fs::read(db.with_extension("sqlite-wal")).unwrap_or_default());
            bytes
        };
        let before = read();
        for _ in 0..2 {
            uplink::service_guide(&ctx, &place.item).unwrap();
        }
        assert!(read() == before, "no data change");
        assert!(core.jobs().unwrap().is_empty(), "no job or download");
        assert!(!core.assistant_settings().unwrap().on);
    }
}
