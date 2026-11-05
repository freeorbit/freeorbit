//! Journey points for Uplink. Built through core and plugin calls.

use freeorbit_core::{Core, CoreError};
use freeorbit_uplink as gmail;

use super::takeout::{self, Profile};
use crate::scenarios::Scenario;
use crate::DEFAULT_SEED;

const UPLINK: &str = freeorbit_uplink::ID;

pub fn all() -> Vec<Scenario> {
    let mut list = vec![
        Scenario {
            name: "gmail-fresh",
            about: "Uplink installed with every line approved. Journey not started.",
            states: &["gmail-fresh"],
            build: gmail_fresh,
        },
        Scenario {
            name: "gmail-prepare-started",
            about: "Uplink journey in progress, left on the Prepare part. Launch offers to resume there.",
            states: &["gmail-prepare-started"],
            build: gmail_prepare_started,
        },
        Scenario {
            name: "gmail-provider-list",
            about: "Prepare is open on the provider list, with nothing picked.",
            states: &["gmail-provider-list"],
            build: gmail_prepare_started,
        },
        Scenario {
            name: "gmail-provider-chosen",
            about: "Prepare is open on the provider list, and Proton Mail was picked.",
            states: &["gmail-provider-chosen"],
            build: gmail_provider_chosen,
        },
        Scenario {
            name: "gmail-archive-noted",
            about: "A tiny Takeout is picked. Its name and size are shown, and it has not been read.",
            states: &["gmail-archive-noted"],
            build: gmail_archive_noted,
        },
        Scenario {
            name: "gmail-archive-read",
            about: "The tiny Takeout has been read. Prepare opens on the size of the job.",
            states: &["gmail-archive-read"],
            build: gmail_archive_read,
        },
        Scenario {
            name: "gmail-scan-not-started",
            about: "The enumerated scan mailbox is read. Accounts is open, and the scan has not run.",
            states: &["gmail-scan-not-started"],
            build: gmail_scan_not_started,
        },
        Scenario {
            name: "gmail-scan-tiny",
            about: "The tiny profile is read. Accounts is open, and the scan has not run.",
            states: &[],
            build: gmail_scan_tiny,
        },
        Scenario {
            name: "gmail-scan-typical",
            about: "The typical profile is read. Accounts is open, and the scan has not run.",
            states: &[],
            build: gmail_scan_typical,
        },
        Scenario {
            name: "gmail-scan-complete",
            about: "The enumerated mailbox is scanned. Accounts is open on the checklist.",
            states: &["gmail-scan-complete"],
            build: scan_complete,
        },
        Scenario {
            name: "gmail-checklist-mixed",
            about: "The small Takeout is scanned. Statuses follow the D10 shares, two services were moved to Health, the group order is the user's, and Lumen Ferry was added and skipped.",
            states: &["gmail-checklist-mixed"],
            build: gmail_checklist_mixed,
        },
        Scenario {
            name: "gmail-service-just-added",
            about: "The enumerated mailbox is scanned, and Lumen Ferry was added by name. Every row is to do.",
            states: &["gmail-service-just-added"],
            build: gmail_service_just_added,
        },
        Scenario {
            name: "gmail-guide-assistant-ready",
            about: "The enumerated mailbox is scanned with the assistant on. Two rows have the user's own guide, and Lumen Ferry was added.",
            states: &["gmail-guide-assistant-ready"],
            build: super::proposals::guide_assistant_ready,
        },
        Scenario {
            name: "gmail-guide-saved-with-sources",
            about: "Three rows hold a saved proposal and its two sources, and the assistant is off.",
            states: &["gmail-guide-saved-with-sources"],
            build: super::proposals::guide_saved_with_sources,
        },
        Scenario {
            name: "gmail-setup-paused",
            about: "The tiny archive is read and Proton Mail is picked. No new address yet, so Prepare opens on setup. The app runs against the shipped providers, so Kestrel Mail and its guide marker do not show.",
            states: &["gmail-setup-paused"],
            build: gmail_setup_paused,
        },
        Scenario {
            name: "gmail-advanced-own-domain",
            about: "Proton Mail picked, and tomas@okafor.example.org kept as the new address.",
            states: &["gmail-advanced-own-domain"],
            build: gmail_advanced_own_domain,
        },
        Scenario {
            name: "gmail-move-ready",
            about: "The tiny archive is read, Proton Mail is picked, and you@proton.example.net is the new address. Move has not started.",
            states: &["gmail-move-ready"],
            build: gmail_move_ready,
        },
        Scenario {
            name: "gmail-move-imap-ready",
            about: "The tiny archive is read, Fastmail is picked, and the GreenMail user is the new address. Needs the GreenMail mail server, which pnpm try starts.",
            states: &[],
            build: gmail_move_imap_ready,
        },
        Scenario {
            name: "gmail-imap-ready",
            about: "Fastmail picked, and the GreenMail user is the new address. No archive: connect Gmail over IMAP on Prepare. Needs the GreenMail mail server, which pnpm try starts with a Gmail-shaped mailbox.",
            states: &["gmail-imap-ready"],
            build: gmail_imap_ready,
        },
        Scenario {
            name: "gmail-retire-ready",
            about: "D10 checklist on the small archive, Proton picked, and the Finish part open on the final Takeout backup. Retire waits for it.",
            states: &["gmail-retire-ready"],
            build: gmail_retire_ready,
        },
        Scenario {
            name: "gmail-finished-dormant",
            about: "From gmail-retire-ready: the backup is marked done, Gmail is kept dormant, and the journey is finished. Watching is still on.",
            states: &["gmail-finished-dormant"],
            build: gmail_finished_dormant,
        },
        Scenario {
            name: "gmail-finished-deleted",
            about: "From gmail-retire-ready: the backup is skipped with confirmation, and deletion was started on Google's page. The journey is finished. Watching is still on.",
            states: &["gmail-finished-deleted"],
            build: gmail_finished_deleted,
        },
        Scenario {
            name: "gmail-monitor-unreadable",
            about: "From gmail-retire-ready, on the watch step. Proton cannot be read, so the step offers a newer Takeout. No proposals yet. The refused and no-listener mailboxes are covered by the GreenMail tests.",
            states: &["gmail-monitor-unreadable"],
            build: gmail_monitor_unreadable,
        },
        Scenario {
            name: "gmail-monitor-newer-takeout",
            about: "From gmail-monitor-unreadable, D09's newer Takeout has been read. Lumen Energy, Quill Mark, and Strava wait for review.",
            states: &["gmail-monitor-newer-takeout"],
            build: gmail_monitor_newer_takeout,
        },
        Scenario {
            name: "gmail-monitor-stopped",
            about: "From gmail-finished-dormant, back on the watch step with watching stopped.",
            states: &["gmail-monitor-stopped"],
            build: gmail_monitor_stopped,
        },
        Scenario {
            name: "gmail-guides-before-update",
            about: "D20 on catalog v1: First Harbor Bank and Greenleaf have their own guides, Harbor Weekly's note was cleared, and City permits went back to ours. The app runs against the shipped catalog, so the .test guides themselves do not show.",
            states: &["gmail-guides-before-update"],
            build: super::guides::before_update,
        },
    ];
    list.extend(super::journey_states::all());
    list.extend(super::mail_server_states::all());
    list
}

pub fn fresh(core: &Core) -> Result<(), CoreError> {
    crate::scenarios::fresh(core)
}

fn gmail_fresh(core: &Core) -> Result<(), CoreError> {
    fresh(core)?;
    core.install(UPLINK, &[])
}

pub(crate) fn gmail_prepare_started(core: &Core) -> Result<(), CoreError> {
    gmail_fresh(core)?;
    core.context(UPLINK)?.start_journey()?;
    core.set_journey_place(UPLINK, "prepare", "")?;
    Ok(())
}

pub(crate) fn gmail_provider_chosen(core: &Core) -> Result<(), CoreError> {
    gmail_prepare_started(core)?;
    gmail::pick_provider(&core.context(UPLINK)?, "proton")?;
    Ok(())
}

pub(crate) fn gmail_setup_paused(core: &Core) -> Result<(), CoreError> {
    gmail_archive_read(core)?;
    gmail::pick_provider(&core.context(UPLINK)?, "proton")?;
    Ok(())
}

fn gmail_advanced_own_domain(core: &Core) -> Result<(), CoreError> {
    gmail_setup_paused(core)?;
    let used = gmail::use_address(&core.context(UPLINK)?, "tomas@okafor.example.org")?;
    if let Some(refused) = used.refused {
        return Err(freeorbit_plugin_api::PluginError::Other(refused).into());
    }
    Ok(())
}

pub(crate) fn gmail_move_ready(core: &Core) -> Result<(), CoreError> {
    gmail_setup_paused(core)?;
    let used = gmail::use_address(&core.context(UPLINK)?, "you@proton.example.net")?;
    if let Some(refused) = used.refused {
        return Err(freeorbit_plugin_api::PluginError::Other(refused).into());
    }
    core.set_journey_place(UPLINK, "move", "")?;
    Ok(())
}

fn gmail_move_imap_ready(core: &Core) -> Result<(), CoreError> {
    gmail_archive_read(core)?;
    let ctx = core.context(UPLINK)?;
    gmail::pick_provider(&ctx, "fastmail")?;
    let used = gmail::use_address(&ctx, crate::greenmail::USER)?;
    if let Some(refused) = used.refused {
        return Err(freeorbit_plugin_api::PluginError::Other(refused).into());
    }
    core.set_journey_place(UPLINK, "move", "")?;
    Ok(())
}

/// What to type where in a scenario that needs the GreenMail mail server,
/// for `pnpm try`. `{port}` is GreenMail's IMAP port.
pub fn mail_server(name: &str) -> Option<&'static str> {
    match name {
        "gmail-imap-ready" => Some(
            "1. Prepare > Bring in your mail > Or connect to Gmail with IMAP:\n\
             \x20  Server 127.0.0.1:{port}   Sign in as tomas.okafor@gmail.test   App password dlph-app-password-1\n\
             2. Move > Mail, to copy into the new mailbox:\n\
             \x20  Server 127.0.0.1:{port}   Sign in as mara.lindqvist@newmail.example.net   App password dlph-app-password-1",
        ),
        "gmail-move-imap-ready" => Some(
            "Move > Mail, to copy into the new mailbox:\n\
             \x20  Server 127.0.0.1:{port}   Sign in as mara.lindqvist@newmail.example.net   App password dlph-app-password-1",
        ),
        _ => None,
    }
}

fn gmail_imap_ready(core: &Core) -> Result<(), CoreError> {
    gmail_prepare_started(core)?;
    let ctx = core.context(UPLINK)?;
    gmail::pick_provider(&ctx, "fastmail")?;
    let used = gmail::use_address(&ctx, crate::greenmail::USER)?;
    if let Some(refused) = used.refused {
        return Err(freeorbit_plugin_api::PluginError::Other(refused).into());
    }
    core.set_journey_place(UPLINK, "prepare", "")?;
    Ok(())
}

pub(crate) fn note_archive(core: &Core, profile: Profile) -> Result<std::path::PathBuf, CoreError> {
    gmail_prepare_started(core)?;
    let path = core
        .data_dir()
        .join(format!("Takeout-{}.zip", profile.name()));
    let built = takeout::build(profile, DEFAULT_SEED);
    takeout::write_zip(&built, &path).map_err(|err| CoreError::Io(std::io::Error::other(err)))?;
    core.note_file(UPLINK, gmail::FILE_KEY, &path)?;
    Ok(path)
}

fn gmail_archive_noted(core: &Core) -> Result<(), CoreError> {
    note_archive(core, Profile::Tiny)?;
    Ok(())
}

fn gmail_archive_read(core: &Core) -> Result<(), CoreError> {
    note_archive(core, Profile::Tiny)?;
    gmail::read_takeout(&core.context(UPLINK)?, &mut || false)?;
    Ok(())
}

fn open_scan(core: &Core, profile: Profile) -> Result<(), CoreError> {
    note_archive(core, profile)?;
    gmail::read_takeout(&core.context(UPLINK)?, &mut || false)?;
    core.set_journey_place(UPLINK, "accounts", "scan")?;
    Ok(())
}

pub(crate) fn gmail_scan_not_started(core: &Core) -> Result<(), CoreError> {
    gmail_prepare_started(core)?;
    let path = core.data_dir().join("Takeout-d17.zip");
    let built = super::scan_mailbox::build();
    takeout::write_zip(&built, &path).map_err(|err| CoreError::Io(std::io::Error::other(err)))?;
    core.note_file(UPLINK, gmail::FILE_KEY, &path)?;
    gmail::read_takeout(&core.context(UPLINK)?, &mut || false)?;
    core.set_journey_place(UPLINK, "accounts", "scan")?;
    Ok(())
}

fn gmail_scan_tiny(core: &Core) -> Result<(), CoreError> {
    open_scan(core, Profile::Tiny)
}

fn gmail_scan_typical(core: &Core) -> Result<(), CoreError> {
    open_scan(core, Profile::Typical)
}

pub(crate) fn scan_complete(core: &Core) -> Result<(), CoreError> {
    gmail_scan_not_started(core)?;
    gmail::read_scan(&core.context(UPLINK)?, &mut || false)?;
    core.set_journey_place(UPLINK, "accounts", "checklist")?;
    Ok(())
}

/// D10 shares, in order: to do, done, skipped, delete account, unsubscribe.
fn shares_by_status(rows: usize) -> [usize; 5] {
    let percent = [45, 25, 10, 10, 10];
    let exact: Vec<f64> = percent
        .iter()
        .map(|share| rows as f64 * f64::from(*share) / 100.0)
        .collect();
    let mut counts: Vec<usize> = exact.iter().map(|share| *share as usize).collect();
    let mut left = rows - counts.iter().sum::<usize>();
    let mut order: Vec<usize> = (0..percent.len()).collect();
    order.sort_by(|a, b| {
        let remainder = |index: usize| exact[index] - counts[index] as f64;
        remainder(*b)
            .partial_cmp(&remainder(*a))
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.cmp(b))
    });
    for index in order {
        if left == 0 {
            break;
        }
        counts[index] += 1;
        left -= 1;
    }
    [counts[0], counts[1], counts[2], counts[3], counts[4]]
}

pub(crate) fn gmail_checklist_mixed(core: &Core) -> Result<(), CoreError> {
    note_archive(core, Profile::Small)?;
    let ctx = core.context(UPLINK)?;
    gmail::read_takeout(&ctx, &mut || false)?;
    gmail::read_scan(&ctx, &mut || false)?;
    let status = gmail::scan_status(&ctx, None)?;
    let mut organizations: Vec<_> = status
        .services
        .iter()
        .map(|row| row.organization.clone())
        .collect();
    organizations.sort();
    let shares = shares_by_status(organizations.len());
    let statuses = [
        gmail::ServiceStatus::Todo,
        gmail::ServiceStatus::Done,
        gmail::ServiceStatus::Skipped,
        gmail::ServiceStatus::DeleteAccount,
        gmail::ServiceStatus::Unsubscribe,
    ];
    let mut cursor = 0;
    for (status, count) in statuses.into_iter().zip(shares) {
        for organization in organizations.iter().skip(cursor).take(count) {
            gmail::set_status(&ctx, organization, status.id())?;
        }
        cursor += count;
    }
    let mut moved = 0;
    for organization in &organizations {
        if moved == 2 {
            break;
        }
        let category = status
            .services
            .iter()
            .find(|row| &row.organization == organization)
            .map(|row| row.category_id.as_str());
        if category != Some("health") {
            gmail::set_category(&ctx, organization, "health")?;
            moved += 1;
        }
    }
    if moved != 2 {
        return Err(freeorbit_plugin_api::PluginError::Other(
            "the small scan needs two services that are not already Health".into(),
        )
        .into());
    }
    let status = gmail::scan_status(&ctx, None)?;
    let last = status
        .services
        .iter()
        .max_by_key(|row| row.group_position)
        .map(|row| row.category_id.clone());
    if let Some(category) = last {
        gmail::move_category(&ctx, &category, "earlier")?;
    }
    let lumen = gmail::add_service(&ctx, "Lumen Ferry")?;
    gmail::set_status(&ctx, &lumen.organization, "skipped")?;
    core.set_journey_place(UPLINK, "accounts", "checklist")?;
    Ok(())
}

/// D15: the D10 checklist with Proton picked, on Finish's backup step.
fn gmail_retire_ready(core: &Core) -> Result<(), CoreError> {
    gmail_checklist_mixed(core)?;
    let ctx = core.context(UPLINK)?;
    gmail::pick_provider(&ctx, "proton")?;
    gmail::use_address(&ctx, "you@proton.example.net")?;
    core.set_journey_place(UPLINK, "finish", "backup")?;
    Ok(())
}

fn gmail_finished_dormant(core: &Core) -> Result<(), CoreError> {
    gmail_retire_ready(core)?;
    let ctx = core.context(UPLINK)?;
    gmail::set_backup(&ctx, gmail::BackupState::Done)?;
    gmail::retire(&ctx, gmail::RetireChoice::Dormant)?;
    core.set_journey_place(UPLINK, "finish", "retire")?;
    Ok(())
}

fn gmail_finished_deleted(core: &Core) -> Result<(), CoreError> {
    gmail_retire_ready(core)?;
    let ctx = core.context(UPLINK)?;
    gmail::set_backup(&ctx, gmail::BackupState::Skipped)?;
    gmail::retire(&ctx, gmail::RetireChoice::Deleted)?;
    core.set_journey_place(UPLINK, "finish", "retire")?;
    Ok(())
}

fn gmail_monitor_unreadable(core: &Core) -> Result<(), CoreError> {
    gmail_retire_ready(core)?;
    core.set_journey_place(UPLINK, "finish", "watch")?;
    Ok(())
}

pub(crate) fn gmail_monitor_newer_takeout(core: &Core) -> Result<(), CoreError> {
    gmail_monitor_unreadable(core)?;
    let path = core.data_dir().join("Takeout-newer.zip");
    let built = super::stragglers::newer_takeout(Profile::Small, DEFAULT_SEED);
    takeout::write_zip(&built, &path).map_err(|err| CoreError::Io(std::io::Error::other(err)))?;
    core.note_file(UPLINK, gmail::WATCH_FILE_KEY, &path)?;
    gmail::run_watch_takeout_job(&core.context(UPLINK)?, &mut || false)?;
    Ok(())
}

fn gmail_monitor_stopped(core: &Core) -> Result<(), CoreError> {
    gmail_finished_dormant(core)?;
    gmail::watch_set_stopped(&core.context(UPLINK)?, true, &[])?;
    core.set_journey_place(UPLINK, "finish", "watch")?;
    Ok(())
}

pub(crate) fn gmail_service_just_added(core: &Core) -> Result<(), CoreError> {
    scan_complete(core)?;
    gmail::add_service(&core.context(UPLINK)?, "Lumen Ferry")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use gmail::JourneyStatus;

    fn build(name: &str) -> (tempfile::TempDir, Core) {
        let dir = tempfile::tempdir().unwrap();
        let core = crate::open(dir.path()).unwrap();
        let scenario = all().into_iter().find(|s| s.name == name).unwrap();
        (scenario.build)(&core).unwrap();
        (dir, core)
    }

    #[test]
    fn the_finish_states_build_and_say_what_they_hold() {
        for name in [
            "gmail-retire-ready",
            "gmail-monitor-unreadable",
            "gmail-monitor-stopped",
        ] {
            build(name);
        }
        let (_dir, core) = build("gmail-finished-deleted");
        let ctx = core.context(UPLINK).unwrap();
        let view = gmail::finish_view(&ctx, &[]).unwrap();
        assert_eq!(view.retired, Some(gmail::RetireChoice::Deleted));
        assert_eq!(view.backup, gmail::BackupState::Skipped);
        assert_eq!(ctx.journey_status().unwrap(), JourneyStatus::Finished);
        let (_dir, core) = build("gmail-monitor-newer-takeout");
        let view = gmail::finish_view(&core.context(UPLINK).unwrap(), &[]).unwrap();
        let pending: Vec<_> = view
            .watch
            .pending
            .iter()
            .map(|p| p.organization.as_str())
            .collect();
        assert_eq!(
            pending,
            ["lumen-energy.test", "quill-mark.test", "strava.com"]
        );
    }

    #[test]
    fn gmail_fresh_has_not_started() {
        let (_dir, core) = build("gmail-fresh");
        let plugins = core.plugins().unwrap();
        let gmail = plugins.iter().find(|p| p.manifest.id == UPLINK).unwrap();
        assert!(gmail.installed && gmail.enabled);
        let status = core.context(UPLINK).unwrap().journey_status().unwrap();
        assert_eq!(status, JourneyStatus::NotStarted);
    }

    #[test]
    fn gmail_prepare_started_resumes_on_prepare() {
        let (_dir, core) = build("gmail-prepare-started");
        let place = core.journey_place().unwrap().unwrap();
        assert_eq!(
            (place.plugin_id.as_str(), place.part.as_str()),
            (UPLINK, "prepare")
        );
        let status = core.context(UPLINK).unwrap().journey_status().unwrap();
        assert_eq!(status, JourneyStatus::InProgress);
    }

    #[test]
    fn gmail_provider_list_has_every_provider_and_no_pick() {
        let (_dir, core) = build("gmail-provider-list");
        let choice = gmail::provider_choice(&core.context(UPLINK).unwrap()).unwrap();
        assert_eq!(choice.picked_id, None);
        assert!(!choice.providers.is_empty());
    }

    #[test]
    fn gmail_move_imap_ready_picks_fastmail_with_no_sign_in() {
        let (_dir, core) = build("gmail-move-imap-ready");
        let state = gmail::move_state(&core.context(UPLINK).unwrap(), &[]).unwrap();
        let copy = state.copy.expect("Fastmail is copied over IMAP");
        assert!(!copy.connected);
        assert_eq!(state.address.as_deref(), Some(crate::greenmail::USER));
    }

    #[test]
    fn gmail_imap_ready_has_no_mail_yet() {
        let (_dir, core) = build("gmail-imap-ready");
        let status = gmail::prepare_status(&core.context(UPLINK).unwrap(), None, None).unwrap();
        assert!(status.summary.is_none());
        assert!(!status.mail_from_gmail);
    }

    #[test]
    fn gmail_setup_paused_has_a_pick_and_no_address() {
        let (_dir, core) = build("gmail-setup-paused");
        let setup = gmail::setup(&core.context(UPLINK).unwrap())
            .unwrap()
            .unwrap();
        assert_eq!(setup.provider_id, "proton");
        assert_eq!(setup.address, None);
    }

    #[test]
    fn gmail_advanced_own_domain_keeps_the_own_domain_address() {
        let (_dir, core) = build("gmail-advanced-own-domain");
        let setup = gmail::setup(&core.context(UPLINK).unwrap())
            .unwrap()
            .unwrap();
        let kept = setup.address.unwrap();
        assert_eq!(kept.address, "tomas@okafor.example.org");
        assert!(kept.same_provider);
    }

    #[test]
    fn gmail_provider_chosen_has_proton_picked() {
        let (_dir, core) = build("gmail-provider-chosen");
        let choice = gmail::provider_choice(&core.context(UPLINK).unwrap()).unwrap();
        assert_eq!(choice.picked_id.as_deref(), Some("proton"));
    }

    #[test]
    fn gmail_archive_noted_names_the_file_and_does_not_read_it() {
        let (_dir, core) = build("gmail-archive-noted");
        let ctx = core.context(UPLINK).unwrap();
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
        let ctx = core.context(UPLINK).unwrap();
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

    #[test]
    fn gmail_scan_not_started_has_read_the_enumerated_mailbox() {
        let (_dir, core) = build("gmail-scan-not-started");
        let ctx = core.context(UPLINK).unwrap();
        let summary = gmail::takeout_summary(&ctx).unwrap().unwrap();
        assert_eq!(summary.messages, 35);
        let status = gmail::scan_status(&ctx, None).unwrap();
        assert!(status.services.is_empty());
        let place = core.journey_place().unwrap().unwrap();
        assert_eq!(place.part, "accounts");
    }

    #[test]
    fn gmail_scan_complete_has_the_enumerated_categories() {
        let (_dir, core) = build("gmail-scan-complete");
        let ctx = core.context(UPLINK).unwrap();
        let status = gmail::scan_status(&ctx, None).unwrap();
        assert_eq!(status.services.len(), 20);
        assert_eq!(status.order, gmail::ListOrder::Suggested);
        let netflix = status
            .services
            .iter()
            .find(|row| row.organization == "netflix.com")
            .unwrap();
        assert_eq!(netflix.category, "Subscriptions");
        assert_eq!(netflix.name, "Netflix");
        let place = core.journey_place().unwrap().unwrap();
        assert_eq!(place.part, "accounts");
        assert_eq!(place.item, "checklist");
    }

    #[test]
    fn shares_by_status_cover_every_row() {
        assert_eq!(shares_by_status(40), [18, 10, 4, 4, 4]);
        assert_eq!(shares_by_status(20), [9, 5, 2, 2, 2]);
        assert_eq!(shares_by_status(0), [0, 0, 0, 0, 0]);
    }

    #[test]
    fn gmail_checklist_mixed_spreads_statuses_and_keeps_moves() {
        let (_dir, core) = build("gmail-checklist-mixed");
        let ctx = core.context(UPLINK).unwrap();
        let state = core.app_state().unwrap();
        assert!(!state.assistant_on);
        let status = gmail::scan_status(&ctx, None).unwrap();
        let added: Vec<_> = status.services.iter().filter(|row| row.added).collect();
        assert_eq!(added.len(), 1);
        assert_eq!(added[0].name, "Lumen Ferry");
        assert_eq!(added[0].status, gmail::ServiceStatus::Skipped);
        let shares = shares_by_status(status.services.len() - 1);
        let count = |kind: gmail::ServiceStatus| {
            status
                .services
                .iter()
                .filter(|row| row.status == kind)
                .count()
        };
        assert_eq!(count(gmail::ServiceStatus::Todo), shares[0]);
        assert_eq!(count(gmail::ServiceStatus::Done), shares[1]);
        assert_eq!(count(gmail::ServiceStatus::Skipped), shares[2] + 1);
        assert_eq!(count(gmail::ServiceStatus::DeleteAccount), shares[3]);
        assert_eq!(count(gmail::ServiceStatus::Unsubscribe), shares[4]);
        assert!(
            status
                .services
                .iter()
                .filter(|row| row.category_id == "health")
                .count()
                >= 2
        );
        assert_eq!(status.order, gmail::ListOrder::Yours);
        let place = core.journey_place().unwrap().unwrap();
        assert_eq!(
            (place.part.as_str(), place.item.as_str()),
            ("accounts", "checklist")
        );
    }

    #[test]
    fn gmail_service_just_added_has_lumen_ferry_unsorted_and_to_do() {
        let (_dir, core) = build("gmail-service-just-added");
        let ctx = core.context(UPLINK).unwrap();
        let status = gmail::scan_status(&ctx, None).unwrap();
        assert_eq!(status.services.len(), 21);
        assert!(status
            .services
            .iter()
            .all(|row| row.status == gmail::ServiceStatus::Todo));
        let lumen = status.services.iter().find(|row| row.added).unwrap();
        assert_eq!(lumen.name, "Lumen Ferry");
        assert_eq!(lumen.category_id, "unsorted");
        assert!(lumen.domains.is_empty() && lumen.addresses.is_empty());
        let again = gmail::add_service(&ctx, "\t LUMEN FERRY\u{a0}").unwrap();
        assert!(again.already_listed);
        assert_eq!(again.organization, lumen.organization);
    }

    #[test]
    fn gmail_scan_profiles_are_read_and_not_scanned() {
        for (name, messages, services) in [
            ("gmail-scan-tiny", 25, 8),
            ("gmail-scan-typical", 9_000, 180),
        ] {
            let (_dir, core) = build(name);
            let ctx = core.context(UPLINK).unwrap();
            let summary = gmail::takeout_summary(&ctx).unwrap().unwrap();
            assert_eq!(summary.messages, messages, "{name}");
            assert_eq!(summary.service_estimate, services, "{name}");
            let status = gmail::scan_status(&ctx, None).unwrap();
            assert!(status.services.is_empty(), "{name}");
        }
    }

    #[test]
    fn the_list_gives_each_scenario_its_plugin_and_hint() {
        let listed = crate::scenarios::listed();
        let row = |name: &str| listed.iter().find(|s| s.name == name).unwrap();
        assert_eq!(row("fresh").plugin, "app");
        assert_eq!(row("gmail-fresh").plugin, UPLINK);
        assert_eq!(row("gmail-fresh").plugin_name, "Uplink");
        assert_eq!(row("gmail-fresh").mail_server, None);
        assert!(row("gmail-imap-ready")
            .mail_server
            .unwrap()
            .contains("{port}"));
    }
}
