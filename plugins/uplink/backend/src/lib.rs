//! Uplink. Stories are `GM-` in `docs/plugins/uplink/`.

mod assistant;
mod finish;
#[doc(hidden)]
pub mod fuzz;
mod gmail_imap;
mod imap;
mod mail;
mod mailbox_name;
mod migrations;
mod moving;
mod provider;
mod services;
mod shell;
mod takeout;
mod tell;

use std::sync::OnceLock;
use std::time::Duration;

use freeorbit_plugin_api::{
    AssistantDraft, AssistantProposal, AssistantTopic, CoreStep, HandoverItem, JobRun, JobSnapshot,
    Manifest, Migration, Plugin, PluginContext, PluginError, ProposalAsk,
};

pub use assistant::{
    draft as assistant_draft, providers_topic_with, topic as assistant_topic, DRAFT_ACTION,
    PROVIDERS_ACTION, SENDER_ACTION,
};
pub use finish::watch::{
    check_steps as watch_check_steps, decide as watch_decide, run as run_watch_job,
    run_takeout as run_watch_takeout_job, set_stopped as watch_set_stopped,
    should_check as watch_should_check, takeout_steps as watch_takeout_steps, tick as watch_tick,
    Watch, WatchMode, WatchProblem, WatchSender, FILE_KEY as WATCH_FILE_KEY,
};
pub use finish::{retire, set_backup, view as finish_view, BackupState, Finish, RetireChoice};
pub use freeorbit_plugin_api::JourneyStatus;
pub use gmail_imap::{
    connect as gmail_imap_connect, disconnect as gmail_imap_disconnect, read as gmail_imap_read,
    recount as gmail_imap_recount, view as gmail_imap_view, GmailFolder, GmailImap,
    SignIn as GmailSignIn, HOST_ID as GMAIL_IMAP_HOST_ID, JOB_KIND as GMAIL_IMAP_JOB_KIND,
};
pub use mail::day::Clock;
pub use moving::copy::run::run as run_copy_job;
pub use moving::copy::{
    accept as copy_accept, begin as copy_begin, connect as copy_connect, count as copy_count,
    disconnect as copy_disconnect, view as copy_view, CopyFolder, CopyView, FolderState,
    HOST_ID as COPY_HOST_ID, JOB_KIND as COPY_JOB_KIND, JOB_TITLE as COPY_JOB_TITLE,
};
pub use moving::review::{
    forward_step, set_mark as review_mark, Forward, ForwardStep, Mark, Review, ReviewRow,
};
pub use moving::run as run_move_job;
pub use moving::view::state as move_state;
pub use moving::{
    accept as move_accept, begin_save as move_begin_save, choose as move_choose,
    choose_all_folders as move_choose_all_folders, mark as move_mark, set_count as move_set_count,
    CheckResult, CheckRow, Choice, ItemState, ItemStatus, MoveItem, MoveProvider, MoveState,
    JOB_PART as MOVE_JOB_PART,
};
pub use provider::choice::{
    pick_provider, pick_provider_with, provider_choice, provider_choice_with, ProviderChoice,
    ProviderRow,
};
pub use provider::providers::MailCopy;
pub use provider::providers::{parse as parse_providers, Catalog as ProviderCatalog};
pub use provider::setup::{
    check_address, setup, setup_with, use_address, use_address_with, NewAddress, Setup, UseAddress,
};
pub use services::catalog::{
    is_web_address, parse_files as parse_service_files, shipped as shipped_catalog, Catalog,
    Category, GuideBody, GuideLink, GuideSection, GuideSource,
};
pub use services::catalog::{Service, TaskGuide, TaskId};
pub use services::checklist::{
    add_service, remove_service, set_status, split_service, AddedService, ServiceStatus,
};
pub use services::export::{export_checklist, write_checklist, TARGET as EXPORT_TARGET};
pub use services::guide::{
    add_task, add_task_with, clear_guide, clear_guide_with, remove_task, remove_task_with,
    rename_task, rename_task_with, save_guide, save_guide_with, service_guide, service_guide_with,
    suggested_task, web_address, GuideState, GuideTab, OurTask, OwnGuide, ServiceGuide,
};
pub use services::guide_proposal::{
    ask_with as guide_proposal_ask_with, subject_for as guide_subject, GUIDE_ACTION,
};
pub use services::guide_store::flags::{GuideFlag, GuideWhich};
pub use services::guides::check::{GuideCheckRow, GuideCheckTask};
pub use services::guides::list::{AddedTask, FindRow, FindWhy, FoundReviewRow, GuideLists};
pub use services::guides::request::TOOL_LINE as GUIDES_TOOL_LINE;
pub use services::guides::run::{
    start as start_guides_run, Started as GuidesStarted, JOB_KIND as GUIDES_JOB_KIND,
};
pub use services::guides::store::{
    RunKind as GuidesRunKind, RunState as GuidesRunState, RunTask as GuideRunTask,
    ServiceState as GuidesServiceState, TaskPicks as GuideTaskPicks,
};
pub use services::guides::view::{
    ask_delete_account as ask_guide_delete_account, discard as discard_found_guides, flag_guide,
    guides as guides_view, mark_checked as mark_guides_checked,
    mark_run_seen as mark_guides_run_seen, pick_task as pick_guide_task, running as guides_running,
    save_found_as_own, set_ticks as set_guide_ticks, stop as stop_guides_run,
    stop_cut_run as stop_cut_guides_run, unflag_guide, GuidePick, GuidesView,
    RunRow as GuidesRunRow, RunView as GuidesRunView,
};
pub use services::placement::{
    move_category, move_service, place, reset_order, set_category, suggest as suggest_category,
    CategoryOption, CategorySource, Classified, ListOrder,
};
pub use services::scan::{
    clear as clear_scan, for_list as scan_for_list, read as read_scan, read_in as read_scan_in,
    seen as service_seen, status as scan_status, FoundService, ScanPhase, ScanStatus,
    JOB_KIND as SCAN_JOB_KIND, JOB_PART as SCAN_JOB_PART, JOB_TITLE as SCAN_JOB_TITLE,
};
#[cfg(feature = "dev-catalog")]
pub use services::ship::{
    ship_list, ship_panel_tasks, ship_preview, ship_write, ShipChange, ShipPreview, ShipRow,
    ShipShown, ShipSource, ShipWritten, SERVICES_FOLDER, SHIP_TARGET,
};
pub use services::suggest::request::TOOL_LINE as SUGGEST_TOOL_LINE;
pub use services::suggest::{
    confirm as confirm_suggestions, preview as suggest_preview, start as start_suggest,
    SuggestPreview, SuggestService, JOB_KIND as SUGGEST_JOB_KIND, JOB_TITLE as SUGGEST_JOB_TITLE,
};
pub use shell::{
    copy_start_steps, drop_archive_steps, forget_archive_steps, move_save_steps, move_view,
    read_archive_steps, read_new_files_steps, start_scan_steps, tell_send_steps, MoveView,
};
pub use takeout::archive::Snapshot as TakeoutSnapshot;
pub use takeout::chosen::{
    files_added as takeout_files_added, keep_mail_steps as keep_takeout_mail_steps,
    remove_steps as remove_takeout_file_steps, replace_mail_steps as replace_takeout_mail_steps,
    retired_steps as retired_takeout_file_steps,
};
pub use takeout::{
    clear as clear_takeout, inspect as inspect_takeout, read as read_takeout,
    status as prepare_status, summary as takeout_summary, ChosenFile, FilesAdded,
    OfferedArchiveFile, PrepareStatus, ReadPhase, ReplaceAsk, TakeoutSummary, FILE_KEY, JOB_KIND,
    JOB_PART, JOB_TITLE,
};
pub use tell::{
    finish_without as tell_finish_without, mark_told as tell_mark_told, message as tell_message,
    message_refused as tell_message_refused, pick as tell_pick, pick_all as tell_pick_all,
    run as run_tell_job, set_message as tell_set_message, state as tell_state,
    summary as tell_summary, to_send as tell_to_send, use_draft as tell_use_draft,
    use_template as tell_use_template, Outcome as TellOutcome, Person as TellPerson, Tell,
    TellMessage, TellSummary, HOST_ID as TELL_HOST_ID, JOB_KIND as TELL_JOB_KIND,
    JOB_PART as TELL_JOB_PART, JOB_TITLE as TELL_JOB_TITLE,
};

/// This plugin's id, as in its manifest.toml. Everything that names the plugin uses it.
pub const ID: &str = "uplink";

const MANIFEST: &str = include_str!("../../manifest.toml");

#[derive(Debug, Default)]
pub struct Uplink;

impl Uplink {
    pub fn new() -> Self {
        Self
    }
}

impl Plugin for Uplink {
    fn manifest(&self) -> &Manifest {
        static PARSED: OnceLock<Manifest> = OnceLock::new();
        PARSED.get_or_init(|| {
            Manifest::from_toml(MANIFEST).expect("plugins/uplink/manifest.toml is valid")
        })
    }

    fn instructions(&self) -> Option<&str> {
        Some(include_str!("../../data/assistant.md"))
    }

    fn assistant_topic(
        &self,
        ctx: &PluginContext,
        action_id: &str,
        subject: &str,
    ) -> Result<Option<AssistantTopic>, PluginError> {
        assistant::topic(ctx, action_id, subject)
    }

    fn assistant_draft(
        &self,
        ctx: &PluginContext,
        action_id: &str,
        _subject: &str,
    ) -> Result<Option<AssistantDraft>, PluginError> {
        assistant::draft(ctx, action_id)
    }

    fn assistant_proposal_ask(
        &self,
        ctx: &PluginContext,
        action_id: &str,
        subject: &str,
    ) -> Result<Option<ProposalAsk>, PluginError> {
        services::guide_proposal::ask(ctx, action_id, subject)
    }

    fn assistant_read_proposal(
        &self,
        ctx: &PluginContext,
        _action_id: &str,
        subject: &str,
        reply: &str,
        read: &[String],
    ) -> Result<Option<AssistantProposal>, PluginError> {
        services::guide_proposal::read(ctx, subject, reply, read)
    }

    fn assistant_save_proposal(
        &self,
        ctx: &PluginContext,
        _action_id: &str,
        subject: &str,
        reply: &str,
        read: &[String],
    ) -> Result<(), PluginError> {
        services::guide_proposal::save(ctx, subject, reply, read)
    }

    fn handover_offer(
        &self,
        ctx: &PluginContext,
        kind: &str,
    ) -> Result<Vec<HandoverItem>, PluginError> {
        services::handover::offer(ctx, kind)
    }

    fn run_step(&self, ctx: &PluginContext, step: &str) -> Result<(), PluginError> {
        shell::run_step(ctx, step)
    }

    fn migrations(&self) -> &'static [Migration] {
        migrations::MIGRATIONS
    }

    fn run_job(
        &self,
        ctx: &PluginContext,
        kind: &str,
        pause: &mut dyn FnMut() -> bool,
    ) -> Result<JobRun, PluginError> {
        if kind == takeout::JOB_KIND {
            return takeout::read(ctx, pause);
        }
        if kind == services::scan::JOB_KIND {
            return services::scan::read(ctx, pause);
        }
        if kind == gmail_imap::JOB_KIND {
            return gmail_imap::read(ctx, pause);
        }
        if kind == tell::JOB_KIND {
            return tell::run(ctx, pause);
        }
        if kind == moving::copy::JOB_KIND {
            return moving::copy::run::run(ctx, pause);
        }
        if kind == finish::watch::JOB_KIND {
            return finish::watch::run(ctx, pause);
        }
        if kind == finish::watch::TAKEOUT_JOB_KIND {
            return finish::watch::run_takeout(ctx, pause);
        }
        if kind == services::suggest::JOB_KIND {
            return services::suggest::run(ctx, pause);
        }
        if kind == services::guides::run::JOB_KIND {
            return services::guides::run::run(ctx, pause);
        }
        if kind.starts_with("move-") {
            return moving::run(ctx, kind, pause);
        }
        Err(PluginError::Other(format!("no job of kind {kind}")))
    }

    fn tick_every(&self) -> Option<Duration> {
        Some(finish::watch::CHECK_EVERY)
    }

    fn tick(
        &self,
        ctx: &PluginContext,
        jobs: &[JobSnapshot],
    ) -> Result<Vec<CoreStep>, PluginError> {
        // Files a replaced mail retired are forgotten (D-GM-166).
        let mut steps = takeout::chosen::retired_steps(ctx)?;
        steps.extend(finish::watch::tick(ctx, jobs)?);
        Ok(steps)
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
        vec![Arc::new(Uplink::new())],
        Arc::new(MemorySecrets::default()),
    )
    .unwrap();
    core.install(ID, &[]).unwrap();
    (dir, core)
}

/// A fixture file the test-data tool wrote, in `plugins/uplink/testdata/fixtures` (D-APP-184).
#[cfg(test)]
pub(crate) fn fixture(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../testdata/fixtures")
        .join(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_is_valid() {
        let manifest = Uplink::new().manifest().clone();
        assert_eq!(manifest.id, ID);
        assert_eq!(manifest.story_prefix, "GM");
    }

    #[test]
    fn a_new_journey_is_not_started() {
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        assert_eq!(ctx.journey_status().unwrap(), JourneyStatus::NotStarted);
        assert_eq!(ctx.start_journey().unwrap(), JourneyStatus::InProgress);
        assert_eq!(ctx.start_journey().unwrap(), JourneyStatus::InProgress);
    }

    #[test]
    fn a_tick_asks_for_nothing_while_the_mailbox_cannot_be_read() {
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        assert_eq!(
            Uplink::new().tick_every(),
            Some(Duration::from_secs(15 * 60))
        );
        assert_eq!(Uplink::new().tick(&ctx, &[]).unwrap(), Vec::new());
    }
}
