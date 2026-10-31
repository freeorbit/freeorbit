//! De-Google Gmail. Stories are `GM-` in `docs/plugins/degoogle-gmail/`.

mod finish;
mod gmail_imap;
mod imap;
mod mail {
    pub(crate) mod headers;
    pub(crate) mod limits;
    pub(crate) mod mbox;
}
mod moving;
mod provider {
    pub(crate) mod choice;
    pub(crate) mod providers;
    pub(crate) mod setup;
}
mod services {
    pub(crate) mod catalog;
    pub(crate) mod checklist;
    pub(crate) mod export;
    pub(crate) mod guide;
    pub(crate) mod placement;
    pub(crate) mod scan;
}
mod shell;
mod takeout;
mod tell;

use std::sync::OnceLock;
use std::time::Duration;

use dealphabet_plugin_api::rusqlite::OptionalExtension;
use dealphabet_plugin_api::{
    CoreStep, JobRun, JobSnapshot, Manifest, Migration, Plugin, PluginContext, PluginError,
};
use serde::{Deserialize, Serialize};
use specta::Type;

pub use finish::watch::{
    check_steps as watch_check_steps, decide as watch_decide, run as run_watch_job,
    run_takeout as run_watch_takeout_job, set_stopped as watch_set_stopped,
    should_check as watch_should_check, takeout_steps as watch_takeout_steps, tick as watch_tick,
    Proposal, Watch, WatchMode, WatchProblem, FILE_KEY as WATCH_FILE_KEY,
};
pub use finish::{retire, set_backup, view as finish_view, BackupState, Finish, RetireChoice};
pub use gmail_imap::{
    connect as gmail_imap_connect, disconnect as gmail_imap_disconnect, read as gmail_imap_read,
    recount as gmail_imap_recount, view as gmail_imap_view, GmailFolder, GmailImap,
    SignIn as GmailSignIn, HOST_ID as GMAIL_IMAP_HOST_ID, JOB_KIND as GMAIL_IMAP_JOB_KIND,
};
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
    accept as move_accept, begin_save as move_begin_save, choose as move_choose, mark as move_mark,
    set_count as move_set_count, CheckResult, CheckRow, Choice, ItemState, ItemStatus, MoveItem,
    MoveProvider, MoveState, JOB_PART as MOVE_JOB_PART,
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
    Category, GuideBody, GuideLink, GuideSection,
};
pub use services::checklist::{
    add_service, remove_service, set_status, AddedService, ServiceStatus,
};
pub use services::export::{export_checklist, write_checklist, TARGET as EXPORT_TARGET};
pub use services::guide::{
    clear_guide, clear_guide_with, save_guide, save_guide_with, service_guide, service_guide_with,
    web_address, GuideState, OwnGuide, ServiceGuide,
};
pub use services::placement::{
    move_category, move_service, place, reset_order, set_category, CategoryOption, Classified,
    ListOrder,
};
pub use services::scan::{
    clear as clear_scan, read as read_scan, status as scan_status, FoundService, ScanPhase,
    ScanStatus, JOB_KIND as SCAN_JOB_KIND, JOB_PART as SCAN_JOB_PART, JOB_TITLE as SCAN_JOB_TITLE,
};
pub use shell::{archive_jobs, copy_folders, move_view, ticked_folders, MoveView};
pub use takeout::archive::Snapshot as TakeoutSnapshot;
pub use takeout::{
    clear as clear_takeout, inspect as inspect_takeout, read as read_takeout,
    status as prepare_status, summary as takeout_summary, PrepareStatus, ReadPhase, TakeoutSummary,
    FILE_KEY, JOB_KIND, JOB_PART, JOB_TITLE,
};
pub use tell::{
    finish_without as tell_finish_without, mark_told as tell_mark_told, pick as tell_pick,
    pick_all as tell_pick_all, run as run_tell_job, set_message as tell_set_message,
    state as tell_state, to_send as tell_to_send, Outcome as TellOutcome, Person as TellPerson,
    Tell, HOST_ID as TELL_HOST_ID, JOB_KIND as TELL_JOB_KIND, JOB_PART as TELL_JOB_PART,
    JOB_TITLE as TELL_JOB_TITLE,
};

const MANIFEST: &str = include_str!("../../manifest.toml");

const MIGRATIONS: &[Migration] = &[
    "CREATE TABLE journey (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        status TEXT NOT NULL
    );",
    "CREATE TABLE provider_choice (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        privacy TEXT NOT NULL,
        price TEXT NOT NULL,
        domain TEXT NOT NULL,
        encryption TEXT NOT NULL,
        storage TEXT NOT NULL,
        provider_id TEXT
    );",
    "CREATE TABLE provider_pick (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        provider_id TEXT NOT NULL
    );
    INSERT INTO provider_pick (id, provider_id)
        SELECT 1, provider_id FROM provider_choice WHERE provider_id IS NOT NULL;
    DROP TABLE provider_choice;",
    "CREATE TABLE takeout_progress (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        messages INTEGER NOT NULL
    );
    CREATE TABLE takeout_domain (
        domain TEXT PRIMARY KEY
    );
    CREATE TABLE takeout_summary (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        messages INTEGER NOT NULL,
        mailbox_bytes INTEGER NOT NULL,
        contacts INTEGER NOT NULL,
        calendars INTEGER NOT NULL,
        service_estimate INTEGER NOT NULL,
        missing TEXT NOT NULL
    );",
    "CREATE TABLE scan_progress (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        messages INTEGER NOT NULL,
        finished INTEGER NOT NULL
    );
    CREATE TABLE found_service (
        organization TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        name_rank INTEGER NOT NULL,
        count INTEGER NOT NULL,
        earliest TEXT,
        latest TEXT,
        kinds TEXT NOT NULL
    );",
    "ALTER TABLE found_service ADD COLUMN domains TEXT NOT NULL DEFAULT '';
    ALTER TABLE found_service ADD COLUMN addresses TEXT NOT NULL DEFAULT '';
    CREATE TABLE service_placement (
        organization TEXT PRIMARY KEY,
        category TEXT NOT NULL
    );
    CREATE TABLE category_rank (
        category TEXT PRIMARY KEY,
        position INTEGER NOT NULL
    );
    CREATE TABLE service_rank (
        organization TEXT PRIMARY KEY,
        position INTEGER NOT NULL
    );",
    "CREATE TABLE service_status (
        organization TEXT PRIMARY KEY,
        status TEXT NOT NULL
    );",
    "CREATE TABLE added_service (
        organization TEXT PRIMARY KEY,
        name TEXT NOT NULL
    );",
    "CREATE TABLE own_guide (
        organization TEXT PRIMARY KEY,
        guide TEXT NOT NULL,
        ours_fingerprint TEXT NOT NULL
    );",
    "CREATE TABLE new_address (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        address TEXT NOT NULL,
        provider_id TEXT NOT NULL
    );",
    "CREATE TABLE takeout_folder_set (
        folders TEXT PRIMARY KEY,
        messages INTEGER NOT NULL
    );
    CREATE TABLE takeout_calendar (
        name TEXT PRIMARY KEY,
        events INTEGER NOT NULL
    );
    CREATE TABLE move_choice (
        kind TEXT NOT NULL,
        name TEXT NOT NULL,
        included INTEGER NOT NULL,
        PRIMARY KEY (kind, name)
    );
    CREATE TABLE move_item (
        item TEXT PRIMARY KEY,
        state TEXT NOT NULL,
        saved INTEGER NOT NULL
    );
    CREATE TABLE move_mail_progress (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        seen INTEGER NOT NULL,
        written INTEGER NOT NULL,
        bytes INTEGER NOT NULL
    );
    CREATE TABLE move_check (
        item TEXT PRIMARY KEY,
        typed INTEGER,
        accepted INTEGER NOT NULL
    );",
    "ALTER TABLE move_item ADD COLUMN provider_id TEXT;",
    "CREATE TABLE imap_account (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        user TEXT NOT NULL
    );
    CREATE TABLE imap_folder (
        gmail TEXT PRIMARY KEY,
        dest TEXT NOT NULL,
        new_folder INTEGER NOT NULL,
        state TEXT NOT NULL,
        copied INTEGER NOT NULL,
        turned_away INTEGER NOT NULL,
        message TEXT NOT NULL,
        counted INTEGER,
        accepted INTEGER NOT NULL
    );
    CREATE TABLE imap_progress (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        seen INTEGER NOT NULL
    );",
    "CREATE TABLE takeout_filter_file (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        present INTEGER NOT NULL
    );
    CREATE TABLE takeout_filter (
        n INTEGER PRIMARY KEY,
        criteria TEXT NOT NULL,
        action TEXT NOT NULL,
        forwards INTEGER NOT NULL
    );
    CREATE TABLE review_mark (
        kind TEXT NOT NULL,
        key TEXT NOT NULL,
        mark TEXT NOT NULL,
        PRIMARY KEY (kind, key)
    );
    CREATE TABLE forward_state (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        added INTEGER NOT NULL,
        confirmed INTEGER NOT NULL,
        turned_on INTEGER NOT NULL,
        keep_copy INTEGER NOT NULL
    );",
    "CREATE TABLE takeout_owner (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        address TEXT NOT NULL
    );
    CREATE TABLE contact (
        n INTEGER PRIMARY KEY,
        name TEXT NOT NULL,
        emails TEXT NOT NULL
    );
    CREATE TABLE tell_pick (
        email TEXT PRIMARY KEY
    );
    CREATE TABLE tell_message (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        subject TEXT NOT NULL,
        body TEXT NOT NULL
    );
    CREATE TABLE tell_result (
        email TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        state TEXT NOT NULL,
        message TEXT NOT NULL
    );
    CREATE TABLE tell_done (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        nobody INTEGER NOT NULL
    );",
    "CREATE TABLE watch_proposal (
        organization TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        count INTEGER NOT NULL,
        earliest TEXT,
        latest TEXT,
        kinds TEXT NOT NULL,
        domains TEXT NOT NULL,
        addresses TEXT NOT NULL,
        state TEXT NOT NULL
    );
    CREATE TABLE watch_state (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        stopped INTEGER NOT NULL,
        checked TEXT,
        forwarded INTEGER NOT NULL,
        problem TEXT,
        archive_read TEXT
    );
    CREATE TABLE finish_backup (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        state TEXT NOT NULL,
        day TEXT NOT NULL
    );
    CREATE TABLE finish_retire (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        choice TEXT NOT NULL,
        day TEXT NOT NULL
    );",
    "CREATE TABLE gmail_imap_account (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        user TEXT NOT NULL
    );
    CREATE TABLE gmail_imap_folder (
        n INTEGER PRIMARY KEY,
        name TEXT NOT NULL,
        count INTEGER NOT NULL
    );
    CREATE TABLE gmail_imap_message (
        id TEXT PRIMARY KEY,
        labels TEXT NOT NULL
    );
    CREATE TABLE archive_extras (
        id INTEGER PRIMARY KEY CHECK (id = 1)
    );",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum JourneyStatus {
    NotStarted,
    InProgress,
    Finished,
}

#[derive(Debug, Default)]
pub struct DegoogleGmail;

impl DegoogleGmail {
    pub fn new() -> Self {
        Self
    }
}

impl Plugin for DegoogleGmail {
    fn manifest(&self) -> &Manifest {
        static PARSED: OnceLock<Manifest> = OnceLock::new();
        PARSED.get_or_init(|| {
            Manifest::from_toml(MANIFEST).expect("plugins/degoogle-gmail/manifest.toml is valid")
        })
    }

    fn migrations(&self) -> &'static [Migration] {
        MIGRATIONS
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

pub fn journey_status(ctx: &PluginContext) -> Result<JourneyStatus, PluginError> {
    ctx.with_db(|conn| {
        let status: Option<String> = conn
            .query_row("SELECT status FROM journey WHERE id = 1", [], |row| {
                row.get(0)
            })
            .optional()?;
        Ok(match status.as_deref() {
            Some("in-progress") => JourneyStatus::InProgress,
            Some("finished") => JourneyStatus::Finished,
            _ => JourneyStatus::NotStarted,
        })
    })
}

/// Opening the plugin records the journey as in progress (APP-09).
/// A finished journey stays finished.
pub fn start_journey(ctx: &PluginContext) -> Result<JourneyStatus, PluginError> {
    ctx.with_db(|conn| {
        conn.execute(
            "INSERT INTO journey (id, status) VALUES (1, 'in-progress')
             ON CONFLICT(id) DO NOTHING",
            [],
        )?;
        Ok(())
    })?;
    journey_status(ctx)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use dealphabet_core::{Core, MemorySecrets};

    use super::*;

    #[test]
    fn manifest_is_valid() {
        let manifest = DegoogleGmail::new().manifest().clone();
        assert_eq!(manifest.id, "degoogle-gmail");
        assert_eq!(manifest.story_prefix, "GM");
    }

    #[test]
    fn a_new_journey_is_not_started() {
        let dir = tempfile::tempdir().unwrap();
        let core = Core::open(
            dir.path(),
            vec![Arc::new(DegoogleGmail::new())],
            Arc::new(MemorySecrets::default()),
        )
        .unwrap();
        core.install("degoogle-gmail", &[]).unwrap();
        let ctx = core.context("degoogle-gmail").unwrap();
        assert_eq!(journey_status(&ctx).unwrap(), JourneyStatus::NotStarted);
        assert_eq!(start_journey(&ctx).unwrap(), JourneyStatus::InProgress);
        assert_eq!(start_journey(&ctx).unwrap(), JourneyStatus::InProgress);
    }

    fn installed() -> (tempfile::TempDir, Core) {
        let dir = tempfile::tempdir().unwrap();
        let core = Core::open(
            dir.path(),
            vec![Arc::new(DegoogleGmail::new())],
            Arc::new(MemorySecrets::default()),
        )
        .unwrap();
        core.install("degoogle-gmail", &[]).unwrap();
        (dir, core)
    }

    #[test]
    fn a_tick_asks_for_nothing_while_the_mailbox_cannot_be_read() {
        let (_dir, core) = installed();
        let ctx = core.context("degoogle-gmail").unwrap();
        assert_eq!(
            DegoogleGmail::new().tick_every(),
            Some(Duration::from_secs(15 * 60))
        );
        assert_eq!(DegoogleGmail::new().tick(&ctx, &[]).unwrap(), Vec::new());
    }

    #[test]
    fn the_list_is_the_snapshot_in_file_order_with_nothing_picked() {
        let (_dir, core) = installed();
        let ctx = core.context("degoogle-gmail").unwrap();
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
        let ctx = core.context("degoogle-gmail").unwrap();
        let picked = pick_provider(&ctx, "mailfence").unwrap();
        assert_eq!(picked.picked_id.as_deref(), Some("mailfence"));
        let changed = pick_provider(&ctx, "zoho").unwrap();
        assert_eq!(changed.picked_id.as_deref(), Some("zoho"));
        assert_eq!(changed.providers.len(), 5);
    }

    #[test]
    fn an_unknown_provider_is_refused() {
        let (_dir, core) = installed();
        let ctx = core.context("degoogle-gmail").unwrap();
        assert!(pick_provider(&ctx, "no-such").is_err());
        assert_eq!(provider_choice(&ctx).unwrap().picked_id, None);
    }

    #[test]
    fn a_takeout_is_named_before_it_is_read_and_the_file_stays_put() {
        use std::io::Write;

        use zip::write::SimpleFileOptions;
        use zip::ZipWriter;

        let (dir, core) = installed();
        let path = dir.path().join("Takeout.zip");
        let mbox = "From a@shop.example.test Mon Oct 28 00:00:00 2026\nFrom: Shop <a@shop.example.test>\n\nHello\n";
        let vcf = "BEGIN:VCARD\nFN:A\nEND:VCARD\n";
        let ics = "BEGIN:VCALENDAR\nBEGIN:VEVENT\nSUMMARY:Meet\nEND:VEVENT\nEND:VCALENDAR\n";
        let mut cursor = std::io::Cursor::new(Vec::new());
        {
            let mut writer = ZipWriter::new(&mut cursor);
            for (name, body) in [
                ("Takeout/Mail/All mail Including Spam and Trash.mbox", mbox),
                ("Takeout/Contacts/All Contacts.vcf", vcf),
                ("Takeout/Calendar/Personal.ics", ics),
            ] {
                writer
                    .start_file(name, SimpleFileOptions::default())
                    .unwrap();
                writer.write_all(body.as_bytes()).unwrap();
            }
            writer.finish().unwrap();
        }
        std::fs::write(&path, cursor.into_inner()).unwrap();
        let before = std::fs::read(&path).unwrap();

        let noted = core
            .note_file("degoogle-gmail", takeout::FILE_KEY, &path)
            .unwrap();
        assert_eq!(noted.name, "Takeout.zip");
        assert!(noted.bytes > 0);
        let ctx = core.context("degoogle-gmail").unwrap();
        assert!(takeout::summary(&ctx).unwrap().is_none());

        assert_eq!(
            takeout::read(&ctx, &mut || false).unwrap(),
            dealphabet_plugin_api::JobRun::Finished
        );
        assert_eq!(std::fs::read(&path).unwrap(), before);
        let summary = takeout::summary(&ctx).unwrap().unwrap();
        assert_eq!(summary.messages, 1);
        assert_eq!(summary.contacts, 1);
        assert_eq!(summary.calendars, 1);
        assert_eq!(summary.service_estimate, 1);
        assert!(summary.missing.is_empty());
        assert!(!format!("{summary:?}").contains("Hello"));
        assert!(!format!("{summary:?}").contains("shop.example.test"));

        takeout::clear(&ctx).unwrap();
        core.forget_file("degoogle-gmail", takeout::FILE_KEY)
            .unwrap();
        assert!(core
            .context("degoogle-gmail")
            .unwrap()
            .file(takeout::FILE_KEY)
            .unwrap()
            .is_none());
        assert!(takeout::summary(&core.context("degoogle-gmail").unwrap())
            .unwrap()
            .is_none());
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }

    #[test]
    fn a_failed_read_leaves_no_summary() {
        use std::io::Write;
        use zip::write::SimpleFileOptions;
        use zip::ZipWriter;

        let (dir, core) = installed();
        let path = dir.path().join("notes.zip");
        let mut cursor = std::io::Cursor::new(Vec::new());
        {
            let mut writer = ZipWriter::new(&mut cursor);
            writer
                .start_file("notes/hello.txt", SimpleFileOptions::default())
                .unwrap();
            writer.write_all(b"hello").unwrap();
            writer.finish().unwrap();
        }
        std::fs::write(&path, cursor.into_inner()).unwrap();
        core.note_file("degoogle-gmail", takeout::FILE_KEY, &path)
            .unwrap();
        let ctx = core.context("degoogle-gmail").unwrap();
        let err = takeout::read(&ctx, &mut || false).unwrap_err();
        assert!(err.to_string().contains("does not look like"));
        assert!(takeout::summary(&ctx).unwrap().is_none());
    }

    #[test]
    fn a_paused_read_resumes_without_counting_twice() {
        use std::io::Write;
        use zip::write::SimpleFileOptions;
        use zip::ZipWriter;

        let (dir, core) = installed();
        let path = dir.path().join("Takeout.zip");
        let mut mbox = String::new();
        for n in 1..=40 {
            mbox.push_str(&format!(
                "From s{n}@s{n}.example.test Mon Oct 28 00:00:00 2026\nFrom: S <s{n}@s{n}.example.test>\n\nHi\n\n"
            ));
        }
        let mut cursor = std::io::Cursor::new(Vec::new());
        {
            let mut writer = ZipWriter::new(&mut cursor);
            writer
                .start_file(
                    "Takeout/Mail/All mail Including Spam and Trash.mbox",
                    SimpleFileOptions::default(),
                )
                .unwrap();
            writer.write_all(mbox.as_bytes()).unwrap();
            writer.finish().unwrap();
        }
        std::fs::write(&path, cursor.into_inner()).unwrap();
        core.note_file("degoogle-gmail", takeout::FILE_KEY, &path)
            .unwrap();
        let ctx = core.context("degoogle-gmail").unwrap();
        let mut checks = 0u32;
        let paused = takeout::read(&ctx, &mut || {
            checks += 1;
            checks > 2
        })
        .unwrap();
        assert_eq!(paused, dealphabet_plugin_api::JobRun::Paused);
        let partial = takeout::summary(&ctx).unwrap();
        assert!(partial.is_none());
        assert_eq!(
            takeout::read(&ctx, &mut || false).unwrap(),
            dealphabet_plugin_api::JobRun::Finished
        );
        let summary = takeout::summary(&ctx).unwrap().unwrap();
        assert_eq!(summary.messages, 40);
        assert_eq!(summary.service_estimate, 40);
    }

    #[test]
    fn the_job_thread_finishes_the_read() {
        use std::io::Write;
        use zip::write::SimpleFileOptions;
        use zip::ZipWriter;

        let (dir, core) = installed();
        let path = dir.path().join("Takeout.zip");
        let mbox = "From a@shop.example.test Mon Oct 28 00:00:00 2026\nFrom: Shop <a@shop.example.test>\n\nHello\n";
        let mut cursor = std::io::Cursor::new(Vec::new());
        {
            let mut writer = ZipWriter::new(&mut cursor);
            writer
                .start_file(
                    "Takeout/Mail/All mail Including Spam and Trash.mbox",
                    SimpleFileOptions::default(),
                )
                .unwrap();
            writer.write_all(mbox.as_bytes()).unwrap();
            writer.finish().unwrap();
        }
        std::fs::write(&path, cursor.into_inner()).unwrap();
        core.note_file("degoogle-gmail", takeout::FILE_KEY, &path)
            .unwrap();
        core.start_job(
            "degoogle-gmail",
            takeout::JOB_KIND,
            takeout::JOB_TITLE,
            takeout::JOB_PART,
        )
        .unwrap();
        let ctx = core.context("degoogle-gmail").unwrap();
        let mut found = None;
        for _ in 0..100 {
            found = takeout::summary(&ctx).unwrap();
            if found.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let summary = found.expect("the job thread should finish the read");
        assert_eq!(summary.messages, 1);
        assert!(!format!("{summary:?}").contains("Hello"));
        let job = core
            .jobs()
            .unwrap()
            .into_iter()
            .find(|job| job.kind == takeout::JOB_KIND)
            .unwrap();
        assert_eq!(job.state, dealphabet_plugin_api::JobState::Done);
    }

    #[test]
    fn a_pick_from_the_questionnaire_survives_the_migration() {
        use dealphabet_plugin_api::rusqlite::Connection;

        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(MIGRATIONS[0]).unwrap();
        conn.execute_batch(MIGRATIONS[1]).unwrap();
        conn.execute(
            "INSERT INTO provider_choice VALUES (1, 'strong', 'skip', 'skip', 'skip', 'skip', 'tuta')",
            [],
        )
        .unwrap();
        conn.execute_batch(MIGRATIONS[2]).unwrap();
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

#[cfg(test)]
mod released_migrations {
    /// One fingerprint per migration already in someone's database. A
    /// migration is never edited, removed, or moved once listed here: a new
    /// one goes at the end of the list, and its fingerprint is added here.
    const RELEASED: &[&str] = &[
        "4c440bff398cd5b4",
        "c26a63679fe572e4",
        "ae9c11ddc849c8da",
        "f3d13c49eaf48947",
        "9e56e169a8dcb2f4",
        "a27dfa51a6dbf8b9",
        "1e7b28be27909813",
        "42011cbd64f5f4be",
        "f9185306b59a516d",
        "6fb62927fdf0aa19",
        "bccec26daa67d8f1",
        "a870cf7199d61e6a",
        "4d88e3a6824d198c",
        "2760f6bb023aa6e6",
        "91dbdf6cce8c4db6",
        "cf373bb71e5be671",
        "fe948456abad6389",
    ];

    fn fingerprint(text: &str) -> String {
        let mut hash = 0xcbf29ce484222325u64;
        for byte in text.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
        format!("{hash:016x}")
    }

    #[test]
    fn released_migrations_are_unchanged_and_in_order() {
        let now: Vec<String> = super::MIGRATIONS.iter().map(|m| fingerprint(m)).collect();
        assert!(
            now.len() >= RELEASED.len(),
            "a released migration was removed"
        );
        for (n, (got, want)) in now.iter().zip(RELEASED).enumerate() {
            assert_eq!(
                got, want,
                "migration {n} changed or moved. Add new ones at the end."
            );
        }
        assert_eq!(
            now.len(),
            RELEASED.len(),
            "a new migration is not fingerprinted yet. Add these to RELEASED: {:?}",
            &now[RELEASED.len()..]
        );
    }
}
