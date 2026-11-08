//! Journey points that need no mail server. Each is one scripted set of plugin
//! calls on top of a state in `scenarios.rs`. The app shows the shipped
//! provider list and catalog, and keeps its conversations in memory, so a
//! state that rests on either says what the app cannot show.

use freeorbit_core::{Core, CoreError};
use freeorbit_plugin_api::PluginError;
use freeorbit_uplink as gmail;

use super::guides;
use super::scenarios::{
    gmail_checklist_mixed, gmail_prepare_started, gmail_provider_chosen, gmail_scan_not_started,
    gmail_service_just_added, note_archive, scan_complete,
};
use super::takeout::Profile;
use crate::scenarios::Scenario;

const UPLINK: &str = freeorbit_uplink::ID;
const NEW_ADDRESS: &str = "you@proton.example.net";
/// The D18 service the added-service states work on.
const LUMEN_FERRY: &str = "Lumen Ferry";
const FIRST_HARBOR: &str = "first-harbor-bank.test";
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
            name: "gmail-ai-on-providers",
            about: "As gmail-provider-list, with the assistant on. No model is connected, so its answers need a runner.",
            states: &["gmail-ai-on-providers"],
            build: ai_on_providers,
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
            name: "gmail-ai-on-checklist",
            about: "As gmail-checklist-mixed, with the assistant on. No model is connected, so its answers need a runner.",
            states: &["gmail-ai-on-checklist"],
            build: ai_on_checklist,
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
        Scenario {
            name: "gmail-checklist-ready-to-export",
            about: "The D19 checklist: 23 rows with their categories, statuses, four own guides, and a changed order. Filters and collapsed groups are chosen on screen.",
            states: &["gmail-checklist-ready-to-export"],
            build: checklist_ready_to_export,
        },
        Scenario {
            name: "gmail-downlink-ready",
            about: "The D19 checklist, with Downlink installed and on, living in the United Kingdom with no companies (D21). Set the to do filter and collapse Shopping on screen, then Send to Downlink.",
            states: &["gmail-downlink-ready"],
            build: downlink_ready,
        },
        Scenario {
            name: "gmail-downlink-sent",
            about: "From gmail-downlink-ready, the first send went: Bright Loom left out and City Permits ticked, so Downlink holds 21 services (D21). Send again from here.",
            states: &["gmail-downlink-sent"],
            build: downlink_sent,
        },
        Scenario {
            name: "gmail-guides-after-update",
            about: "From gmail-guides-before-update, Netflix has an own guide saved against an older shipped guide, so it shows Our guide was updated.",
            states: &["gmail-guides-after-update"],
            build: guides_after_update,
        },
        Scenario {
            name: "gmail-sender-asked",
            about: "The enumerated checklist with the assistant on and First Harbor done, ready to ask about that row. Conversations are held in memory, so the question is asked on screen.",
            states: &["gmail-sender-asked"],
            build: sender_asked,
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

pub(super) fn ai_on_providers(core: &Core) -> Result<(), CoreError> {
    gmail_prepare_started(core)?;
    core.set_assistant_on(true)?;
    Ok(())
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

pub(super) fn ai_on_checklist(core: &Core) -> Result<(), CoreError> {
    gmail_checklist_mixed(core)?;
    core.set_assistant_on(true)?;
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
        guides::note("DLPH-OWN-GUIDE-4"),
    )?;
    Ok(())
}

fn service_added_removed(core: &Core) -> Result<(), CoreError> {
    service_added_edited(core)?;
    let lumen = added_organization(core)?;
    gmail::remove_service(&core.context(UPLINK)?, &lumen)?;
    Ok(())
}

/// D19: the services with a category or status other than the scan's.
const D19_ROWS: &[(&str, &str, &str)] = &[
    ("netflix.com", "subscriptions", "todo"),
    ("amazon.com", "shopping", "todo"),
    ("github.com", "work", "done"),
    ("paypal.com", "finance", "todo"),
    ("spotify.com", "subscriptions", "skipped"),
    ("linkedin.com", "work", "todo"),
    (FIRST_HARBOR, "finance", "done"),
    ("greenleaf-clinic.test", "health", "unsubscribe"),
    ("harbor-weekly.test", "newsletters", "todo"),
    ("north-post.test", "newsletters", "unsubscribe"),
    ("blue-kettle.test", "shopping", "todo"),
    ("bright-loom.test", "shopping", "delete-account"),
    ("lane-and-co.test", "shopping", "todo"),
    ("oak-and-ore.test", "shopping", "done"),
    ("key-locker.test", "unsorted", "todo"),
    ("mercado-caja.test", "shopping", "todo"),
    ("clock-shop.test", "unsorted", "todo"),
    ("acme-billing.test", "work", "todo"),
    ("acme-widgets.test", "work", "todo"),
];

fn checklist_ready_to_export(core: &Core) -> Result<(), CoreError> {
    scan_complete(core)?;
    let ctx = core.context(UPLINK)?;
    gmail::add_service(&ctx, LUMEN_FERRY)?;
    let cafe = gmail::add_service(&ctx, "Café Nord")?.organization;
    gmail::add_service(&ctx, "@Pier 9 | \"North, Dock\"")?;
    gmail::set_category(&ctx, &cafe, "work")?;
    gmail::set_status(&ctx, &cafe, "done")?;
    for (organization, category, status) in D19_ROWS {
        gmail::set_category(&ctx, organization, category)?;
        gmail::set_status(&ctx, organization, status)?;
    }
    let permits = guides::city_permits(core)?;
    gmail::set_category(&ctx, &permits, "government")?;
    gmail::set_status(&ctx, &permits, "skipped")?;
    gmail::save_guide(
        &ctx,
        "greenleaf-clinic.test",
        "change-email",
        guides::greenleaf_own(),
    )?;
    gmail::save_guide(
        &ctx,
        "greenleaf-clinic.test",
        "unsubscribe",
        guides::own_section("DLPH-OWN-GUIDE-5-S1", vec![]),
    )?;
    gmail::save_guide(
        &ctx,
        "bright-loom.test",
        "change-email",
        guides::note("=Find \"login\", then change email.\n# Not a heading DLPH-OWN-GUIDE-2-NOTE"),
    )?;
    gmail::save_guide(
        &ctx,
        &cafe,
        "change-email",
        guides::note("DLPH-OWN-GUIDE-3-S1"),
    )?;
    let loyalty = gmail::add_task(&ctx, &cafe, "Loyalty | \"Card\", #1")?;
    let task = loyalty
        .tabs
        .last()
        .map(|tab| tab.id.clone())
        .unwrap_or_default();
    gmail::save_guide(
        &ctx,
        &cafe,
        &task,
        guides::note("@Points DLPH-OWN-GUIDE-6-NOTE"),
    )?;
    gmail::save_guide(
        &ctx,
        FIRST_HARBOR,
        "change-email",
        guides::first_harbor_own("DLPH-OWN-GUIDE-4-S2"),
    )?;
    // Step 5: Clock Shop has the more mail, so the suggestion puts it first,
    // and the user moves Key Locker above it (GM-15).
    gmail::move_service(&ctx, "key-locker.test", "earlier")?;
    core.set_journey_place(UPLINK, "accounts", "checklist")?;
    Ok(())
}

/// D21: the D19 checklist, with Downlink on and no services in it yet.
fn downlink_ready(core: &Core) -> Result<(), CoreError> {
    checklist_ready_to_export(core)?;
    core.install(freeorbit_downlink::ID, &[])?;
    freeorbit_downlink::set_residence(&core.context(freeorbit_downlink::ID)?, "GB", None)?;
    core.set_journey_place(UPLINK, "accounts", "checklist")?;
    Ok(())
}

/// D21's first send: every row but Spotify, which is skipped, and Bright
/// Loom, which is left out. City Permits is skipped and ticked.
fn downlink_sent(core: &Core) -> Result<(), CoreError> {
    downlink_ready(core)?;
    let approved = approve_except(core, &["spotify.com", "bright-loom.test"])?;
    core.handover_send(
        UPLINK,
        freeorbit_downlink::ID,
        "services",
        &approved,
        crate::downlink::scenarios::TODAY,
    )?;
    Ok(())
}

/// Every offered row but `left_out`, as the dialog shows it.
pub(super) fn approve_except(
    core: &Core,
    left_out: &[&str],
) -> Result<Vec<freeorbit_core::HandoverApproved>, CoreError> {
    Ok(core
        .handover_offer(UPLINK, freeorbit_downlink::ID, "services")?
        .items
        .into_iter()
        .filter(|item| !left_out.contains(&item.key.as_str()))
        .map(|item| freeorbit_core::HandoverApproved {
            key: item.key,
            fields: item.fields,
        })
        .collect())
}

pub(super) const OLDER_NETFLIX: &str = "\
id = \"netflix\"
name = \"Netflix\"
category = \"subscriptions\"
domains = [\"netflix.com\"]
checked = \"2026-01-01\"

[[section]]
heading = \"Change the email\"
text = \"An older guide. DLPH-OUR-GUIDE-v0\"
";

fn guides_after_update(core: &Core) -> Result<(), CoreError> {
    guides::before_update(core)?;
    let ctx = core.context(UPLINK)?;
    let older = gmail::parse_service_files(&[("netflix.toml", OLDER_NETFLIX)]);
    gmail::save_guide_with(
        &ctx,
        "netflix.com",
        "change-email",
        guides::note("DLPH-OWN-GUIDE-5-NOTE"),
        &older,
    )?;
    Ok(())
}

fn sender_asked(core: &Core) -> Result<(), CoreError> {
    scan_complete(core)?;
    gmail::set_status(&core.context(UPLINK)?, FIRST_HARBOR, "done")?;
    core.set_assistant_on(true)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use gmail::{ListOrder, ScanPhase, ServiceStatus};

    fn build(name: &str) -> (tempfile::TempDir, Core) {
        let dir = tempfile::tempdir().unwrap();
        let core = crate::open(dir.path()).unwrap();
        let scenario = all().into_iter().find(|s| s.name == name).unwrap();
        (scenario.build)(&core).unwrap_or_else(|err| panic!("{name}: {err}"));
        (dir, core)
    }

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
    fn the_export_state_has_the_d19_rows_and_order() {
        let (_dir, core) = build("gmail-checklist-ready-to-export");
        let rows = services(&core);
        assert_eq!(rows.len(), 23);
        // The list's place, not the order rows come back in (GM-15, D19 step 5).
        let at = |name: &str| {
            let row = rows.iter().find(|r| r.organization == name).unwrap();
            (row.group_position, row.position)
        };
        assert!(at("key-locker.test") < at("clock-shop.test"));
        assert!(
            at("clock-shop.test") < at("added:lumen ferry"),
            "added rows stay last"
        );
        let status = gmail::scan_status(&core.context(UPLINK).unwrap(), None).unwrap();
        assert_eq!(status.order, ListOrder::Yours);
    }

    /// What Downlink holds, by name.
    fn downlink_names(core: &Core) -> Vec<String> {
        let ctx = core.context(freeorbit_downlink::ID).unwrap();
        freeorbit_downlink::my_companies(&ctx)
            .unwrap()
            .into_iter()
            .map(|company| company.name)
            .collect()
    }

    #[test]
    fn the_downlink_ready_state_offers_every_row_with_the_skipped_unticked() {
        let (_dir, core) = build("gmail-downlink-ready");
        let targets = core.handover_targets(UPLINK).unwrap();
        assert_eq!(targets.len(), 1);
        let offer = core
            .handover_offer(UPLINK, freeorbit_downlink::ID, "services")
            .unwrap();
        assert_eq!(offer.items.len(), 23);
        let unticked: Vec<&str> = offer
            .items
            .iter()
            .filter(|item| !item.ticked)
            .map(|item| item.key.as_str())
            .collect();
        assert_eq!(unticked.len(), 2, "{unticked:?}");
        assert!(unticked.contains(&"spotify.com"));
        let mut seen = std::collections::HashSet::new();
        for item in &offer.items {
            assert_eq!(item.fields.len(), 2);
            for domain in &item.fields["domains"] {
                assert!(!domain.contains('@'), "{domain}");
                assert!(
                    !domain.ends_with("example.com")
                        && !domain.ends_with("example.org")
                        && !domain.ends_with("example.net"),
                    "{domain}"
                );
                for platform in ["substack.com", "mailchimp.com", "sendgrid.net"] {
                    assert!(!domain.ends_with(platform), "{domain}");
                }
                assert!(seen.insert(domain.clone()), "{domain} belongs to two rows");
            }
        }
        assert!(downlink_names(&core).is_empty());
    }

    #[test]
    fn the_first_send_leaves_the_checklist_and_gives_downlink_21() {
        let (_dir, ready) = build("gmail-downlink-ready");
        let (_dir2, core) = build("gmail-downlink-sent");
        assert_eq!(services(&core), services(&ready));
        let names = downlink_names(&core);
        assert_eq!(names.len(), 21, "{names:?}");
        assert!(names.iter().any(|name| name == "Café Nord"));
        assert!(names.iter().any(|name| name == "@Pier 9 | \"North, Dock\""));
        // Nothing changed, so sending again adds nothing.
        let keys = approve_except(&core, &["spotify.com", "bright-loom.test"]).unwrap();
        let again = core
            .handover_send(
                UPLINK,
                freeorbit_downlink::ID,
                "services",
                &keys,
                "2026-05-15",
            )
            .unwrap();
        assert_eq!(again.receipt.added, 0);
        let with_loom = approve_except(&core, &["spotify.com"]).unwrap();
        let third = core
            .handover_send(
                UPLINK,
                freeorbit_downlink::ID,
                "services",
                &with_loom,
                "2026-05-15",
            )
            .unwrap();
        assert_eq!(third.receipt.added, 1);
        assert_eq!(downlink_names(&core).len(), 22);
    }

    #[test]
    fn each_rows_tag_names_the_tab_its_service_opens_on() {
        // GM-34: the row tag and the tab that opens first come from one rule (MOD-086).
        for name in ["gmail-checklist-mixed", "gmail-checklist-ready-to-export"] {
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

    #[test]
    fn an_older_shipped_guide_shows_as_updated() {
        let (_dir, core) = build("gmail-guides-after-update");
        let ctx = core.context(UPLINK).unwrap();
        assert!(
            gmail::service_guide(&ctx, "netflix.com")
                .unwrap()
                .tab("change-email")
                .unwrap()
                .ours_updated
        );
    }

    #[test]
    fn the_assistant_states_turn_it_on() {
        for name in [
            "gmail-ai-on-providers",
            "gmail-ai-on-checklist",
            "gmail-sender-asked",
        ] {
            let (_dir, core) = build(name);
            assert!(core.app_state().unwrap().assistant_on, "{name}");
        }
    }
}
