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
    add_service, remove_service, set_status, AddedService, ServiceStatus,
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
pub use services::guides::check::{GuideCheckRow, GuideCheckTask};
pub use services::guides::flags::{GuideFlag, GuideWhich};
pub use services::guides::list::{AddedTask, FindRow, FoundReviewRow, GuideLists};
pub use services::guides::request::TOOL_LINE as GUIDES_TOOL_LINE;
pub use services::guides::run::{
    start as start_guides_run, start_check as start_guide_check, Started as GuidesStarted,
    JOB_KIND as GUIDES_JOB_KIND,
};
pub use services::guides::store::{
    RunKind as GuidesRunKind, RunState as GuidesRunState, ServiceState as GuidesServiceState,
};
pub use services::guides::view::{
    ask_delete_account as ask_guide_delete_account, discard as discard_found_guides, flag_guide,
    guides as guides_view, mark_checked as mark_guides_checked,
    mark_run_seen as mark_guides_run_seen, running as guides_running, save_found_as_own,
    set_check_ticks as set_guide_check_ticks, set_ticks as set_guide_ticks,
    stop as stop_guides_run, stop_cut_run as stop_cut_guides_run, unflag_guide, GuidePick,
    GuidesView, RunRow as GuidesRunRow, RunView as GuidesRunView,
};
pub use services::placement::{
    move_category, move_service, place, reset_order, set_category, suggest as suggest_category,
    CategoryOption, Classified, ListOrder,
};
pub use services::scan::{
    clear as clear_scan, for_list as scan_for_list, read as read_scan, read_in as read_scan_in,
    seen as service_seen, status as scan_status, FoundService, ScanPhase, ScanStatus,
    JOB_KIND as SCAN_JOB_KIND, JOB_PART as SCAN_JOB_PART, JOB_TITLE as SCAN_JOB_TITLE,
};
#[cfg(feature = "dev-catalog")]
pub use services::ship::{ship_preview, ship_write, ShipPreview, SERVICES_FOLDER, SHIP_TARGET};
pub use shell::{
    copy_folders, copy_start_steps, drop_archive_steps, forget_archive_steps, move_save_steps,
    move_view, read_archive_steps, start_scan_steps, tell_send_steps, MoveView,
};
pub use takeout::archive::Snapshot as TakeoutSnapshot;
pub use takeout::{
    clear as clear_takeout, inspect as inspect_takeout, read as read_takeout,
    status as prepare_status, summary as takeout_summary, PrepareStatus, ReadPhase, TakeoutSummary,
    FILE_KEY, JOB_KIND, JOB_PART, JOB_TITLE,
};
pub use tell::{
    finish_without as tell_finish_without, mark_told as tell_mark_told,
    message_refused as tell_message_refused, pick as tell_pick, pick_all as tell_pick_all,
    run as run_tell_job, set_message as tell_set_message, state as tell_state,
    summary as tell_summary, to_send as tell_to_send, use_draft as tell_use_draft,
    use_template as tell_use_template, Outcome as TellOutcome, Person as TellPerson, Tell,
    TellSummary, HOST_ID as TELL_HOST_ID, JOB_KIND as TELL_JOB_KIND, JOB_PART as TELL_JOB_PART,
    JOB_TITLE as TELL_JOB_TITLE,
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
        finish::watch::tick(ctx, jobs)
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

/// A fixture file the test-data tool wrote.
#[cfg(test)]
pub(crate) fn fixture(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../tools/testdata/fixtures")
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

    #[test]
    fn the_list_is_the_snapshot_in_file_order_with_nothing_picked() {
        // GM-03.1, GM-03.2, GM-03.4
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        let choice = provider_choice(&ctx).unwrap();
        assert_eq!(choice.snapshot, "October 2026");
        assert_eq!(choice.picked_id, None);
        assert_eq!(
            choice
                .providers
                .iter()
                .map(|row| row.id.as_str())
                .collect::<Vec<_>>(),
            vec!["proton", "tuta", "mailfence", "zoho", "fastmail"]
        );
        for row in &choice.providers {
            for fact in [
                &row.privacy,
                &row.price,
                &row.domain,
                &row.encryption,
                &row.storage,
            ] {
                assert!(!fact.is_empty(), "{} is missing a fact", row.id);
            }
        }
    }

    #[test]
    fn picking_again_replaces_the_pick() {
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        let picked = pick_provider(&ctx, "mailfence").unwrap();
        assert_eq!(picked.picked_id.as_deref(), Some("mailfence"));
        let changed = pick_provider(&ctx, "zoho").unwrap();
        assert_eq!(changed.picked_id.as_deref(), Some("zoho"));
        assert_eq!(changed.providers.len(), 5);
    }

    #[test]
    fn an_unknown_provider_is_refused() {
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        assert!(pick_provider(&ctx, "no-such").is_err());
        assert_eq!(provider_choice(&ctx).unwrap().picked_id, None);
    }

    /// D-APP-079: how long a Takeout read takes to stop once paused, on an
    /// archive named by FREEORBIT_PERF_ARCHIVE (d27-huge, from
    /// `freeorbit-testdata generate uplink d27-huge`). Run by hand:
    /// `cargo test --release -p freeorbit-uplink time_a_paused_read -- --ignored --nocapture`.
    #[test]
    #[ignore = "timing: needs FREEORBIT_PERF_ARCHIVE"]
    fn time_a_paused_read() {
        use std::time::{Duration, Instant};
        let path = std::env::var("FREEORBIT_PERF_ARCHIVE").expect("FREEORBIT_PERF_ARCHIVE");
        let (_dir, core) = installed();
        core.note_file(ID, takeout::FILE_KEY, std::path::Path::new(&path))
            .unwrap();
        let ctx = core.context(ID).unwrap();
        let pause_at: u32 = std::env::var("FREEORBIT_PERF_PAUSE_AT")
            .map(|n| n.parse().unwrap())
            .unwrap_or(u32::MAX);
        let (mut calls, mut asked) = (0u32, None::<Instant>);
        let start = Instant::now();
        let run = takeout::read(&ctx, &mut || {
            calls += 1;
            if calls >= pause_at {
                asked.get_or_insert_with(Instant::now);
                return true;
            }
            false
        })
        .unwrap();
        let stopped = asked.map(|at| at.elapsed()).unwrap_or(Duration::ZERO);
        let domains: i64 = ctx
            .with_db(|conn| {
                Ok(conn.query_row("SELECT count(*) FROM takeout_domain", [], |r| r.get(0))?)
            })
            .unwrap_or(-1);
        println!(
            "read ran {:.1} s, {calls} pause checks, {domains} domains saved, {run:?}; pause to stop {} ms",
            start.elapsed().as_secs_f64(),
            stopped.as_millis()
        );
    }

    /// MOD-238: the Tell tab refetches only for the tables its useTell.ts
    /// lists, so `tell::state` must read no other. Every other table is
    /// renamed away, and the read still works, with an archive read and one
    /// without.
    #[test]
    fn the_tell_tab_watches_every_table_its_read_uses() {
        let source = include_str!("../../ui/src/pages/accounts/tell/useTell.ts");
        let start = source
            .find("const TELL_READS")
            .expect("TELL_READS in useTell.ts");
        let end = start + source[start..].find("];").unwrap();
        let watched: Vec<&str> = source[start..end].split('"').skip(1).step_by(2).collect();
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        let hidden: Vec<String> = ctx
            .with_db(|conn| {
                let mut stmt = conn.prepare(
                    "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'",
                )?;
                let names = stmt.query_map([], |row| row.get::<_, String>(0))?;
                Ok(names.collect::<Result<Vec<_>, _>>()?)
            })
            .unwrap()
            .into_iter()
            .filter(|table| !watched.contains(&table.as_str()))
            .collect();
        assert!(watched.contains(&"contact"), "{watched:?}");
        let hide = |on: bool| {
            ctx.with_db(|conn| {
                for table in &hidden {
                    let (from, to) = if on {
                        (table.clone(), format!("{table}_hidden"))
                    } else {
                        (format!("{table}_hidden"), table.clone())
                    };
                    conn.execute_batch(&format!("ALTER TABLE \"{from}\" RENAME TO \"{to}\""))?;
                }
                Ok(())
            })
            .unwrap()
        };
        hide(true);
        tell::state(&ctx, &[]).expect("an empty Tell reads only watched tables");
        hide(false);
        ctx.with_db(|conn| {
            conn.execute_batch(
                "INSERT INTO takeout_summary (id, messages, mailbox_bytes, contacts, calendars, service_estimate, missing)
                 VALUES (1, 7, 700, 1, 0, 1, '');
                 INSERT INTO contact (n, name, emails) VALUES (1, 'Ada Lane', 'ada@example.test');",
            )?;
            Ok(())
        })
        .unwrap();
        hide(true);
        tell::state(&ctx, &[]).expect("a filled Tell reads only watched tables");
    }

    /// PERF-030: how long the Tell tab's read takes at the contact budget
    /// (5,000, docs/app/hot-paths.md), half of them sent, and how much it
    /// sends. Run by hand:
    /// `cargo test -p freeorbit-uplink time_the_tell_state -- --ignored --nocapture`.
    #[test]
    #[ignore = "timing"]
    fn time_the_tell_state() {
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        ctx.with_db(|conn| {
            let tx = conn.unchecked_transaction()?;
            for n in 0..5_000 {
                let email = format!("person{n:04}@example.test");
                tx.execute(
                    "INSERT INTO contact (n, name, emails) VALUES (?1, ?2, ?3)",
                    freeorbit_plugin_api::rusqlite::params![n, format!("Person {n:04}"), email],
                )?;
                tx.execute("INSERT INTO tell_pick (email) VALUES (?1)", [&email])?;
                if n % 2 == 0 {
                    tx.execute(
                        "INSERT INTO tell_result (email, name, state, message) VALUES (?1, '', 'sent', '')",
                        [&email],
                    )?;
                }
            }
            tx.commit()?;
            Ok(())
        })
        .unwrap();
        let start = std::time::Instant::now();
        let mut bytes = 0;
        for _ in 0..10 {
            let tell = tell::state(&ctx, &[]).unwrap();
            bytes = serde_json::to_string(&tell).unwrap().len();
        }
        println!(
            "tell state at 5,000 contacts: {:?} each, {bytes} bytes",
            start.elapsed() / 10
        );
    }

    // GM-01.13: an archive moved after it was picked is named in the step's
    // status, which still loads, and a read says which file is gone.
    #[test]
    fn a_moved_archive_is_named_and_the_step_still_opens() {
        let (dir, core) = installed();
        let path = dir.path().join("takeout-001.zip");
        std::fs::write(&path, b"x").unwrap();
        core.note_file(ID, takeout::FILE_KEY, &path).unwrap();
        std::fs::remove_file(&path).unwrap();
        let ctx = core.context(ID).unwrap();
        let status = takeout::status(&ctx, None, None).unwrap();
        assert!(status.file_missing);
        assert_eq!(status.file_name.as_deref(), Some("takeout-001.zip"));
        let err = takeout::read(&ctx, &mut || false).unwrap_err().to_string();
        assert!(err.starts_with("takeout-001.zip is no longer"), "{err}");
    }

    // GM-01.5
    #[test]
    fn a_failed_read_leaves_no_summary() {
        let (dir, core) = installed();
        // A zip with no `Takeout/` folder: the reader's classes are in
        // takeout/archive.rs; this checks only that a failure keeps nothing.
        let path = dir.path().join("photos.zip");
        {
            use std::io::Write;
            let mut writer = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
            writer
                .start_file(
                    "Photos/IMG_0001.jpg",
                    zip::write::SimpleFileOptions::default(),
                )
                .unwrap();
            writer.write_all(b"\xFF\xD8\xFF\xD9").unwrap();
            writer.finish().unwrap();
        }
        core.note_file(ID, takeout::FILE_KEY, &path).unwrap();
        let ctx = core.context(ID).unwrap();
        let err = takeout::read(&ctx, &mut || false).unwrap_err();
        assert!(err.to_string().contains("does not look like"));
        assert!(takeout::summary(&ctx).unwrap().is_none());
    }

    #[test]
    fn a_pick_from_the_questionnaire_survives_the_migration() {
        use freeorbit_plugin_api::rusqlite::Connection;

        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(crate::migrations::MIGRATIONS[0])
            .unwrap();
        conn.execute_batch(crate::migrations::MIGRATIONS[1])
            .unwrap();
        conn.execute(
            "INSERT INTO provider_choice VALUES (1, 'strong', 'skip', 'skip', 'skip', 'skip', 'tuta')",
            [],
        )
        .unwrap();
        conn.execute_batch(crate::migrations::MIGRATIONS[2])
            .unwrap();
        let picked: String = conn
            .query_row(
                "SELECT provider_id FROM provider_pick WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(picked, "tuta");
    }
}
