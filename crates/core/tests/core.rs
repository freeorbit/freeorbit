use std::sync::Arc;

use freeorbit_core::{
    storage, Accent, AppState, Appearance, Core, CoreError, Corners, Density, Font,
    LaunchWhenPaused, Look, LookName, MemorySecrets, Motion, Panels, PermissionError, Scheme,
    SecretStore, SetupStep, TestFolderSecrets, TextSize, TitleBar,
};
use freeorbit_plugin_api::{Capability, JobState, Plugin};

mod stand_ins;

use stand_ins::Sample;

fn sample() -> Arc<dyn Plugin> {
    Arc::new(
        Sample::new(
            r#"
            id = "sample"
            name = "Sample"
            version = "0.1.0"
            story_prefix = "SM"
            summary = "A sample plugin."

            [[ai_actions]]
            id = "explain"
            label = "Explain the sample"

            [[accounts]]
            id = "source"
            label = "Source mailbox"
            access = "read-only"

            [[hosts]]
            id = "server"
            reason = "Copy mail into the server you enter."
            user_entered = true

            [[hosts]]
            id = "fixed"
            reason = "A fixed server."
            host = "imap.example.com"
            "#,
        )
        .with_notes(),
    )
}

fn open(dir: &std::path::Path) -> Core {
    Core::open(dir, vec![sample()], Arc::new(MemorySecrets::default())).unwrap()
}

/// The app's quit calls close without dropping Core, and nothing is left
/// beside the database files (D-APP-157).
#[test]
fn close_leaves_no_wal_beside_the_databases() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    core.install("sample", &[]).unwrap();
    let app_db = storage::paths::app_db_path(dir.path());
    let wal = app_db.with_extension("sqlite-wal");
    assert!(wal.exists(), "the open database has a -wal");

    core.close();
    assert!(!wal.exists(), "close removes the -wal");
    assert!(
        !app_db.with_extension("sqlite-shm").exists(),
        "and the -shm"
    );
    std::mem::forget(core);

    let reopened = open(dir.path());
    assert!(
        reopened.plugins().unwrap()[0].installed,
        "what was written stays"
    );
}

#[test]
fn opening_twice_keeps_state() {
    let dir = tempfile::tempdir().unwrap();
    open(dir.path()).install("sample", &[]).unwrap();
    assert!(storage::paths::app_db_path(dir.path()).exists());

    let core = open(dir.path());
    let plugins = core.plugins().unwrap();
    assert!(plugins[0].installed);
    assert!(plugins[0].enabled);
}

#[test]
fn plugin_db_is_created_and_migrated() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    core.install("sample", &[]).unwrap();

    let ctx = core.context("sample").unwrap();
    ctx.with_db(|conn| {
        conn.execute("INSERT INTO notes (body) VALUES ('hello')", [])?;
        Ok(())
    })
    .unwrap();
    assert!(storage::paths::plugin_db_path(dir.path(), "sample").exists());

    drop(core);
    let core = open(dir.path());
    let count: i64 = core
        .context("sample")
        .unwrap()
        .with_db(|conn| Ok(conn.query_row("SELECT COUNT(*) FROM notes", [], |r| r.get(0))?))
        .unwrap();
    assert_eq!(count, 1);
}

#[test]
fn refuses_a_plugin_that_is_not_installed() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    let err = core.context("sample").err().unwrap();
    assert!(matches!(
        err,
        CoreError::Permission(PermissionError::NotInstalled(_))
    ));
}

#[test]
fn refuses_a_plugin_that_is_turned_off() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    core.install("sample", &[]).unwrap();
    core.set_enabled("sample", false).unwrap();
    let err = core.check("sample", &Capability::Storage).err().unwrap();
    assert!(matches!(
        err,
        CoreError::Permission(PermissionError::TurnedOff(_))
    ));
}

#[test]
fn refuses_an_undeclared_capability() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    core.install("sample", &[]).unwrap();
    assert!(core
        .check("sample", &Capability::Account("source".into()))
        .is_ok());
    let err = core
        .check("sample", &Capability::Host("imap".into()))
        .err()
        .unwrap();
    assert!(matches!(
        err,
        CoreError::Permission(PermissionError::NotDeclared { .. })
    ));
}

#[test]
fn refuses_an_unknown_plugin() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    let err = core.install("missing", &[]).err().unwrap();
    assert!(matches!(
        err,
        CoreError::Permission(PermissionError::UnknownPlugin(_))
    ));
}

#[test]
fn secrets_are_scoped_per_plugin() {
    let dir = tempfile::tempdir().unwrap();
    let secrets = Arc::new(MemorySecrets::default());
    let core = Core::open(dir.path(), vec![sample()], secrets.clone()).unwrap();
    core.install("sample", &[]).unwrap();

    let ctx = core.context("sample").unwrap();
    ctx.set_secret("app-password", "hunter2").unwrap();
    assert_eq!(
        ctx.secret("app-password").unwrap().as_deref(),
        Some("hunter2")
    );
    assert_eq!(
        secrets
            .get("freeorbit.sample", "app-password")
            .unwrap()
            .as_deref(),
        Some("hunter2")
    );
    ctx.delete_secret("app-password").unwrap();
    ctx.delete_secret("app-password").unwrap();
    assert_eq!(ctx.secret("app-password").unwrap(), None);
}

#[test]
fn a_fresh_install_has_everything_off() {
    // APP-39.2: a new install starts in the Freeorbit look (D-DS-164), with
    // its Amber accent (D-DS-203).
    let dir = tempfile::tempdir().unwrap();
    let state = open(dir.path()).app_state().unwrap();
    assert_eq!(
        state,
        AppState {
            privacy_accepted: false,
            assistant_on: false,
            appearance: Appearance::Dark,
            accent: Accent::Amber,
            look: Look {
                name: LookName::Freeorbit,
                scheme: Scheme::Breeze,
                density: Density::Comfortable,
                font: Font::Noto,
                text_size: TextSize::Normal,
                corners: Corners::Own,
                motion: Motion::System,
                panels: Panels::Glass,
                title_bar: TitleBar::Own,
            },
            launch_when_paused: LaunchWhenPaused::Ask,
            setup_step: None,
        }
    );
}

#[test]
fn the_setup_keeps_its_step_across_a_quit_and_ends_done() {
    // APP-46.12: quitting during the setup reopens it at the step left.
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    core.accept_privacy().unwrap();
    assert_eq!(
        core.set_setup_step(SetupStep::Updates).unwrap().setup_step,
        Some(SetupStep::Updates)
    );
    drop(core);
    let core = open(dir.path());
    assert_eq!(
        core.app_state().unwrap().setup_step,
        Some(SetupStep::Updates)
    );
    assert_eq!(
        core.set_setup_step(SetupStep::Done).unwrap().setup_step,
        Some(SetupStep::Done)
    );
    assert!(
        !core.app_state().unwrap().assistant_on,
        "the setup leaves AI off"
    );
}

/// Take an install back to schema 7, before the support card's columns, so
/// the next open runs migrations 0008 onward as an update would. Later
/// columns stay; replaying them works because 0010 rebuilds app_setting from
/// its own column list, so a later migration that makes a table or an index
/// needs this helper to drop it too.
fn back_to_schema_7(dir: &std::path::Path) {
    let db = rusqlite::Connection::open(storage::paths::app_db_path(dir)).unwrap();
    db.execute_batch(
        "ALTER TABLE app_setting DROP COLUMN is_support_notice_on;
         ALTER TABLE app_setting DROP COLUMN is_support_given;
         ALTER TABLE app_state DROP COLUMN first_run_at;
         ALTER TABLE app_state DROP COLUMN first_job_done_at;
         ALTER TABLE app_state DROP COLUMN support_not_now_at;
         PRAGMA user_version = 7;",
    )
    .unwrap();
}

/// Take an install back to schema 6, before the setup's column and the support
/// card's, so the next open runs migrations 0007 onward as an update would,
/// on `back_to_schema_7`'s terms.
fn back_to_schema_6(dir: &std::path::Path) {
    let db = rusqlite::Connection::open(storage::paths::app_db_path(dir)).unwrap();
    back_to_schema_7(dir);
    db.execute_batch("ALTER TABLE app_state DROP COLUMN setup_step; PRAGMA user_version = 6;")
        .unwrap();
}

#[test]
fn an_install_from_before_the_setup_is_marked_done() {
    // APP-46.1 (D-APP-145): an updated install never sees the setup.
    let dir = tempfile::tempdir().unwrap();
    open(dir.path()).accept_privacy().unwrap();
    back_to_schema_6(dir.path());
    assert_eq!(
        open(dir.path()).app_state().unwrap().setup_step,
        Some(SetupStep::Done)
    );
}

#[test]
fn a_fresh_install_from_before_the_setup_still_gets_it() {
    // APP-46.1: one that never passed the promise sees the setup after it.
    let dir = tempfile::tempdir().unwrap();
    drop(open(dir.path()));
    back_to_schema_6(dir.path());
    assert_eq!(open(dir.path()).app_state().unwrap().setup_step, None);
}

#[test]
fn the_launch_choice_is_remembered_and_reset_appearance_leaves_it() {
    // APP-11.6: Ask me by default, and a choice holds after a real quit.
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    let state = core
        .set_launch_when_paused(LaunchWhenPaused::Catalog)
        .unwrap();
    assert_eq!(state.launch_when_paused, LaunchWhenPaused::Catalog);

    drop(core);
    let again = open(dir.path());
    let state = again
        .set_launch_when_paused(LaunchWhenPaused::Resume)
        .unwrap();
    assert_eq!(state.launch_when_paused, LaunchWhenPaused::Resume);
    drop(again);
    let reopened = open(dir.path());
    assert_eq!(
        reopened.reset_appearance().unwrap().launch_when_paused,
        LaunchWhenPaused::Resume
    );
}

#[test]
fn the_look_is_remembered_and_reset_puts_every_appearance_choice_back() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    let fresh = core.app_state().unwrap();
    let look = Look {
        name: LookName::Breeze,
        scheme: Scheme::Sage,
        density: Density::Compact,
        font: Font::System,
        text_size: TextSize::Large,
        corners: Corners::Round,
        motion: Motion::Reduce,
        panels: Panels::Solid,
        title_bar: TitleBar::System,
    };
    // Not the defaults, so the reset below has something to put back.
    core.set_appearance(Appearance::Light, Accent::Violet)
        .unwrap();
    let state = core.set_look(&look).unwrap();
    assert_eq!(state.look, look);
    assert!(!state.assistant_on);

    drop(core);
    let again = open(dir.path());
    assert_eq!(again.app_state().unwrap().look, look);
    let reset = again.reset_appearance().unwrap();
    assert_eq!(reset, fresh);
}

#[test]
fn appearance_is_remembered_and_leaves_ai_and_plugin_data_alone() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    core.install("sample", &[]).unwrap();

    let state = core
        .set_appearance(Appearance::Light, Accent::Blue)
        .unwrap();
    assert_eq!(state.appearance, Appearance::Light);
    assert_eq!(state.accent, Accent::Blue);
    assert!(!state.assistant_on);
    assert!(core.plugins().unwrap()[0].installed);

    drop(core);
    let again = open(dir.path()).app_state().unwrap();
    assert_eq!(again.appearance, Appearance::Light);
    assert_eq!(again.accent, Accent::Blue);
    assert!(!again.assistant_on);
}

#[test]
fn the_data_folder_is_the_one_the_app_opened() {
    let dir = tempfile::tempdir().unwrap();
    let folder = open(dir.path()).data_folder().unwrap();
    assert_eq!(folder.path, dir.path().display().to_string());
    assert!(!folder.used_label.is_empty());
}

#[test]
fn accepting_privacy_survives_a_restart_and_leaves_ai_off() {
    let dir = tempfile::tempdir().unwrap();
    open(dir.path()).accept_privacy().unwrap();

    let state = open(dir.path()).app_state().unwrap();
    assert!(state.privacy_accepted);
    assert!(!state.assistant_on);
}

#[test]
fn declining_an_optional_ai_tool_still_installs_and_leaves_ai_off() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    core.install("sample", &["ai:explain"]).unwrap();

    let plugins = core.plugins().unwrap();
    assert!(plugins[0].installed);
    assert_eq!(plugins[0].declined_ai_actions, vec!["explain".to_string()]);
    assert!(!core.app_state().unwrap().assistant_on);
    assert!(storage::paths::plugin_db_path(dir.path(), "sample").exists());

    drop(core);
    let again = open(dir.path()).plugins().unwrap();
    assert_eq!(again[0].declined_ai_actions, vec!["explain".to_string()]);
}

#[test]
fn declining_a_required_line_does_not_install() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    let err = core
        .install("sample", &["ai:explain", "account:source"])
        .unwrap_err();
    assert!(matches!(err, CoreError::RequiredLine(_)));
    assert!(err.to_string().contains("Source mailbox is required"));

    let plugins = core.plugins().unwrap();
    assert!(!plugins[0].installed);
    assert!(plugins[0].declined_ai_actions.is_empty());
    assert!(!storage::paths::plugin_db_path(dir.path(), "sample").exists());
}

#[test]
fn an_unknown_permission_line_does_not_install() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    let err = core.install("sample", &["ai:missing"]).unwrap_err();
    assert!(matches!(err, CoreError::UnknownLine(_)));
    assert!(!core.plugins().unwrap()[0].installed);
}

#[test]
fn turning_a_plugin_off_keeps_its_data_and_refuses_commands() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    core.install("sample", &[]).unwrap();
    core.context("sample")
        .unwrap()
        .with_db(|conn| {
            conn.execute("INSERT INTO notes (body) VALUES ('kept')", [])?;
            Ok(())
        })
        .unwrap();

    core.set_enabled("sample", false).unwrap();
    let summary = &core.plugins().unwrap()[0];
    assert!(summary.installed);
    assert!(!summary.enabled);
    assert!(!summary.stored_label.is_empty());
    let err = core.context("sample").err().unwrap();
    assert!(matches!(
        err,
        CoreError::Permission(PermissionError::TurnedOff(_))
    ));

    core.set_enabled("sample", true).unwrap();
    let body: String = core
        .context("sample")
        .unwrap()
        .with_db(|conn| Ok(conn.query_row("SELECT body FROM notes", [], |row| row.get(0))?))
        .unwrap();
    assert_eq!(body, "kept");
    assert!(!core.app_state().unwrap().assistant_on);
}

#[test]
fn uninstall_keeps_the_folder_and_removes_the_keychain_entry() {
    let dir = tempfile::tempdir().unwrap();
    let secrets = Arc::new(MemorySecrets::default());
    let core = Core::open(dir.path(), vec![sample()], secrets.clone()).unwrap();
    core.install("sample", &[]).unwrap();
    let ctx = core.context("sample").unwrap();
    ctx.set_secret("app-password", "hunter2").unwrap();
    ctx.with_db(|conn| {
        conn.execute("INSERT INTO notes (body) VALUES ('stay')", [])?;
        Ok(())
    })
    .unwrap();
    drop(ctx);

    core.uninstall("sample", false).unwrap();
    let summary = &core.plugins().unwrap()[0];
    assert!(!summary.installed);
    assert!(!summary.enabled);
    assert!(!summary.stored_label.is_empty());
    assert_eq!(
        secrets.get("freeorbit.sample", "app-password").unwrap(),
        None
    );
    assert!(core.uninstall("sample", false).is_err());

    core.install("sample", &[]).unwrap();
    let body: String = core
        .context("sample")
        .unwrap()
        .with_db(|conn| Ok(conn.query_row("SELECT body FROM notes", [], |row| row.get(0))?))
        .unwrap();
    assert_eq!(body, "stay");
    assert!(!core.app_state().unwrap().assistant_on);
}

#[test]
fn uninstall_can_delete_the_folder_with_the_plugin() {
    let dir = tempfile::tempdir().unwrap();
    let secrets = Arc::new(MemorySecrets::default());
    let core = Core::open(dir.path(), vec![sample()], secrets.clone()).unwrap();
    core.install("sample", &[]).unwrap();
    core.context("sample")
        .unwrap()
        .set_secret("app-password", "hunter2")
        .unwrap();

    core.uninstall("sample", true).unwrap();
    assert!(core.plugins().unwrap()[0].stored_label.is_empty());
    assert!(!storage::paths::plugin_dir(dir.path(), "sample").exists());
    assert_eq!(
        secrets.get("freeorbit.sample", "app-password").unwrap(),
        None
    );
}

#[test]
fn delete_data_removes_the_folder_and_keeps_the_plugin_installed() {
    let dir = tempfile::tempdir().unwrap();
    let secrets = Arc::new(MemorySecrets::default());
    let core = Core::open(dir.path(), vec![sample()], secrets.clone()).unwrap();
    core.install("sample", &[]).unwrap();
    core.context("sample")
        .unwrap()
        .set_secret("app-password", "hunter2")
        .unwrap();
    core.set_enabled("sample", false).unwrap();

    core.delete_data("sample").unwrap();
    let summary = &core.plugins().unwrap()[0];
    assert!(summary.installed);
    assert!(!summary.enabled);
    assert!(summary.stored_label.is_empty());
    assert_eq!(
        secrets.get("freeorbit.sample", "app-password").unwrap(),
        None
    );

    core.set_enabled("sample", true).unwrap();
    let count: i64 = core
        .context("sample")
        .unwrap()
        .with_db(|conn| Ok(conn.query_row("SELECT COUNT(*) FROM notes", [], |row| row.get(0))?))
        .unwrap();
    assert_eq!(count, 0);
}

#[test]
fn delete_data_after_uninstall_removes_what_was_kept() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    core.install("sample", &[]).unwrap();
    core.uninstall("sample", false).unwrap();
    assert!(storage::paths::plugin_dir(dir.path(), "sample").exists());

    core.delete_data("sample").unwrap();
    assert!(!storage::paths::plugin_dir(dir.path(), "sample").exists());
    assert!(matches!(
        core.delete_data("sample").unwrap_err(),
        CoreError::Permission(PermissionError::NotInstalled(_))
    ));
}

#[test]
fn duplicate_plugin_ids_are_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let result = Core::open(
        dir.path(),
        vec![sample(), sample()],
        Arc::new(MemorySecrets::default()),
    );
    assert!(matches!(result, Err(CoreError::DuplicatePlugin(_))));
}

#[test]
fn journey_place_is_saved_and_cleared_with_the_data() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    core.install("sample", &[]).unwrap();
    assert_eq!(core.journey_place().unwrap(), None);

    let place = core
        .set_journey_place("sample", "prepare", "connect")
        .unwrap();
    assert_eq!(place.part, "prepare");
    assert_eq!(place.item, "connect");
    assert_eq!(core.journey_place().unwrap().unwrap().part, "prepare");

    core.set_enabled("sample", false).unwrap();
    assert_eq!(core.journey_place().unwrap(), None);
    assert!(matches!(
        core.set_journey_place("sample", "", "").unwrap_err(),
        CoreError::Permission(PermissionError::TurnedOff(_))
    ));

    core.set_enabled("sample", true).unwrap();
    assert_eq!(core.journey_place().unwrap().unwrap().item, "connect");

    core.uninstall("sample", false).unwrap();
    assert_eq!(core.journey_place().unwrap(), None);
    core.install("sample", &[]).unwrap();
    assert_eq!(core.journey_place().unwrap().unwrap().part, "prepare");

    core.delete_data("sample").unwrap();
    core.set_enabled("sample", true).unwrap();
    assert_eq!(core.journey_place().unwrap(), None);
}

#[test]
fn hidden_help_survives_restart_and_clears_with_the_plugin_data() {
    let dir = tempfile::tempdir().unwrap();
    {
        let core = open(dir.path());
        core.install("sample", &[]).unwrap();
        core.set_help_hidden("sample", "prepare.connect", true)
            .unwrap();
        assert_eq!(
            core.hidden_help("sample").unwrap(),
            vec!["prepare.connect".to_owned()]
        );
    }
    let core = open(dir.path());
    assert_eq!(
        core.hidden_help("sample").unwrap(),
        vec!["prepare.connect".to_owned()]
    );
    core.set_help_hidden("sample", "prepare.connect", false)
        .unwrap();
    assert!(core.hidden_help("sample").unwrap().is_empty());
    core.set_help_hidden("sample", "overview", true).unwrap();
    core.delete_data("sample").unwrap();
    core.set_enabled("sample", true).unwrap();
    assert!(core.hidden_help("sample").unwrap().is_empty());
}

// GM-01.13: a picked file moved or deleted is named, not an error, so the
// plugin can offer to pick it again or forget it; forgetting still works.
#[test]
fn a_picked_file_that_is_gone_is_named_as_missing() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    core.install("sample", &[]).unwrap();
    let ctx = core.context("sample").unwrap();
    let file = dir.path().join("takeout-001.zip");
    std::fs::write(&file, "x").unwrap();
    core.note_file("sample", "picked", &file).unwrap();
    assert!(!ctx.file("picked").unwrap().unwrap().missing);

    std::fs::remove_file(&file).unwrap();
    let gone = ctx.file("picked").unwrap().unwrap();
    assert!(gone.missing);
    assert_eq!(gone.name, "takeout-001.zip");
    assert_eq!(gone.bytes, 0);
    let err = ctx
        .open_entries("picked", &[gone.entry])
        .unwrap_err()
        .to_string();
    assert!(err.contains("no longer where you picked it"), "{err}");

    core.apply(
        "sample",
        &[freeorbit_plugin_api::CoreStep::ForgetFile {
            key: "picked".into(),
        }],
    )
    .unwrap();
    assert!(ctx.file("picked").unwrap().is_none());
}

#[test]
fn a_plugin_writes_only_where_the_user_chose() {
    use std::io::Write;
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    core.install("sample", &[]).unwrap();
    let ctx = core.context("sample").unwrap();
    assert!(ctx.create_file("out", false).is_err());

    let out = dir.path().join("saved.txt");
    core.note_save_target("sample", "out", &out, false).unwrap();
    ctx.create_file("out", false)
        .unwrap()
        .write_all(b"one\n")
        .unwrap();
    ctx.create_file("out", true)
        .unwrap()
        .write_all(b"two\n")
        .unwrap();
    ctx.commit_file("out").unwrap();
    assert_eq!(std::fs::read_to_string(&out).unwrap(), "one\ntwo\n");
    assert!(ctx.save_in_folder("out", "x.txt", |_| Ok(())).is_err());
    assert_eq!(
        core.save_target("sample", "out").unwrap(),
        Some(out.canonicalize().unwrap())
    );

    let folder = dir.path().join("folder");
    std::fs::create_dir(&folder).unwrap();
    core.note_save_target("sample", "folder", &folder, true)
        .unwrap();
    ctx.save_in_folder("folder", "a.ics", |_| Ok(())).unwrap();
    assert!(folder.join("a.ics").exists());
    for bad in ["../escape.ics", "sub/a.ics", "..", ""] {
        assert!(
            ctx.save_in_folder("folder", bad, |_| Ok(())).is_err(),
            "{bad}"
        );
    }
    assert!(ctx.create_file("folder", false).is_err());

    let missing = dir.path().join("nowhere").join("x.txt");
    assert!(core
        .note_save_target("sample", "out", &missing, false)
        .is_err());
}

/// A save is whole or not at all: the old target stays byte for byte until
/// a complete write replaces it, and a failed write leaves no `.part`
/// (R-GM-198, D-GM-102, D-DR-052).
#[test]
fn a_save_replaces_the_target_only_when_the_write_completes() {
    use freeorbit_plugin_api::{PluginContext, PluginError};
    use std::io::Write;
    type WriteStep = fn(&PluginContext) -> Result<(), PluginError>;
    /// Class, the target before, how the write goes, the target after.
    type Row = (
        &'static str,
        Option<&'static [u8]>,
        WriteStep,
        Option<&'static [u8]>,
    );
    let rows: &[Row] = &[
        (
            "A write that completes replaces the old file",
            Some(b"old"),
            |ctx| ctx.save_file("out", |out| Ok(out.write_all(b"new")?)),
            Some(b"new"),
        ),
        (
            "A write that fails partway keeps the old file",
            Some(b"old"),
            |ctx| {
                ctx.save_file("out", |out| {
                    out.write_all(b"ne")?;
                    Err(PluginError::Other("the disk is full".into()))
                })
            },
            Some(b"old"),
        ),
        (
            "A write dropped and discarded keeps the old file",
            Some(b"old"),
            |ctx| {
                ctx.create_file("out", false)?.write_all(b"ne")?;
                ctx.discard_file("out")
            },
            Some(b"old"),
        ),
        (
            "A failed write to a new file leaves no file",
            None,
            |ctx| {
                ctx.save_file("out", |out| {
                    out.write_all(b"ne")?;
                    Err(PluginError::Other("the disk is full".into()))
                })
            },
            None,
        ),
    ];
    for (class, before, write, after) in rows {
        let dir = tempfile::tempdir().unwrap();
        let core = open(dir.path());
        core.install("sample", &[]).unwrap();
        let ctx = core.context("sample").unwrap();
        let out = dir.path().join("saved.txt");
        if let Some(bytes) = before {
            std::fs::write(&out, bytes).unwrap();
        }
        core.note_save_target("sample", "out", &out, false).unwrap();
        let _ = write(&ctx);
        assert_eq!(std::fs::read(&out).ok().as_deref(), *after, "{class}");
        assert!(!dir.path().join("saved.txt.part").exists(), "{class}");
    }
}

#[test]
fn a_plugin_reads_back_only_the_server_the_user_approved() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    core.install("sample", &[]).unwrap();
    let ctx = core.context("sample").unwrap();
    assert_eq!(ctx.host("server").unwrap(), None);
    core.approve_host("sample", "server", " IMAP.Example.org. ", 993)
        .unwrap();
    let approved = ctx.host("server").unwrap().unwrap();
    assert_eq!(
        (approved.host.as_str(), approved.port),
        ("imap.example.org", 993)
    );
    core.approve_host("sample", "server", "imap.other.test", 143)
        .unwrap();
    assert_eq!(ctx.host("server").unwrap().unwrap().host, "imap.other.test");
    assert!(core
        .approve_host("sample", "fixed", "evil.test", 993)
        .is_err());
    assert!(core
        .approve_host("sample", "missing", "a.test", 993)
        .is_err());
    assert!(core
        .approve_host("sample", "server", "a b.test", 993)
        .is_err());
    assert!(core.approve_host("sample", "server", "a.test", 0).is_err());
}

#[test]
fn a_test_folder_keeps_its_secrets_apart() {
    let real = Arc::new(MemorySecrets::default());
    let test = TestFolderSecrets::new(
        real.clone(),
        std::path::Path::new("/tmp/freeorbit-test/data"),
    );
    test.set("freeorbit.sample", "pw", "test").unwrap();
    assert_eq!(real.get("freeorbit.sample", "pw").unwrap(), None);
    assert_eq!(
        test.get("freeorbit.sample", "pw").unwrap().as_deref(),
        Some("test")
    );
    real.set("freeorbit.sample", "pw", "real").unwrap();
    assert_eq!(
        test.get("freeorbit.sample", "pw").unwrap().as_deref(),
        Some("test")
    );
    let other = TestFolderSecrets::new(real.clone(), std::path::Path::new("/tmp/other"));
    assert_eq!(other.get("freeorbit.sample", "pw").unwrap(), None);
}

/// Wait for a job to leave the running state, up to a few seconds.
fn settled(core: &Core, kind: &str) -> JobState {
    for _ in 0..200 {
        let job = core
            .jobs()
            .unwrap()
            .into_iter()
            .find(|job| job.kind == kind);
        if let Some(job) = job.filter(|job| job.state != JobState::Running) {
            return job.state;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    JobState::Running
}

#[test]
fn a_panicking_job_fails_alone_and_the_next_job_still_runs() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    core.install("sample", &[]).unwrap();
    core.start_job("sample", "boom", "Boom", "part").unwrap();
    assert_eq!(settled(&core, "boom"), JobState::Failed);
    assert_eq!(
        first_job_done(dir.path()),
        None,
        "APP-47.3: a failed job does not count"
    );
    let failed = core
        .jobs()
        .unwrap()
        .into_iter()
        .find(|job| job.kind == "boom")
        .unwrap();
    assert!(failed.message.contains("internal error"));
    assert!(
        !failed.message.contains("a bad header"),
        "panic text stays out"
    );
    core.start_job("sample", "fine", "Fine", "part").unwrap();
    assert_eq!(settled(&core, "fine"), JobState::Done);
    assert!(
        first_job_done(dir.path()).is_some(),
        "APP-47.3: a job run to its end does"
    );
}

/// When the first job finished, as the support card reads it (APP-47.3).
fn first_job_done(dir: &std::path::Path) -> Option<u64> {
    let db = storage::open_app_db(dir).unwrap();
    storage::settings::get_instant(&db, storage::settings::FIRST_JOB_DONE).unwrap()
}

#[test]
fn the_support_card_starts_at_the_first_run_and_keeps_its_choices() {
    // APP-47.6: on for a new install; APP-47.5: given ends it, and Undo brings it back.
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    core.accept_privacy().unwrap();
    let state = core.support_state().unwrap();
    assert!(state.notice_on && !state.given);
    assert!(
        !state.due,
        "never in the first month, nor before a job finished"
    );
    assert!(core.set_support_given(true).unwrap().given);
    assert!(!core.set_support_ask_yearly(false).unwrap().notice_on);
    drop(core);
    let core = open(dir.path());
    let state = core.support_state().unwrap();
    assert!(state.given && !state.notice_on, "kept after a quit");
    assert!(!core.set_support_given(false).unwrap().given);
}

#[test]
fn the_support_card_is_due_a_month_after_the_first_run_once_a_job_finished() {
    // APP-47.3 and APP-47.4, with the first run and the job moved back 40 days.
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    core.accept_privacy().unwrap();
    let db = storage::open_app_db(dir.path()).unwrap();
    let day = 86_400;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    storage::settings::set_instant(&db, storage::settings::FIRST_RUN, now - 40 * day).unwrap();
    storage::settings::set_instant(&db, storage::settings::FIRST_JOB_DONE, now - 39 * day).unwrap();
    assert!(core.support_state().unwrap().due);
    assert!(!core.support_not_now().unwrap().due, "Not now waits a year");
}

#[test]
fn an_install_from_before_the_support_card_starts_its_month_at_the_update() {
    // D-APP-149: migration 0009 stamps the first run of an install that had passed the promise.
    let dir = tempfile::tempdir().unwrap();
    open(dir.path()).accept_privacy().unwrap();
    back_to_schema_7(dir.path());
    let core = open(dir.path());
    let db = rusqlite::Connection::open(storage::paths::app_db_path(dir.path())).unwrap();
    let first: Option<String> = db
        .query_row("SELECT first_run_at FROM app_state", [], |row| row.get(0))
        .unwrap();
    assert!(first.is_some());
    assert!(core.support_state().unwrap().notice_on);
}
