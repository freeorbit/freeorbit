//! Backup, restore, and moving the data folder (APP-18, APP-21).

use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::Arc;

use freeorbit_core::data_folder::location::{self, Located};
use freeorbit_core::{storage, Core, CoreError, MemorySecrets, SecretStore};
use freeorbit_plugin_api::{Plugin, MAX_TAR_RECORDS};
use rusqlite::Connection;

mod stand_ins;

use stand_ins::Sample;

const CANARY_SECRET: &str = "DLPH-CANARY-SECRET-1";
const PASSPHRASE: &str = "correct horse battery staple";

fn sample() -> Arc<dyn Plugin> {
    Arc::new(
        Sample::new(
            r#"
            id = "sample"
            name = "Sample"
            version = "0.1.0"
            story_prefix = "SM"
            summary = "A sample plugin."
            "#,
        )
        .with_notes(),
    )
}

fn open(dir: &Path, secrets: &Arc<MemorySecrets>) -> Core {
    Core::open(dir, vec![sample()], secrets.clone()).unwrap()
}

/// A folder with an installed plugin, a note, a kept file, and a place.
fn seeded(dir: &Path, secrets: &Arc<MemorySecrets>) -> Core {
    let core = open(dir, secrets);
    core.install("sample", &[]).unwrap();
    core.set_journey_place("sample", "move", "mail").unwrap();
    let ctx = core.context("sample").unwrap();
    ctx.set_secret("password", CANARY_SECRET).unwrap();
    ctx.with_db(|db| Ok(db.execute("INSERT INTO notes (body) VALUES ('kept')", [])?))
        .unwrap();
    fs::write(
        storage::paths::plugin_dir(dir, "sample").join("index.txt"),
        "kept",
    )
    .unwrap();
    core
}

fn note_count(dir: &Path) -> i64 {
    Connection::open(storage::paths::plugin_db_path(dir, "sample"))
        .unwrap()
        .query_row("SELECT COUNT(*) FROM notes", [], |row| row.get(0))
        .unwrap()
}

fn ready(default_dir: &Path) -> std::path::PathBuf {
    match location::locate(default_dir).unwrap() {
        Located::Ready(dir) => dir,
        Located::Missing(dir) => panic!("{} is missing", dir.display()),
    }
}

fn refused(result: Result<(), CoreError>) -> String {
    match result {
        Err(CoreError::Refused(text)) => text,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

#[cfg(unix)]
#[test]
fn a_backup_to_a_folder_it_cannot_write_names_that_folder() {
    use std::os::unix::fs::PermissionsExt;

    let data = tempfile::tempdir().unwrap();
    let files = tempfile::tempdir().unwrap();
    fs::set_permissions(files.path(), fs::Permissions::from_mode(0o555)).unwrap();
    let secrets = Arc::new(MemorySecrets::default());
    let text = refused(
        seeded(data.path(), &secrets).back_up(PASSPHRASE, &files.path().join("backup.age")),
    );
    fs::set_permissions(files.path(), fs::Permissions::from_mode(0o755)).unwrap();
    assert!(text.contains(&files.path().display().to_string()), "{text}");
    assert!(!text.contains("data folder"), "{text}");
}

#[test]
fn a_restore_on_a_fresh_install_brings_the_journey_back() {
    let old = tempfile::tempdir().unwrap();
    let new = tempfile::tempdir().unwrap();
    let files = tempfile::tempdir().unwrap();
    let backup = files.path().join("backup.age");
    let secrets = Arc::new(MemorySecrets::default());
    seeded(old.path(), &secrets)
        .back_up(PASSPHRASE, &backup)
        .unwrap();

    let fresh_keys = Arc::new(MemorySecrets::default());
    let core = open(new.path(), &fresh_keys);
    core.stage_restore(&backup, PASSPHRASE).unwrap();
    assert!(
        !storage::paths::plugin_db_path(new.path(), "sample").exists(),
        "nothing changes until the restart",
    );
    drop(core);

    assert_eq!(ready(new.path()), new.path());
    let core = open(new.path(), &fresh_keys);
    assert_eq!(note_count(new.path()), 1);
    let place = core.journey_place().unwrap().unwrap();
    assert_eq!((place.part.as_str(), place.item.as_str()), ("move", "mail"));
    assert!(core.last_backup().unwrap().is_some(), "that backup exists");
    // APP-21.4: the backup holds no key, and lists each one to connect again.
    let restored = core.take_restored().unwrap().unwrap();
    assert_eq!(restored.plugins, ["Sample"]);
    assert_eq!(restored.cloud_host, None);
    assert!(core.take_restored().unwrap().is_none(), "said once");
    // APP-46.1: a restored install keeps its settings, so the setup is not shown.
    assert_eq!(
        core.app_state().unwrap().setup_step,
        Some(freeorbit_core::SetupStep::Done)
    );
    assert_eq!(
        fs::read_to_string(storage::paths::plugin_dir(new.path(), "sample").join("index.txt"))
            .unwrap(),
        "kept"
    );
    let ctx = core.context("sample").unwrap();
    assert_eq!(
        ctx.secret("password").unwrap(),
        None,
        "the user signs in again"
    );
}

#[test]
fn a_restore_names_the_claude_key_and_drops_notes_of_keys_not_here() {
    // SEC-125: the app's own Claude key is named as Claude, never as a
    // plugin called app. SEC-127: Sign-ins then counts only what this
    // keychain holds.
    let old = tempfile::tempdir().unwrap();
    let new = tempfile::tempdir().unwrap();
    let files = tempfile::tempdir().unwrap();
    let backup = files.path().join("backup.age");
    let secrets = Arc::new(MemorySecrets::default());
    let core = seeded(old.path(), &secrets);
    secrets
        .set("freeorbit.app", "claude_api_key", "APPCANARY-claude-0001")
        .unwrap();
    Connection::open(storage::paths::app_db_path(old.path()))
        .unwrap()
        .execute(
            "INSERT INTO keychain_entry (plugin_id, secret_name) VALUES (NULL, 'claude_api_key')",
            [],
        )
        .unwrap();
    core.back_up(PASSPHRASE, &backup).unwrap();
    drop(core);

    let fresh_keys = Arc::new(MemorySecrets::default());
    let core = open(new.path(), &fresh_keys);
    core.stage_restore(&backup, PASSPHRASE).unwrap();
    drop(core);
    ready(new.path());
    let core = open(new.path(), &fresh_keys);
    let restored = core.take_restored().unwrap().unwrap();
    assert_eq!(restored.plugins, ["Sample"], "no plugin called app");
    assert!(restored.claude, "the Claude key is named");
    assert_eq!(
        core.sign_ins().unwrap().saved.len(),
        0,
        "none of them is in this keychain"
    );
}

#[test]
fn a_passphrase_has_12_characters_as_typed_in_nfc() {
    // APP-21.5, APP-21.6, D-APP-064: 12 code points of the NFC form, nothing
    // trimmed, and NFD of the same text opens the backup.
    let dir = tempfile::tempdir().unwrap();
    let files = tempfile::tempdir().unwrap();
    let backup = files.path().join("backup.age");
    let core = open(dir.path(), &Arc::new(MemorySecrets::default()));
    for short in [
        "",
        "elevenchars",
        "e\u{301}e\u{301}e\u{301}e\u{301}e\u{301}e\u{301}",
    ] {
        assert_eq!(
            refused(core.back_up(short, &backup)),
            "Use at least 12 characters.",
            "{short:?}"
        );
    }
    assert!(!backup.exists());
    core.back_up("elevenchars ", &backup).unwrap();
    refused(core.stage_restore(&backup, "elevenchars"));
    let composed = "\u{e9}".repeat(12);
    core.back_up(&composed, &backup).unwrap();
    core.stage_restore(&backup, &"e\u{301}".repeat(12)).unwrap();
}

#[test]
fn a_restore_cut_off_while_unpacking_leaves_the_old_data_and_its_place() {
    // APP-21.2, D-APP-065, D-APP-066: a restore stopped before its unpack is
    // complete leaves the live data whole; the data folder stays where it is.
    let dir = tempfile::tempdir().unwrap();
    let files = tempfile::tempdir().unwrap();
    let backup = files.path().join("backup.age");
    let secrets = Arc::new(MemorySecrets::default());
    let core = seeded(dir.path(), &secrets);
    core.back_up(PASSPHRASE, &backup).unwrap();
    core.stage_restore(&backup, PASSPHRASE).unwrap();
    drop(core);
    let pending = dir.path().join(".pending-restore");
    fs::remove_file(pending.join("READY")).unwrap();
    fs::write(storage::paths::app_db_path(&pending), "half").unwrap();

    assert_eq!(ready(dir.path()), dir.path());
    assert!(!pending.exists(), "the partial unpack is removed");
    assert_eq!(note_count(dir.path()), 1);
    let core = open(dir.path(), &secrets);
    assert!(core.take_restored().unwrap().is_none());
}

#[test]
fn a_backup_holds_no_password_and_shows_nothing_without_the_passphrase() {
    // APP-21.1, R-APP-37: no password or canary in the backup's bytes, and
    // nothing opens without the passphrase. Keys are listed by name only in
    // take_restored; the spend record is 37a's (D-APP-060).
    let dir = tempfile::tempdir().unwrap();
    let files = tempfile::tempdir().unwrap();
    let backup = files.path().join("backup.age");
    let secrets = Arc::new(MemorySecrets::default());
    let core = seeded(dir.path(), &secrets);
    core.back_up(PASSPHRASE, &backup).unwrap();
    assert!(core.last_backup().unwrap().is_some());
    assert!(!dir.path().join(".staging").exists());

    let bytes = fs::read(&backup).unwrap();
    assert!(bytes.starts_with(b"age-encryption.org"));
    let holds = |needle: &[u8]| bytes.windows(needle.len()).any(|part| part == needle);
    assert!(!holds(CANARY_SECRET.as_bytes()));
    assert!(!holds(b"SQLite format"));

    let unpacked = tempfile::tempdir().unwrap();
    let text = dump_plain(&backup, unpacked.path());
    assert!(!text.contains(CANARY_SECRET));
}

/// Unpack a backup with the staged restore, and return every file's bytes as text.
fn dump_plain(backup: &Path, dir: &Path) -> String {
    let secrets = Arc::new(MemorySecrets::default());
    let core = open(dir, &secrets);
    core.stage_restore(backup, PASSPHRASE).unwrap();
    drop(core);
    ready(dir);
    let mut text = String::new();
    collect(dir, &mut text);
    text
}

fn collect(dir: &Path, text: &mut String) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect(&path, text);
        } else {
            text.push_str(&String::from_utf8_lossy(&fs::read(path).unwrap()));
        }
    }
}

#[test]
fn a_wrong_passphrase_or_a_bad_file_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let files = tempfile::tempdir().unwrap();
    let backup = files.path().join("backup.age");
    let secrets = Arc::new(MemorySecrets::default());
    let core = seeded(dir.path(), &secrets);
    core.back_up(PASSPHRASE, &backup).unwrap();

    let text = refused(core.stage_restore(&backup, "wrong"));
    assert!(text.contains("passphrase"), "{text}");

    let junk = files.path().join("junk.age");
    fs::write(&junk, "this is not a backup").unwrap();
    refused(core.stage_restore(&junk, PASSPHRASE));

    let mut cut = fs::read(&backup).unwrap();
    cut.truncate(cut.len() / 2);
    let short = files.path().join("short.age");
    fs::write(&short, cut).unwrap();
    refused(core.stage_restore(&short, PASSPHRASE));

    assert!(!dir.path().join(".pending-restore").exists());
    drop(core);
    assert_eq!(ready(dir.path()), dir.path());
    assert_eq!(note_count(dir.path()), 1);
}

/// Encrypt an archive with the backup's format, for files a backup would not write.
fn seal(tar_bytes: Vec<u8>, path: &Path) {
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    gz.write_all(&tar_bytes).unwrap();
    let plain = gz.finish().unwrap();
    // A low work factor, as the app's own test backups use: see fast-backup-tests.
    let mut recipient = age::scrypt::Recipient::new(age::secrecy::SecretString::from(PASSPHRASE));
    recipient.set_work_factor(10);
    let encryptor =
        age::Encryptor::with_recipients(std::iter::once(&recipient as &dyn age::Recipient))
            .unwrap();
    let mut out = encryptor
        .wrap_output(fs::File::create(path).unwrap())
        .unwrap();
    out.write_all(&plain).unwrap();
    out.finish().unwrap();
}

#[test]
fn a_backup_that_reaches_outside_or_holds_a_link_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let files = tempfile::tempdir().unwrap();
    let secrets = Arc::new(MemorySecrets::default());
    let core = seeded(dir.path(), &secrets);

    let mut link = tar::Builder::new(Vec::new());
    let mut header = tar::Header::new_gnu();
    header.set_entry_type(tar::EntryType::Symlink);
    header.set_size(0);
    link.append_link(&mut header, "app.sqlite", "/etc/passwd")
        .unwrap();
    let path = files.path().join("link.age");
    seal(link.into_inner().unwrap(), &path);
    refused(core.stage_restore(&path, PASSPHRASE));

    let mut bytes = vec![0u8; 512];
    bytes[..12].copy_from_slice(b"../escape.tx");
    let mut raw = tar::Header::new_old();
    raw.as_mut_bytes().copy_from_slice(&bytes);
    raw.set_size(0);
    raw.set_entry_type(tar::EntryType::Regular);
    raw.set_cksum();
    let mut tar_bytes = raw.as_bytes().to_vec();
    tar_bytes.extend_from_slice(&[0u8; 1024]);
    let path = files.path().join("escape.age");
    seal(tar_bytes, &path);
    refused(core.stage_restore(&path, PASSPHRASE));
    assert!(!dir.path().join("../escape.tx").exists());
}

/// A tar holding one small file at this path, with an optional claimed size.
fn tar_with(path: &str, claimed_size: u64) -> Vec<u8> {
    let mut header = tar::Header::new_gnu();
    header.set_size(claimed_size);
    header.set_mode(0o755);
    header.set_path(path).unwrap();
    header.set_cksum();
    let mut bytes = header.as_bytes().to_vec();
    bytes.extend_from_slice(&[0u8; 1024]);
    bytes
}

#[test]
fn a_backup_can_hold_nothing_outside_the_data() {
    let dir = tempfile::tempdir().unwrap();
    let files = tempfile::tempdir().unwrap();
    let secrets = Arc::new(MemorySecrets::default());
    let core = seeded(dir.path(), &secrets);

    for path in [
        "models/runner/b12017/llama-server",
        "models/gemma-4-e4b/model.gguf",
        "location.txt",
        "move-done.txt",
        ".pending-restore/READY",
        "anything-else",
        "./models/runner/b12017/llama-server",
    ] {
        let backup = files.path().join("planted.age");
        seal(tar_with(path, 0), &backup);
        refused(core.stage_restore(&backup, PASSPHRASE));
        assert!(!dir.path().join(".pending-restore").exists(), "{path}");
    }
    assert!(!dir.path().join("models").exists());
    assert!(!dir.path().join("location.txt").exists());
}

#[test]
fn a_restore_moves_only_the_data_even_if_more_was_unpacked() {
    let dir = tempfile::tempdir().unwrap();
    let files = tempfile::tempdir().unwrap();
    let backup = files.path().join("backup.age");
    let secrets = Arc::new(MemorySecrets::default());
    let core = seeded(dir.path(), &secrets);
    core.back_up(PASSPHRASE, &backup).unwrap();
    core.stage_restore(&backup, PASSPHRASE).unwrap();
    drop(core);

    // Written by an app from before the check, or by hand.
    let pending = dir.path().join(".pending-restore");
    fs::create_dir(pending.join("models")).unwrap();
    fs::write(pending.join("models/planted"), "x").unwrap();
    fs::write(pending.join("location.txt"), "/somewhere/else").unwrap();

    assert_eq!(ready(dir.path()), dir.path());
    assert!(!dir.path().join("models").exists());
    assert!(!dir.path().join("location.txt").exists());
    assert_eq!(note_count(dir.path()), 1);
}

#[test]
fn a_restore_leaves_out_journal_files_a_backup_never_holds() {
    let dir = tempfile::tempdir().unwrap();
    let files = tempfile::tempdir().unwrap();
    let source = tempfile::tempdir().unwrap();
    let secrets = Arc::new(MemorySecrets::default());
    let core = seeded(dir.path(), &secrets);
    drop(seeded(source.path(), &secrets));

    // A backup with the journal files of another database added beside each one.
    let mut tar = tar::Builder::new(Vec::new());
    tar.append_path_with_name(storage::paths::app_db_path(source.path()), "app.sqlite")
        .unwrap();
    tar.append_path_with_name(
        storage::paths::plugin_db_path(source.path(), "sample"),
        "plugins/sample/plugin.sqlite",
    )
    .unwrap();
    let journals = [
        "app.sqlite-wal",
        "app.sqlite-shm",
        "app.sqlite-journal",
        "plugins/sample/plugin.sqlite-wal",
        "plugins/sample/plugin.sqlite-shm",
    ];
    for path in journals {
        let mut header = tar::Header::new_gnu();
        header.set_size(4);
        header.set_mode(0o644);
        tar.append_data(&mut header, path, &b"junk"[..]).unwrap();
    }
    let backup = files.path().join("journals.age");
    seal(tar.into_inner().unwrap(), &backup);

    core.stage_restore(&backup, PASSPHRASE).unwrap();
    let pending = dir.path().join(".pending-restore");
    // The read-only check may make the database's own empty journal files.
    for path in journals {
        let kept = fs::read(pending.join(path)).unwrap_or_default();
        assert_ne!(kept, b"junk", "{path}");
    }
    drop(core);
    assert_eq!(ready(dir.path()), dir.path());
    assert_eq!(note_count(dir.path()), 1);
}

#[test]
fn the_size_limit_counts_what_comes_out_of_the_archive() {
    let dir = tempfile::tempdir().unwrap();
    let files = tempfile::tempdir().unwrap();
    let backup = files.path().join("huge.age");
    let secrets = Arc::new(MemorySecrets::default());
    let core = seeded(dir.path(), &secrets);

    // A tiny file that claims nine gigabytes.
    seal(
        tar_with("plugins/huge.bin", 9 * 1024 * 1024 * 1024),
        &backup,
    );
    assert!(fs::metadata(&backup).unwrap().len() < 4096);
    refused(core.stage_restore(&backup, PASSPHRASE));
    assert!(!dir.path().join(".pending-restore").exists());
}

#[test]
fn a_backup_from_a_newer_app_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let files = tempfile::tempdir().unwrap();
    let secrets = Arc::new(MemorySecrets::default());
    let core = seeded(dir.path(), &secrets);
    let backup = files.path().join("backup.age");

    let newer = tempfile::tempdir().unwrap();
    let older_app = open(newer.path(), &secrets);
    older_app.install("sample", &[]).unwrap();
    drop(older_app);
    Connection::open(storage::paths::app_db_path(newer.path()))
        .unwrap()
        .pragma_update(None, "user_version", 999)
        .unwrap();
    open_unmigrated_backup(newer.path(), &backup);

    let text = refused(core.stage_restore(&backup, PASSPHRASE));
    assert!(text.contains("newer"), "{text}");
}

/// Pack a folder as a backup with no app open, as a newer app's would be.
fn open_unmigrated_backup(dir: &Path, backup: &Path) {
    let mut tar = tar::Builder::new(Vec::new());
    tar.append_path_with_name(storage::paths::app_db_path(dir), "app.sqlite")
        .unwrap();
    seal(tar.into_inner().unwrap(), backup);
}

/// A backup whose one file follows a PAX block of about `padding` bytes.
fn backup_with_pax_block(dir: &Path, backup: &Path, padding: usize) {
    let record = format!(" comment={}\n", "a".repeat(padding));
    let mut length = record.len();
    while length != record.len() + length.to_string().len() {
        length = record.len() + length.to_string().len();
    }
    let body = format!("{length}{record}");
    let mut header = tar::Header::new_gnu();
    header.set_entry_type(tar::EntryType::XHeader);
    header.set_size(body.len() as u64);
    header.set_path("pax").unwrap();
    header.set_cksum();
    let mut tar = tar::Builder::new(Vec::new());
    tar.append(&header, body.as_bytes()).unwrap();
    tar.append_path_with_name(storage::paths::app_db_path(dir), "app.sqlite")
        .unwrap();
    seal(tar.into_inner().unwrap(), backup);
}

#[test]
fn a_backup_with_a_tar_record_past_the_cap_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let files = tempfile::tempdir().unwrap();
    let secrets = Arc::new(MemorySecrets::default());
    let core = seeded(dir.path(), &secrets);
    let backup = files.path().join("pax.age");

    backup_with_pax_block(dir.path(), &backup, 4096);
    core.stage_restore(&backup, PASSPHRASE).unwrap();

    backup_with_pax_block(dir.path(), &backup, MAX_TAR_RECORDS as usize + 1);
    refused(core.stage_restore(&backup, PASSPHRASE));
}

#[test]
fn restoring_keeps_the_list_of_passwords_set_here() {
    let dir = tempfile::tempdir().unwrap();
    let files = tempfile::tempdir().unwrap();
    let backup = files.path().join("backup.age");
    let secrets = Arc::new(MemorySecrets::default());
    let core = open(dir.path(), &secrets);
    core.install("sample", &[]).unwrap();
    core.back_up(PASSPHRASE, &backup).unwrap();

    core.context("sample")
        .unwrap()
        .set_secret("later", CANARY_SECRET)
        .unwrap();
    core.stage_restore(&backup, PASSPHRASE).unwrap();
    drop(core);
    ready(dir.path());

    let core = open(dir.path(), &secrets);
    core.uninstall("sample", false).unwrap();
    assert_eq!(
        secrets
            .get(&freeorbit_core::service_name("sample"), "later")
            .unwrap(),
        None,
        "a key set after the backup is still cleared",
    );
}

#[test]
fn a_restore_interrupted_mid_swap_finishes_on_the_next_launch() {
    let dir = tempfile::tempdir().unwrap();
    let files = tempfile::tempdir().unwrap();
    let backup = files.path().join("backup.age");
    let secrets = Arc::new(MemorySecrets::default());
    let core = seeded(dir.path(), &secrets);
    core.back_up(PASSPHRASE, &backup).unwrap();
    core.stage_restore(&backup, PASSPHRASE).unwrap();
    drop(core);

    // The old data is aside, and one restored entry has already moved up.
    let pending = dir.path().join(".pending-restore");
    let replaced = dir.path().join(".replaced");
    fs::create_dir(&replaced).unwrap();
    for name in ["app.sqlite", "plugins"] {
        fs::rename(dir.path().join(name), replaced.join(name)).unwrap();
    }
    for name in ["app.sqlite-wal", "app.sqlite-shm"] {
        let _ = fs::remove_file(dir.path().join(name));
    }
    fs::rename(pending.join("READY"), pending.join("APPLYING")).unwrap();
    fs::rename(pending.join("plugins"), dir.path().join("plugins")).unwrap();

    ready(dir.path());
    assert_eq!(note_count(dir.path()), 1);
    assert!(!pending.exists());
    assert!(!replaced.exists());
}

#[test]
fn a_move_copies_switches_and_deletes_the_old_folder() {
    let home = tempfile::tempdir().unwrap();
    let default_dir = home.path().join("default");
    let target = home.path().join("disk/Freeorbit");
    let secrets = Arc::new(MemorySecrets::default());
    let core = seeded(&default_dir, &secrets);

    core.move_folder(&default_dir, &target).unwrap();
    assert_eq!(
        note_count(&default_dir),
        1,
        "the old folder waits for the restart"
    );
    drop(core);

    assert_eq!(ready(&default_dir), target);
    assert!(!storage::paths::app_db_path(&default_dir).exists());
    assert!(!storage::paths::plugin_dir(&default_dir, "sample").exists());
    assert!(default_dir.join("location.txt").exists());
    assert!(!default_dir.join("move-done.txt").exists());

    let core = open(&target, &secrets);
    assert_eq!(note_count(&target), 1);
    assert_eq!(
        core.data_folder().unwrap().path,
        target.display().to_string()
    );
    assert!(core.journey_place().unwrap().is_some());
    assert_eq!(
        core.context("sample")
            .unwrap()
            .secret("password")
            .unwrap()
            .as_deref(),
        Some(CANARY_SECRET),
    );
}

#[test]
fn a_move_can_go_on_to_another_folder_and_back_to_the_default() {
    let home = tempfile::tempdir().unwrap();
    let default_dir = home.path().join("default");
    let first = home.path().join("first");
    let second = home.path().join("second");
    let secrets = Arc::new(MemorySecrets::default());
    let core = seeded(&default_dir, &secrets);
    core.move_folder(&default_dir, &first).unwrap();
    drop(core);
    assert_eq!(ready(&default_dir), first);

    let core = open(&first, &secrets);
    core.move_folder(&default_dir, &second).unwrap();
    drop(core);
    assert_eq!(ready(&default_dir), second);
    assert!(!first.exists());

    let core = open(&second, &secrets);
    core.move_folder(&default_dir, &default_dir).unwrap();
    drop(core);
    assert_eq!(ready(&default_dir), default_dir);
    assert!(!second.exists());
    assert!(!default_dir.join("location.txt").exists());
    assert_eq!(note_count(&default_dir), 1);
}

#[test]
fn a_move_refuses_a_folder_it_should_not_use_and_stays_put() {
    let home = tempfile::tempdir().unwrap();
    let default_dir = home.path().join("default");
    let used = home.path().join("used");
    fs::create_dir(&used).unwrap();
    fs::write(used.join("mine.txt"), "someone's file").unwrap();
    let secrets = Arc::new(MemorySecrets::default());
    let core = seeded(&default_dir, &secrets);

    assert!(refused(core.move_folder(&default_dir, &used)).contains("empty"));
    refused(core.move_folder(&default_dir, &default_dir));
    refused(core.move_folder(&default_dir, &default_dir.join("inside")));
    refused(core.move_folder(&default_dir, home.path()));
    refused(core.move_folder(&default_dir, Path::new("relative/folder")));

    assert_eq!(
        fs::read_to_string(used.join("mine.txt")).unwrap(),
        "someone's file"
    );
    drop(core);
    assert_eq!(ready(&default_dir), default_dir);
}

#[test]
fn a_move_checks_the_folder_and_the_disk_before_copying() {
    // APP-18.7, D-APP-067, D-APP-068: a Freeorbit folder is offered and
    // nothing copies over it; the system's own entries count as empty; a
    // disk without room is refused.
    use freeorbit_core::data_folder::location::{MoveTarget, TEST_FREE_SPACE_FILE};
    let home = tempfile::tempdir().unwrap();
    let default_dir = home.path().join("default");
    let secrets = Arc::new(MemorySecrets::default());
    let core = seeded(&default_dir, &secrets);

    let other = home.path().join("other");
    drop(seeded(&other, &Arc::new(MemorySecrets::default())));
    assert_eq!(
        core.move_target(&default_dir, &other).unwrap(),
        MoveTarget::Freeorbit
    );
    refused(core.move_folder(&default_dir, &other));
    assert_eq!(note_count(&other), 1, "nothing copied over it");

    let disk = home.path().join("disk");
    fs::create_dir_all(disk.join("lost+found")).unwrap();
    fs::create_dir_all(disk.join(".Trash-1000")).unwrap();
    assert_eq!(
        core.move_target(&default_dir, &disk).unwrap(),
        MoveTarget::Ready
    );

    let full = home.path().join("full");
    fs::create_dir(&full).unwrap();
    fs::write(full.join(TEST_FREE_SPACE_FILE), "10").unwrap();
    let text = refused(
        core.move_folder(&default_dir, &full.join("Freeorbit"))
            .map(|_| ()),
    );
    assert!(text.contains("less free space"), "{text}");
    assert!(!full.join("Freeorbit").exists());
}

#[test]
fn a_move_cut_off_mid_copy_leaves_the_old_folder_and_removes_the_copy() {
    // APP-18.6, R-APP-42: the app quit during the copy, so the next launch
    // opens the old folder whole and removes the partial copy.
    let home = tempfile::tempdir().unwrap();
    let default_dir = home.path().join("default");
    let target = home.path().join("disk/Freeorbit");
    let secrets = Arc::new(MemorySecrets::default());
    drop(seeded(&default_dir, &secrets));
    fs::create_dir_all(target.join("plugins")).unwrap();
    fs::write(target.join("app.sqlite"), "half").unwrap();
    fs::write(target.join("mine.txt"), "kept").unwrap();
    fs::write(
        default_dir.join("moving-to.txt"),
        target.display().to_string(),
    )
    .unwrap();

    assert_eq!(ready(&default_dir), default_dir);
    assert!(!target.join("app.sqlite").exists());
    assert!(!target.join("plugins").exists());
    assert_eq!(fs::read_to_string(target.join("mine.txt")).unwrap(), "kept");
    assert!(!default_dir.join("moving-to.txt").exists());
    assert_eq!(note_count(&default_dir), 1);
}

#[test]
fn a_missing_folder_is_reported_and_not_recreated() {
    let home = tempfile::tempdir().unwrap();
    let default_dir = home.path().join("default");
    let target = home.path().join("disk");
    let secrets = Arc::new(MemorySecrets::default());
    let core = seeded(&default_dir, &secrets);
    core.move_folder(&default_dir, &target).unwrap();
    drop(core);
    assert_eq!(ready(&default_dir), target);

    let unplugged = home.path().join("unplugged");
    fs::rename(&target, &unplugged).unwrap();
    assert_eq!(
        location::locate(&default_dir).unwrap(),
        Located::Missing(target.clone())
    );
    assert!(!target.exists());

    let empty = home.path().join("empty");
    fs::create_dir(&empty).unwrap();
    refused(location::use_folder(&default_dir, &empty));

    location::use_folder(&default_dir, &unplugged).unwrap();
    assert_eq!(ready(&default_dir), unplugged);
    assert_eq!(note_count(&unplugged), 1);
}

#[test]
fn use_this_folder_keeps_the_sign_ins_the_folder_in_use_saved() {
    // SEC-126: a key saved with one folder stays in the keychain after Use
    // this folder, so the chosen folder notes it and Remove all finds it.
    let home = tempfile::tempdir().unwrap();
    let default_dir = home.path().join("default");
    let other = home.path().join("other");
    let secrets = Arc::new(MemorySecrets::default());
    drop(open(&other, &secrets));
    drop(seeded(&default_dir, &secrets));

    location::use_folder(&default_dir, &other).unwrap();
    assert_eq!(ready(&default_dir), other);
    let core = open(&other, &secrets);
    let saved = core.sign_ins().unwrap().saved;
    assert_eq!(saved.len(), 1, "the sample's password is still listed");
    assert_eq!(core.remove_sign_ins().unwrap().removed, 1);
    assert_eq!(secrets.get("freeorbit.sample", "password").unwrap(), None);
}

/// WebKit's own files, which sit beside the data in the default folder.
fn add_webkit_files(dir: &Path) {
    fs::create_dir_all(dir.join("WebKitCache")).unwrap();
    fs::write(dir.join("WebKitCache/entry"), "DLPH-WEBKIT").unwrap();
    fs::write(
        dir.join("hsts-storage.sqlite"),
        "DLPH-WEBKIT".repeat(100_000),
    )
    .unwrap();
}

#[test]
fn only_the_data_is_backed_up_moved_or_replaced() {
    let home = tempfile::tempdir().unwrap();
    let default_dir = home.path().join("default");
    let target = home.path().join("disk");
    let backup = home.path().join("backup.age");
    let secrets = Arc::new(MemorySecrets::default());
    let core = seeded(&default_dir, &secrets);
    let used = core.data_folder().unwrap().used_label;
    add_webkit_files(&default_dir);
    assert_eq!(core.data_folder().unwrap().used_label, used);

    core.back_up(PASSPHRASE, &backup).unwrap();
    let unpacked = tempfile::tempdir().unwrap();
    assert!(!dump_plain(&backup, unpacked.path()).contains("DLPH-WEBKIT"));

    core.stage_restore(&backup, PASSPHRASE).unwrap();
    drop(core);
    ready(&default_dir);
    assert!(default_dir.join("WebKitCache/entry").exists());
    assert!(default_dir.join("hsts-storage.sqlite").exists());
    assert_eq!(note_count(&default_dir), 1);

    let core = open(&default_dir, &secrets);
    core.move_folder(&default_dir, &target).unwrap();
    drop(core);
    assert_eq!(ready(&default_dir), target);
    assert!(default_dir.join("WebKitCache/entry").exists());
    assert!(!storage::paths::app_db_path(&default_dir).exists());
    assert!(!target.join("WebKitCache").exists());

    let core = open(&target, &secrets);
    core.move_folder(&default_dir, &default_dir).unwrap();
    drop(core);
    assert_eq!(ready(&default_dir), default_dir);
    assert!(default_dir.join("WebKitCache/entry").exists());
    assert_eq!(note_count(&default_dir), 1);
}

#[test]
fn a_stale_move_marker_never_deletes_the_live_folder() {
    let dir = tempfile::tempdir().unwrap();
    let secrets = Arc::new(MemorySecrets::default());
    drop(seeded(dir.path(), &secrets));
    fs::write(dir.path().join("move-done.txt"), "/some/other/place").unwrap();
    assert_eq!(ready(dir.path()), dir.path());
    assert_eq!(note_count(dir.path()), 1);
}

#[test]
fn a_restore_asks_again_and_forgets_a_tool_server_elsewhere() {
    let old = tempfile::tempdir().unwrap();
    let files = tempfile::tempdir().unwrap();
    let backup = files.path().join("backup.age");
    let secrets = Arc::new(MemorySecrets::default());
    let core = seeded(old.path(), &secrets);
    drop(core);
    let db = rusqlite::Connection::open(old.path().join("app.sqlite")).unwrap();
    db.execute_batch(
        "INSERT INTO tool_server (address) VALUES ('https://tools.example.test/mcp'),
             ('http://127.0.0.1:8931/mcp');
         INSERT INTO plugin_tool_use (plugin_id, use_id, permission)
             VALUES ('sample', 'search', 'allow');
         INSERT INTO plugin_tool_choice (plugin_id, use_id, tool_server_id, tool)
             SELECT 'sample', 'search', id, 'web' FROM tool_server
             WHERE address = 'https://tools.example.test/mcp';",
    )
    .unwrap();
    drop(db);
    let core = open(old.path(), &secrets);
    core.back_up(PASSPHRASE, &backup).unwrap();
    core.stage_restore(&backup, PASSPHRASE).unwrap();
    drop(core);
    assert_eq!(ready(old.path()), old.path());
    drop(open(old.path(), &secrets));
    let db = rusqlite::Connection::open(old.path().join("app.sqlite")).unwrap();
    let left: Vec<String> = db
        .prepare("SELECT address FROM tool_server")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(left, ["http://127.0.0.1:8931/mcp"]);
    let (permission, choices): (String, i64) = db
        .query_row(
            "SELECT permission, (SELECT count(*) FROM plugin_tool_choice) FROM plugin_tool_use",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!((permission.as_str(), choices), ("ask", 0));
}

#[test]
fn a_restore_starts_nothing_and_forgets_a_model_server_elsewhere() {
    let old = tempfile::tempdir().unwrap();
    let files = tempfile::tempdir().unwrap();
    let backup = files.path().join("backup.age");
    let secrets = Arc::new(MemorySecrets::default());
    let core = seeded(old.path(), &secrets);
    let job = core.start_job("sample", "copy", "Copying", "move").unwrap();
    core.pause_plugin_jobs("sample").unwrap();
    core.set_ollama_address("https://models.example.test")
        .unwrap();
    core.back_up(PASSPHRASE, &backup).unwrap();
    core.stage_restore(&backup, PASSPHRASE).unwrap();
    drop(core);

    assert_eq!(ready(old.path()), old.path());
    let core = open(old.path(), &secrets);
    assert!(core
        .jobs()
        .unwrap()
        .iter()
        .all(|snapshot| snapshot.id != job.id));
    assert_ne!(
        core.assistant_settings().unwrap().address,
        "https://models.example.test"
    );
}

#[cfg(unix)]
#[test]
fn the_data_folder_is_for_this_account_alone() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("data");
    let secrets = Arc::new(MemorySecrets::default());
    let _core = open(&folder, &secrets);
    let mode = fs::metadata(&folder).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o700);
}

#[test]
fn a_restore_forgets_a_server_elsewhere_so_no_password_follows_it() {
    // SEC-110: a backup may not pick where a password goes; a server off this
    // computer is entered again, one on it stays.
    let old = tempfile::tempdir().unwrap();
    let files = tempfile::tempdir().unwrap();
    let backup = files.path().join("backup.age");
    let secrets = Arc::new(MemorySecrets::default());
    let core = seeded(old.path(), &secrets);
    drop(core);
    let db = rusqlite::Connection::open(old.path().join("app.sqlite")).unwrap();
    db.execute_batch(
        "INSERT INTO approved_host (plugin_id, host_id, host, port)
             VALUES ('sample', 'new-mailbox-smtp', 'smtp.example.test', 465),
                    ('sample', 'new-mailbox-imap', '127.0.0.1', 3143);",
    )
    .unwrap();
    drop(db);
    let core = open(old.path(), &secrets);
    core.back_up(PASSPHRASE, &backup).unwrap();
    core.stage_restore(&backup, PASSPHRASE).unwrap();
    drop(core);
    assert_eq!(ready(old.path()), old.path());
    drop(open(old.path(), &secrets));
    let db = rusqlite::Connection::open(old.path().join("app.sqlite")).unwrap();
    let left: Vec<String> = db
        .prepare("SELECT host_id FROM approved_host ORDER BY host_id")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(left, ["new-mailbox-imap"]);
}
