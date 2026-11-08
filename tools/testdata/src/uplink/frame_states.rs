//! Journey points the design frames show, added for chunk 35e (2026-11-09).
//! Each is the spec's row of the same name, built on a state that already
//! exists, so a screen's Reach can land on its frame's state.

use freeorbit_core::{Core, CoreError};
use freeorbit_plugin_api::PluginError;
use freeorbit_uplink as gmail;
use gmail::{GuideBody, GuideLink, GuideSection, ItemState, MoveItem, OwnGuide};

use super::guides;
use super::journey_states::small_with_provider;
use super::local;
use super::scenarios::scan_complete;
use crate::scenarios::Scenario;

const UPLINK: &str = freeorbit_uplink::ID;
const NEW_ADDRESS: &str = "mara.lindqvist@newmail.example.net";
/// The provider the app cannot write to, so every write is a file the user imports (move.md rule).
const FILE_PROVIDER: &str = "proton";
/// The added task's name (guides.md rule: plain and invented).
const ADDED_TASK: &str = "Move saved addresses";

pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "gmail-guide-own-updated",
            about: "Netflix holds the user's own Change email guide in three sections, our guide was updated since, and an added task holds two sections.",
            states: &["gmail-guide-own-updated"],
            build: guide_own_updated,
        },
        Scenario {
            name: "gmail-guide-own-note",
            about: "First Harbor Bank has no guide of ours, and the user pasted a note for Change email.",
            states: &["gmail-guide-own-note"],
            build: guide_own_note,
        },
        Scenario {
            name: "gmail-provider-picked",
            about: "The small Takeout is read and Proton Mail is picked, still on Choose a provider. No address yet.",
            states: &["gmail-provider-picked"],
            build: provider_picked,
        },
        Scenario {
            name: "gmail-move-contacts-import-waiting",
            about: "Mail is saved as a file and marked imported at Proton; contacts are saved and waiting for the import; the calendar is not started.",
            states: &["gmail-move-contacts-import-waiting"],
            build: move_contacts_import_waiting,
        },
        Scenario {
            name: "gmail-move-filters-step",
            about: "Mail and contacts are imported and counted, the calendar is skipped, forwarding is on keeping a copy, and the filters and labels step is open.",
            states: &["gmail-move-filters-step"],
            build: move_filters_step,
        },
        Scenario {
            name: "gmail-forwarding-on",
            about: "Proton, forwarding added, confirmed, and recorded on keeping a copy in Gmail. Move is open.",
            states: &[],
            build: forwarding_on,
        },
        Scenario {
            name: "gmail-filters-none",
            about: "Proton, from a tiny Takeout with no filters file, ready to move. Labels still come from the mail.",
            states: &[],
            build: filters_none,
        },
        Scenario {
            name: "gmail-backup-done",
            about: "Proton, the final Takeout backup marked done and Gmail not yet retired. Finish is open on Retire.",
            states: &[],
            build: backup_done,
        },
        Scenario {
            name: "gmail-update-asks-more",
            about: "Uplink was installed when it asked for one network line less. After this update it asks for that line, so it starts off until the user decides.",
            states: &[],
            build: update_asks_more,
        },
        Scenario {
            name: "gmail-overview-import-waiting",
            about: "Move waits on the user's mail import at Proton, and Accounts is in progress with part of the checklist handled.",
            states: &["gmail-overview-import-waiting"],
            build: overview_import_waiting,
        },
    ]
}

fn refused(message: impl Into<String>) -> CoreError {
    PluginError::Other(message.into()).into()
}

fn section(heading: &str, body: GuideBody, links: Vec<GuideLink>) -> GuideSection {
    GuideSection {
        heading: heading.into(),
        body,
        links,
    }
}

/// The user's own guide in three sections, a paragraph, steps, and one with a button (guides.md).
fn own_sections() -> OwnGuide {
    OwnGuide::Sections {
        sections: vec![
            section(
                "Where you change it",
                GuideBody::Paragraph {
                    text: "Account, then Membership. DLPH-OWN-GUIDE-1-S1".into(),
                },
                vec![],
            ),
            section(
                "My steps",
                GuideBody::Steps {
                    steps: vec![
                        "Sign in on the website.".into(),
                        "Open Membership, then Email. DLPH-OWN-GUIDE-1-S2".into(),
                    ],
                },
                vec![],
            ),
            section(
                "If it asks for a code",
                GuideBody::Paragraph {
                    text: "The code goes to the old address. DLPH-OWN-GUIDE-1-S3".into(),
                },
                vec![GuideLink {
                    label: "Membership page".into(),
                    address: "https://help.netflix.test/membership".into(),
                }],
            ),
        ],
        sources: Vec::new(),
    }
}

pub(super) fn guide_own_updated(core: &Core) -> Result<(), CoreError> {
    guides::before_update(core)?;
    let ctx = core.context(UPLINK)?;
    let older =
        gmail::parse_service_files(&[("netflix.toml", super::journey_states::OLDER_NETFLIX)]);
    // Saved against the older guide, so the shipped one now reads as updated.
    gmail::save_guide_with(&ctx, "netflix.com", "change-email", own_sections(), &older)?;
    let catalog = local::with_shipped(&local::catalog());
    let added = gmail::add_task_with(&ctx, "netflix.com", ADDED_TASK, &catalog)?;
    let task = added
        .tabs
        .last()
        .map(|tab| tab.id.clone())
        .ok_or_else(|| refused("the added task has a tab"))?;
    let task_guide = OwnGuide::Sections {
        sections: vec![
            section(
                "Where they are",
                GuideBody::Paragraph {
                    text: "Account, then Saved addresses. DLPH-OWN-GUIDE-2-S1".into(),
                },
                vec![],
            ),
            section(
                "Steps",
                GuideBody::Steps {
                    steps: vec![
                        "Open each one.".into(),
                        "Change it to the new address. DLPH-OWN-GUIDE-2-S2".into(),
                    ],
                },
                vec![],
            ),
        ],
        sources: Vec::new(),
    };
    gmail::save_guide_with(&ctx, "netflix.com", &task, task_guide, &catalog)?;
    core.set_journey_place(UPLINK, "accounts", "checklist")?;
    Ok(())
}

fn guide_own_note(core: &Core) -> Result<(), CoreError> {
    scan_complete(core)?;
    let ctx = core.context(UPLINK)?;
    let note = "Log in at help.first-harbor-bank.test, then Profile. DLPH-OWN-GUIDE-3-NOTE\nChoose Contact | Email.\nEnter the new address and save.\nSee #email on that page if it fails.";
    gmail::save_guide(
        &ctx,
        guides::FIRST_HARBOR,
        "change-email",
        guides::note(note),
    )?;
    Ok(())
}

pub(super) fn provider_picked(core: &Core) -> Result<(), CoreError> {
    super::journey_states::read_profile(core, super::takeout::Profile::Small)?;
    gmail::pick_provider(&core.context(UPLINK)?, FILE_PROVIDER)?;
    core.set_journey_place(UPLINK, "prepare", "provider")?;
    Ok(())
}

/// Save one item's file and run its job, as the user does with Save on its step.
fn save(core: &Core, item: MoveItem, file: &str) -> Result<(), CoreError> {
    let ctx = core.context(UPLINK)?;
    let target = core.data_dir().join(file);
    core.note_save_target(UPLINK, item.target(), &target, item.saves_to_folder())?;
    gmail::move_begin_save(&ctx, item)?;
    gmail::run_move_job(&ctx, item.job(), &mut || false)?;
    Ok(())
}

fn move_contacts_import_waiting(core: &Core) -> Result<(), CoreError> {
    small_with_provider(core, FILE_PROVIDER, NEW_ADDRESS)?;
    save(core, MoveItem::Mail, "mail.mbox")?;
    gmail::move_mark(&core.context(UPLINK)?, MoveItem::Mail, ItemState::Imported)?;
    save(core, MoveItem::Contacts, "contacts")?;
    core.set_journey_place(UPLINK, "move", "contacts")?;
    Ok(())
}

fn move_filters_step(core: &Core) -> Result<(), CoreError> {
    move_contacts_import_waiting(core)?;
    let ctx = core.context(UPLINK)?;
    gmail::move_mark(&ctx, MoveItem::Contacts, ItemState::Imported)?;
    gmail::move_mark(&ctx, MoveItem::Calendar, ItemState::Skipped)?;
    // The user types what the provider shows; here it matches (GM-10).
    let state = gmail::move_state(&ctx, &[])?;
    gmail::move_set_count(&ctx, MoveItem::Mail, Some(state.mail.saved))?;
    gmail::move_set_count(&ctx, MoveItem::Contacts, Some(state.contacts_item.saved))?;
    for step in [
        gmail::ForwardStep::Added,
        gmail::ForwardStep::Confirmed,
        gmail::ForwardStep::OnKeepingCopy,
    ] {
        gmail::forward_step(&ctx, step)?;
    }
    core.set_journey_place(UPLINK, "move", "filters")?;
    Ok(())
}

/// Forwarding on in Gmail, keeping a copy there (GM-11).
fn forwarding_on(core: &Core) -> Result<(), CoreError> {
    super::scenarios::gmail_move_ready(core)?;
    let ctx = core.context(UPLINK)?;
    for step in [
        gmail::ForwardStep::Added,
        gmail::ForwardStep::Confirmed,
        gmail::ForwardStep::OnKeepingCopy,
    ] {
        gmail::forward_step(&ctx, step)?;
    }
    Ok(())
}

/// A Takeout with no filters file, so Filters and labels sends the user to Gmail's settings (GM-12).
fn filters_none(core: &Core) -> Result<(), CoreError> {
    super::scenarios::gmail_prepare_started(core)?;
    let path = core.data_dir().join("Takeout-no-filters.zip");
    let mut built = super::takeout::build(super::takeout::Profile::Tiny, crate::DEFAULT_SEED);
    built
        .files
        .retain(|(name, _)| name != super::takeout::FILTERS);
    super::takeout::write_zip(&built, &path)
        .map_err(|err| CoreError::Io(std::io::Error::other(err)))?;
    core.note_file(UPLINK, gmail::FILE_KEY, &path)?;
    let ctx = core.context(UPLINK)?;
    gmail::read_takeout(&ctx, &mut || false)?;
    gmail::pick_provider(&ctx, "proton")?;
    if let Some(message) = gmail::use_address(&ctx, "you@proton.example.net")?.refused {
        return Err(refused(message));
    }
    core.set_journey_place(UPLINK, "move", "")?;
    Ok(())
}

/// The backup done and Gmail not yet retired, so Retire offers dormant or delete (GM-22, GM-23).
fn backup_done(core: &Core) -> Result<(), CoreError> {
    super::scenarios::gmail_retire_ready(core)?;
    gmail::set_backup(&core.context(UPLINK)?, gmail::BackupState::Done)?;
    core.set_journey_place(UPLINK, "finish", "retire")?;
    Ok(())
}

/// Uplink as an older version: the same plugin, asking for its last network line less.
struct OlderUplink {
    inner: gmail::Uplink,
    manifest: freeorbit_plugin_api::Manifest,
}

impl freeorbit_plugin_api::Plugin for OlderUplink {
    fn manifest(&self) -> &freeorbit_plugin_api::Manifest {
        &self.manifest
    }

    fn migrations(&self) -> &'static [freeorbit_plugin_api::Migration] {
        self.inner.migrations()
    }
}

/// Installed through the older version, so this one shows its new line in the catalog (APP-05).
fn update_asks_more(core: &Core) -> Result<(), CoreError> {
    core.accept_privacy()?;
    let inner = gmail::Uplink::new();
    let mut manifest = freeorbit_plugin_api::Plugin::manifest(&inner).clone();
    manifest
        .hosts
        .pop()
        .ok_or_else(|| refused("Uplink asks for a network line"))?;
    let older: std::sync::Arc<dyn freeorbit_plugin_api::Plugin> =
        std::sync::Arc::new(OlderUplink { inner, manifest });
    let then = Core::open(
        core.data_dir(),
        vec![older],
        std::sync::Arc::new(freeorbit_core::MemorySecrets::default()),
    )?;
    then.install(UPLINK, &[])?;
    Ok(())
}

fn overview_import_waiting(core: &Core) -> Result<(), CoreError> {
    small_with_provider(core, FILE_PROVIDER, NEW_ADDRESS)?;
    save(core, MoveItem::Mail, "mail.mbox")?;
    let ctx = core.context(UPLINK)?;
    gmail::read_scan(&ctx, &mut || false)?;
    // Six handled, the rest to do (core.md): 3 done, 1 skipped, 1 unsubscribe, 1 delete account.
    let status = gmail::scan_status(&ctx, None)?;
    let marks = [
        "done",
        "done",
        "done",
        "skipped",
        "unsubscribe",
        "delete-account",
    ];
    for (row, mark) in status.services.iter().zip(marks) {
        gmail::set_status(&ctx, &row.organization, mark)?;
    }
    core.set_journey_place(UPLINK, "", "")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build(name: &str) -> (tempfile::TempDir, Core) {
        let dir = tempfile::tempdir().unwrap();
        let core = crate::open(dir.path()).unwrap();
        let scenario = all().into_iter().find(|s| s.name == name).unwrap();
        (scenario.build)(&core).unwrap_or_else(|err| panic!("{name}: {err}"));
        (dir, core)
    }

    #[test]
    fn every_frame_state_builds() {
        for scenario in all() {
            build(scenario.name);
        }
    }

    #[test]
    fn the_update_holds_uplink_off_until_its_new_line_is_accepted() {
        let (dir, core) = build("gmail-update-asks-more");
        drop(core);
        let core = crate::open(dir.path()).unwrap();
        let plugins = core.plugins().unwrap();
        let uplink = plugins.iter().find(|p| p.manifest.id == UPLINK).unwrap();
        assert!(uplink.installed && !uplink.enabled);
        assert_eq!(uplink.new_lines.len(), 1);
    }

    #[test]
    fn the_filters_step_has_forwarding_on_and_the_calendar_skipped() {
        let (_dir, core) = build("gmail-move-filters-step");
        let state = gmail::move_state(&core.context(UPLINK).unwrap(), &[]).unwrap();
        assert_eq!(state.calendar.state, ItemState::Skipped);
        assert!(state.check_done);
        assert!(state.forward.turned_on);
    }

    #[test]
    fn the_overview_state_has_six_of_its_services_handled() {
        let (_dir, core) = build("gmail-overview-import-waiting");
        let services = gmail::scan_status(&core.context(UPLINK).unwrap(), None)
            .unwrap()
            .services;
        let handled = services
            .iter()
            .filter(|row| row.status != gmail::ServiceStatus::Todo)
            .count();
        assert_eq!(handled, 6);
    }
}
