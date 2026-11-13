//! Journey points that need no mail server. Each is one scripted set of plugin
//! calls on top of a state in `scenarios.rs`. The app shows the shipped
//! provider list and catalog, and keeps its conversations in memory, so a
//! state that rests on either says what the app cannot show.

use freeorbit_core::{Core, CoreError};
use freeorbit_plugin_api::PluginError;
use freeorbit_uplink as gmail;

use super::scenarios::{
    gmail_checklist_mixed, gmail_provider_chosen, gmail_scan_not_started, gmail_service_just_added,
    note_archive, scan_complete,
};
use super::takeout::Profile;
use crate::scenarios::Scenario;

const UPLINK: &str = freeorbit_uplink::ID;
const NEW_ADDRESS: &str = "you@proton.example.net";
/// Messages in the tiny archive, all saved to the mail file.
const TINY_MESSAGES: u64 = 25;

pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "gmail-assessed",
            about: "The small Takeout is read and the size of the job is shown. The user has not gone on.",
            states: &["gmail-assessed"],
            build: assessed,
        },
        Scenario {
            name: "gmail-stopped-after-assess",
            about: "From gmail-assessed, the user stopped and asked for the plugin's copy to be forgotten.",
            states: &["gmail-stopped-after-assess"],
            build: stopped_after_assess,
        },
        Scenario {
            name: "gmail-provider-snapshot-grew",
            about: "As gmail-provider-chosen. The app always shows the shipped list, so the D12 Grows snapshot is exercised only by this state's test.",
            states: &["gmail-provider-snapshot-grew"],
            build: gmail_provider_chosen,
        },
        Scenario {
            name: "gmail-provider-empty-account",
            about: "An account with no mail is read, and Prepare is open with no provider picked.",
            states: &["gmail-provider-empty-account"],
            build: empty_account,
        },
        Scenario {
            name: "gmail-move-paused",
            about: "Saving the mail file for Proton is paused partway, with a Resume that works. The IMAP copy needs a sign-in, which scenarios do not keep.",
            states: &["gmail-move-paused"],
            build: move_paused,
        },
        Scenario {
            name: "gmail-move-mismatch",
            about: "Proton's import is marked done and the typed count is one short, so the check shows a difference that is not yet accepted.",
            states: &["gmail-move-mismatch"],
            build: move_mismatch,
        },
        Scenario {
            name: "gmail-forwarding-pending",
            about: "The forwarding address is added and its confirmation is waiting. Keeping a copy is at its default.",
            states: &["gmail-forwarding-pending"],
            build: forwarding_pending,
        },
        Scenario {
            name: "gmail-filters-reviewed",
            about: "Filters and labels are listed, with every other one marked.",
            states: &["gmail-filters-reviewed"],
            build: filters_reviewed,
        },
        Scenario {
            name: "gmail-scan-partial",
            about: "The small Takeout's scan is paused halfway, and the services found so far are kept.",
            states: &["gmail-scan-partial"],
            build: scan_partial,
        },
        Scenario {
            name: "gmail-notify-ready",
            about: "The D10 checklist, Fastmail picked with the GreenMail user as the new address, and contacts imported. Tell your contacts is open with no one ticked. Sending needs GreenMail and a sign-in.",
            states: &["gmail-notify-ready"],
            build: notify_ready,
        },
        Scenario {
            name: "gmail-notify-guided",
            about: "Proton picked, 12 people ticked, and the message edited. The user has not said they told anyone.",
            states: &["gmail-notify-guided"],
            build: notify_guided,
        },
        Scenario {
            name: "gmail-empty-account",
            about: "An account with no mail is read, and the size of the job is shown.",
            states: &["gmail-empty-account"],
            build: empty_account,
        },
        Scenario {
            name: "gmail-scan-paused-early",
            about: "The enumerated scan is paused after message 4. Netflix and Amazon are kept.",
            states: &["gmail-scan-paused-early"],
            build: scan_paused_early,
        },
        Scenario {
            name: "gmail-scan-paused-mid",
            about: "The enumerated scan is paused after message 6. Bright Loom is kept as well.",
            states: &["gmail-scan-paused-mid"],
            build: scan_paused_mid,
        },
        Scenario {
            name: "gmail-scan-help-hidden",
            about: "As gmail-scan-complete, with the checklist's and the scan's help hidden.",
            states: &["gmail-scan-help-hidden"],
            build: scan_help_hidden,
        },
        Scenario {
            name: "gmail-scan-empty",
            about: "An account with no mail is scanned, and no service is found.",
            states: &["gmail-scan-empty"],
            build: scan_empty,
        },
        Scenario {
            name: "gmail-service-added-edited",
            about: "From gmail-service-just-added, Lumen Ferry moved to Shopping, is skipped, and has one own section.",
            states: &["gmail-service-added-edited"],
            build: service_added_edited,
        },
        Scenario {
            name: "gmail-service-added-removed",
            about: "From gmail-service-added-edited, Lumen Ferry is removed. The 20 scanned rows are left.",
            states: &["gmail-service-added-removed"],
            build: service_added_removed,
        },
    ]
}

fn refused(message: impl Into<String>) -> CoreError {
    PluginError::Other(message.into()).into()
}

pub(super) fn read_profile(core: &Core, profile: Profile) -> Result<(), CoreError> {
    note_archive(core, profile)?;
    gmail::read_takeout(&core.context(UPLINK)?, &mut || false)?;
    Ok(())
}

/// The small archive read, with this provider picked and an address kept.
pub(super) fn small_with_provider(
    core: &Core,
    provider: &str,
    address: &str,
) -> Result<(), CoreError> {
    read_profile(core, Profile::Small)?;
    let ctx = core.context(UPLINK)?;
    gmail::pick_provider(&ctx, provider)?;
    if let Some(message) = gmail::use_address(&ctx, address)?.refused {
        return Err(refused(message));
    }
    Ok(())
}

fn assessed(core: &Core) -> Result<(), CoreError> {
    read_profile(core, Profile::Small)
}

fn stopped_after_assess(core: &Core) -> Result<(), CoreError> {
    assessed(core)?;
    gmail::clear_takeout(&core.context(UPLINK)?)?;
    Ok(())
}

fn empty_account(core: &Core) -> Result<(), CoreError> {
    read_profile(core, Profile::Empty)
}

fn move_ready(core: &Core) -> Result<gmail::MoveState, CoreError> {
    super::scenarios::gmail_move_ready(core)?;
    Ok(gmail::move_state(&core.context(UPLINK)?, &[])?)
}

fn move_paused(core: &Core) -> Result<(), CoreError> {
    move_ready(core)?;
    let ctx = core.context(UPLINK)?;
    let item = gmail::MoveItem::Mail;
    let target = core.data_dir().join("mail.mbox");
    core.note_save_target(UPLINK, item.target(), &target, item.saves_to_folder())?;
    gmail::move_begin_save(&ctx, item)?;
    let mut calls = 0;
    gmail::run_move_job(&ctx, item.job(), &mut || {
        calls += 1;
        calls > 1
    })?;
    core.add_paused_job(UPLINK, item.job(), "Saving your mail", gmail::MOVE_JOB_PART)
}

fn move_mismatch(core: &Core) -> Result<(), CoreError> {
    move_ready(core)?;
    let ctx = core.context(UPLINK)?;
    let item = gmail::MoveItem::Mail;
    let target = core.data_dir().join("mail.mbox");
    core.note_save_target(UPLINK, item.target(), &target, item.saves_to_folder())?;
    gmail::move_begin_save(&ctx, item)?;
    gmail::run_move_job(&ctx, item.job(), &mut || false)?;
    gmail::move_mark(&ctx, item, gmail::ItemState::Imported)?;
    gmail::move_set_count(&ctx, item, Some(TINY_MESSAGES - 1))?;
    Ok(())
}

fn forwarding_pending(core: &Core) -> Result<(), CoreError> {
    move_ready(core)?;
    gmail::forward_step(&core.context(UPLINK)?, gmail::ForwardStep::Added)?;
    Ok(())
}

fn filters_reviewed(core: &Core) -> Result<(), CoreError> {
    let review = move_ready(core)?.review;
    let ctx = core.context(UPLINK)?;
    for row in review.filters.iter().step_by(2) {
        gmail::review_mark(&ctx, "filter", &row.key, Some(gmail::Mark::Recreate))?;
    }
    for row in review.labels.iter().step_by(2) {
        gmail::review_mark(&ctx, "label", &row.key, Some(gmail::Mark::Ignore))?;
    }
    Ok(())
}

/// Run the scan, pausing once `limit` messages are read.
fn scan_until(core: &Core, limit: u64) -> Result<(), CoreError> {
    let mut calls = 0;
    gmail::read_scan(&core.context(UPLINK)?, &mut || {
        calls += 1;
        calls > limit + 1
    })?;
    core.add_paused_job(
        UPLINK,
        gmail::SCAN_JOB_KIND,
        gmail::SCAN_JOB_TITLE,
        gmail::SCAN_JOB_PART,
    )?;
    core.set_journey_place(UPLINK, "accounts", "scan")?;
    Ok(())
}

fn scan_partial(core: &Core) -> Result<(), CoreError> {
    read_profile(core, Profile::Small)?;
    let messages = gmail::takeout_summary(&core.context(UPLINK)?)?
        .ok_or_else(|| refused("the small archive has a summary"))?
        .messages;
    scan_until(core, messages / 2)
}

pub(super) fn notify_ready(core: &Core) -> Result<(), CoreError> {
    gmail_checklist_mixed(core)?;
    let ctx = core.context(UPLINK)?;
    gmail::pick_provider(&ctx, "fastmail")?;
    if let Some(message) = gmail::use_address(&ctx, crate::greenmail::USER)?.refused {
        return Err(refused(message));
    }
    let item = gmail::MoveItem::Contacts;
    let target = core.data_dir().join("contacts");
    core.note_save_target(UPLINK, item.target(), &target, item.saves_to_folder())?;
    gmail::move_begin_save(&ctx, item)?;
    gmail::run_move_job(&ctx, item.job(), &mut || false)?;
    gmail::move_mark(&ctx, item, gmail::ItemState::Imported)?;
    core.set_journey_place(UPLINK, "accounts", "contacts")?;
    Ok(())
}

fn notify_guided(core: &Core) -> Result<(), CoreError> {
    small_with_provider(core, "proton", NEW_ADDRESS)?;
    tick_people(core, 0, 12)?;
    gmail::tell_set_message(
        &core.context(UPLINK)?,
        "My new address",
        "I have moved. Please use my new address from now on.",
    )?;
    core.set_journey_place(UPLINK, "accounts", "contacts")?;
    Ok(())
}

/// Tick `count` people with an email, after skipping the first `skip`.
pub(super) fn tick_people(core: &Core, skip: usize, count: usize) -> Result<(), CoreError> {
    let ctx = core.context(UPLINK)?;
    let emails: Vec<String> = gmail::tell_state(&ctx, &[])?
        .people
        .into_iter()
        .filter_map(|person| person.email)
        .skip(skip)
        .take(count)
        .collect();
    gmail::tell_pick(&ctx, &emails, true)?;
    Ok(())
}

fn scan_paused_early(core: &Core) -> Result<(), CoreError> {
    gmail_scan_not_started(core)?;
    scan_until(core, 4)
}

fn scan_paused_mid(core: &Core) -> Result<(), CoreError> {
    gmail_scan_not_started(core)?;
    scan_until(core, 6)
}

fn scan_help_hidden(core: &Core) -> Result<(), CoreError> {
    scan_complete(core)?;
    core.set_help_hidden(UPLINK, "accounts.checklist", true)?;
    core.set_help_hidden(UPLINK, "accounts.scan", true)
}

fn scan_empty(core: &Core) -> Result<(), CoreError> {
    read_profile(core, Profile::Empty)?;
    gmail::read_scan(&core.context(UPLINK)?, &mut || false)?;
    core.set_journey_place(UPLINK, "accounts", "scan")?;
    Ok(())
}

fn added_organization(core: &Core) -> Result<String, CoreError> {
    gmail::scan_status(&core.context(UPLINK)?, None)?
        .services
        .into_iter()
        .find(|row| row.added)
        .map(|row| row.organization)
        .ok_or_else(|| refused("the state has an added service"))
}

fn service_added_edited(core: &Core) -> Result<(), CoreError> {
    gmail_service_just_added(core)?;
    let lumen = added_organization(core)?;
    let ctx = core.context(UPLINK)?;
    gmail::set_category(&ctx, &lumen, "shopping")?;
    gmail::set_status(&ctx, &lumen, "skipped")?;
    gmail::save_guide(
        &ctx,
        &lumen,
        "change-email",
        gmail::OwnGuide::Note {
            note: "DLPH-OWN-GUIDE-4".into(),
        },
    )?;
    Ok(())
}

fn service_added_removed(core: &Core) -> Result<(), CoreError> {
    service_added_edited(core)?;
    let lumen = added_organization(core)?;
    gmail::remove_service(&core.context(UPLINK)?, &lumen)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenarios::build;
    use gmail::{ScanPhase, ServiceStatus};

    fn services(core: &Core) -> Vec<gmail::FoundService> {
        gmail::scan_status(&core.context(UPLINK).unwrap(), None)
            .unwrap()
            .services
    }

    #[test]
    fn every_state_builds() {
        for scenario in all() {
            build(scenario.name);
        }
    }

    #[test]
    fn the_empty_account_reads_and_scans_to_nothing() {
        let (_dir, core) = build("gmail-empty-account");
        let summary = gmail::takeout_summary(&core.context(UPLINK).unwrap());
        assert_eq!(summary.unwrap().unwrap().messages, 0);
        let (_dir, core) = build("gmail-scan-empty");
        assert!(services(&core).is_empty());
    }

    #[test]
    fn stopping_after_the_size_of_the_job_forgets_the_summary() {
        let (_dir, core) = build("gmail-stopped-after-assess");
        let ctx = core.context(UPLINK).unwrap();
        assert!(gmail::takeout_summary(&ctx).unwrap().is_none());
    }

    #[test]
    fn a_pick_stays_when_the_provider_list_grows() {
        let (_dir, core) = build("gmail-provider-snapshot-grew");
        let ctx = core.context(UPLINK).unwrap();
        let base = crate::uplink::providers::base();
        gmail::pick_provider_with(&ctx, "harbor-post", &base).unwrap();
        let grows = crate::uplink::providers::grows();
        let choice = gmail::provider_choice_with(&ctx, &grows).unwrap();
        assert_eq!(choice.providers.len(), 7);
        assert_eq!(choice.picked_id.as_deref(), Some("harbor-post"));
    }

    #[test]
    fn the_paused_save_is_a_paused_job() {
        let (_dir, core) = build("gmail-move-paused");
        let jobs = core.jobs().unwrap();
        let state = gmail::move_state(&core.context(UPLINK).unwrap(), &jobs).unwrap();
        assert_eq!(state.mail.state, gmail::ItemState::Paused);
    }

    #[test]
    fn the_mismatch_waits_to_be_accepted() {
        let (_dir, core) = build("gmail-move-mismatch");
        let state = gmail::move_state(&core.context(UPLINK).unwrap(), &[]).unwrap();
        assert_eq!(state.check[0].result, gmail::CheckResult::Differs);
    }

    #[test]
    fn half_the_filters_and_labels_are_marked() {
        let (_dir, core) = build("gmail-filters-reviewed");
        let state = gmail::move_state(&core.context(UPLINK).unwrap(), &[]).unwrap();
        let marked = |rows: &[gmail::ReviewRow]| rows.iter().filter(|r| r.mark.is_some()).count();
        assert_eq!(
            marked(&state.review.filters),
            state.review.filters.len().div_ceil(2)
        );
        assert_eq!(
            marked(&state.review.labels),
            state.review.labels.len().div_ceil(2)
        );
    }

    #[test]
    fn paused_scans_keep_what_they_found() {
        let (_dir, core) = build("gmail-scan-paused-early");
        let found = |core: &Core| {
            services(core)
                .into_iter()
                .map(|row| row.organization)
                .collect::<Vec<_>>()
        };
        let early = found(&core);
        assert!(early.contains(&"netflix.com".to_owned()), "{early:?}");
        assert!(early.contains(&"amazon.com".to_owned()), "{early:?}");
        assert!(!early.contains(&"bright-loom.test".to_owned()), "{early:?}");
        let (_dir, core) = build("gmail-scan-paused-mid");
        assert!(found(&core).contains(&"bright-loom.test".to_owned()));
        let ctx = core.context(UPLINK).unwrap();
        let status = gmail::scan_status(&ctx, None).unwrap();
        assert_ne!(status.phase, ScanPhase::Done);
        let (_dir, core) = build("gmail-scan-partial");
        assert!(!services(&core).is_empty());
    }

    #[test]
    fn hidden_help_stays_hidden() {
        let (_dir, core) = build("gmail-scan-help-hidden");
        assert!(core
            .hidden_help(UPLINK)
            .unwrap()
            .contains(&"accounts.checklist".to_owned()));
    }

    #[test]
    fn the_ready_notice_has_contacts_and_no_one_ticked() {
        let (_dir, core) = build("gmail-notify-ready");
        let ctx = core.context(UPLINK).unwrap();
        let tell = gmail::tell_state(&ctx, &[]).unwrap();
        assert!(tell.people.iter().any(|person| person.email.is_some()));
        assert!(gmail::tell_to_send(&tell).is_empty());
        assert!(tell.people.iter().all(|person| person.outcome.is_none()));
    }

    #[test]
    fn the_guided_notice_has_twelve_people_and_no_record() {
        let (_dir, core) = build("gmail-notify-guided");
        let tell = gmail::tell_state(&core.context(UPLINK).unwrap(), &[]).unwrap();
        assert_eq!(gmail::tell_to_send(&tell).len(), 12);
        assert!(tell.people.iter().all(|person| person.outcome.is_none()));
    }

    #[test]
    fn an_edited_added_service_keeps_its_changes_and_removal_clears_them() {
        let (_dir, core) = build("gmail-service-added-edited");
        let rows = services(&core);
        let lumen = rows.iter().find(|row| row.added).unwrap();
        assert_eq!(lumen.category_id, "shopping");
        assert_eq!(lumen.status, ServiceStatus::Skipped);
        let (_dir, core) = build("gmail-service-added-removed");
        assert_eq!(services(&core).len(), 20);
    }

    #[test]
    fn each_rows_tag_names_the_tab_its_service_opens_on() {
        // GM-34: the row tag and the tab that opens first come from one rule (MOD-086).
        for name in ["gmail-checklist-mixed", "gmail-updates-midway"] {
            let dir = tempfile::tempdir().unwrap();
            let core = crate::open(dir.path()).unwrap();
            let scenario = crate::scenarios::all()
                .into_iter()
                .find(|s| s.name == name)
                .unwrap();
            (scenario.build)(&core).unwrap();
            let ctx = core.context(UPLINK).unwrap();
            for row in gmail::scan_status(&ctx, None).unwrap().services {
                let guide = gmail::service_guide(&ctx, &row.organization).unwrap();
                let marked = guide
                    .tabs
                    .iter()
                    .find(|tab| tab.suggested)
                    .map(|tab| tab.id.clone());
                assert_eq!(
                    marked,
                    row.suggested.map(|task| task.id().to_owned()),
                    "{name}: {}",
                    row.name
                );
            }
        }
    }
}
