//! Encrypted backup and restore (APP-21). A backup is a tar and gzip archive
//! of the data folder, encrypted with the age passphrase format. Credentials
//! are in the keychain, so they are never in it.
//!
//! A restore unpacks beside the live data, and the swap waits for the next
//! launch, when no database is open.

use std::fs::{self, File};
use std::io;
use std::iter;
use std::path::Path;

use age::secrecy::SecretString;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use freeorbit_plugin_api::cap_tar_records;
use rusqlite::{Connection, OpenFlags};
use tar::{Archive, EntryType};
use unicode_normalization::UnicodeNormalization;

use crate::ai::assistant::is_this_computer;

/// The scrypt work factor (2^10) for test backups only. age otherwise tunes it
/// to about a second on this computer.
#[cfg(feature = "fast-backup-tests")]
const TEST_WORK_FACTOR: u8 = 10;

#[cfg(all(feature = "fast-backup-tests", not(debug_assertions)))]
compile_error!("fast-backup-tests weakens backup passphrases and is for debug test builds only");

use crate::app::secrets::{saved_keys, service_name};
use crate::data_folder::copy::{
    copy_backed_up, is_backed_up_entry, is_sqlite_journal, schema_version, PENDING_RESTORE,
    REPLACED, STAGING,
};
use crate::error::CoreError;
use crate::{storage, storage::settings, Core};

/// A restore just finished: when its backup was made, and what to connect
/// again, since a backup holds no key or password (APP-21).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Restored {
    /// When the backup was made, as Unix seconds.
    pub made: u32,
    /// Each plugin with a password or key this computer does not have, by name.
    pub plugins: Vec<String>,
    /// The Claude key was saved, and is not on this computer (SEC-125).
    pub claude: bool,
    /// The cloud service's host, when its key is not on this computer.
    pub cloud_host: Option<String>,
}

/// Holds when the backup was made, as Unix seconds.
const STAMP_FILE: &str = "backup-made.txt";
/// Written once a restore is fully unpacked and checked.
const READY: &str = "READY";
/// Written once the old data is out of the way.
const APPLYING: &str = "APPLYING";
/// Limits on what a backup may unpack to, counted after decompression.
const MAX_UNPACKED_BYTES: u64 = 8 * 1024 * 1024 * 1024;
const MAX_ENTRIES: u64 = 200_000;

/// The fewest characters a passphrase may have (APP-21).
pub const MIN_PASSPHRASE: usize = 12;

/// The passphrase a backup is locked with: in NFC, so the same text typed on
/// another system opens it, and with nothing trimmed. It must have at least
/// 12 characters, counted in code points (D-APP-064).
pub fn backup_passphrase(typed: &str) -> Result<String, CoreError> {
    let passphrase = nfc(typed);
    if passphrase.chars().count() < MIN_PASSPHRASE {
        return Err(CoreError::Refused(format!(
            "Use at least {MIN_PASSPHRASE} characters."
        )));
    }
    Ok(passphrase)
}

/// A passphrase in NFC, the form a backup is locked and opened with.
fn nfc(text: &str) -> String {
    text.nfc().collect()
}

fn not_a_backup() -> CoreError {
    CoreError::Refused("This file is not a Freeorbit backup, or it is damaged.".into())
}

impl Core {
    /// Write an encrypted backup to `dest`. The file appears only when it is
    /// complete. A job left running comes back from its last checkpoint.
    pub fn back_up(&self, passphrase: &str, dest: &Path) -> Result<(), CoreError> {
        let passphrase = backup_passphrase(passphrase)?;
        let staging = self.data_dir.join(STAGING);
        let part = dest.with_extension("part");
        let result = write_archive(&self.data_dir, &staging, &passphrase, &part)
            .and_then(|()| Ok(fs::rename(&part, dest)?));
        let _ = fs::remove_dir_all(&staging);
        if result.is_err() {
            let _ = fs::remove_file(&part);
        }
        result?;
        settings::set_instant(
            &*self.app_db()?,
            settings::LAST_BACKUP,
            settings::now_seconds(),
        )
    }

    /// Unpack and check a backup. Nothing live changes here: the swap happens
    /// on the next launch, and the shell restarts the app straight after.
    pub fn stage_restore(&self, backup: &Path, passphrase: &str) -> Result<(), CoreError> {
        let pending = self.data_dir.join(PENDING_RESTORE);
        if pending.exists() {
            fs::remove_dir_all(&pending)?;
        }
        let passphrase = nfc(passphrase);
        let result = unpack_archive(backup, &passphrase, &pending)
            .and_then(|()| self.check_versions(&pending))
            .and_then(|()| Ok(File::create(pending.join(READY)).map(|_| ())?));
        if result.is_err() {
            let _ = fs::remove_dir_all(&pending);
        }
        result
    }

    /// Refuse a backup from a newer app, whose data this one cannot read.
    fn check_versions(&self, unpacked: &Path) -> Result<(), CoreError> {
        let app = storage::paths::app_db_path(unpacked);
        if !app.is_file() {
            return Err(not_a_backup());
        }
        check_version(&app, storage::app_migration_count())?;
        for plugin in &self.plugins {
            let db = storage::paths::plugin_db_path(unpacked, &plugin.manifest().id);
            if db.is_file() {
                check_version(&db, plugin.migrations().len())?;
            }
        }
        Ok(())
    }

    /// A restore that finished, once, for the dialog after the restart.
    pub fn take_restored(&self) -> Result<Option<Restored>, CoreError> {
        let db = self.app_db()?;
        let made = settings::get_instant(&db, settings::RESTORED_FROM)?;
        let Some(made) = made.and_then(|seconds| seconds.try_into().ok()) else {
            settings::clear(&db, settings::RESTORED_FROM)?;
            return Ok(None);
        };
        let saved = saved_keys(&db)?;
        let cloud_address = settings::cloud(&db)?.map(|(address, _)| address);
        drop(db);
        let (plugins, claude) = self.keys_to_enter_again(saved)?;
        let restored = Restored {
            made,
            plugins,
            claude,
            cloud_host: self.cloud_to_connect(cloud_address.as_deref()),
        };
        settings::clear(&*self.app_db()?, settings::RESTORED_FROM)?;
        Ok(Some(restored))
    }

    /// What to enter again after a restore: each plugin, by name, with a saved
    /// key this computer's keychain does not have, and whether the Claude key
    /// is one. The app's own keys are never a plugin; the cloud key is
    /// `cloud_to_connect`'s (SEC-125). A note of a key the keychain says is
    /// not here is dropped, so Sign-ins counts only what this keychain holds;
    /// one the keychain cannot read stays, and counts as missing (SEC-127).
    fn keys_to_enter_again(
        &self,
        saved: Vec<(String, String)>,
    ) -> Result<(Vec<String>, bool), CoreError> {
        let mut plugins = Vec::new();
        let mut claude = false;
        for (plugin_id, key) in saved {
            match self.secrets.get(&service_name(&plugin_id), &key) {
                Ok(Some(_)) => continue,
                Ok(None) => storage::plugins::remove_keychain_entry(
                    &*self.app_db()?,
                    storage::owner_of(&plugin_id),
                    &key,
                )?,
                Err(_) => {}
            }
            if storage::owner_of(&plugin_id).is_none() {
                claude |= key == crate::ai::claude::KEY_NAME;
                continue;
            }
            let name = self
                .plugins
                .iter()
                .find(|plugin| plugin.manifest().id == plugin_id)
                .map_or(plugin_id, |plugin| plugin.manifest().name.clone());
            if !plugins.contains(&name) {
                plugins.push(name);
            }
        }
        Ok((plugins, claude))
    }

    /// The cloud service's host when its key is not here, read the same way.
    fn cloud_to_connect(&self, address: Option<&str>) -> Option<String> {
        match self.cloud_service() {
            Ok(cloud) if cloud.connected => None,
            Ok(cloud) => cloud.host,
            Err(_) => address.and_then(crate::ai::assistant::address_host),
        }
    }

    /// When the last backup was made, as Unix seconds.
    pub fn last_backup(&self) -> Result<Option<u32>, CoreError> {
        let made = settings::get_instant(&*self.app_db()?, settings::LAST_BACKUP)?;
        Ok(made.and_then(|seconds| seconds.try_into().ok()))
    }
}

fn check_version(db: &Path, known: usize) -> Result<(), CoreError> {
    let conn = Connection::open_with_flags(db, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|_| not_a_backup())?;
    let version = schema_version(&conn).map_err(|_| not_a_backup())?;
    if version > known as i64 {
        return Err(CoreError::Refused(
            "This backup is from a newer version of Freeorbit. Update the app, then restore."
                .into(),
        ));
    }
    Ok(())
}

/// The refusal for a backup whose folder cannot be written to.
fn save_folder_refused(part: &Path) -> CoreError {
    let folder = part.parent().unwrap_or(part);
    CoreError::Refused(format!(
        "The backup could not be saved in {}. Choose a folder you can write to.",
        folder.display()
    ))
}

fn write_archive(
    data_dir: &Path,
    staging: &Path,
    passphrase: &str,
    part: &Path,
) -> Result<(), CoreError> {
    if staging.exists() {
        fs::remove_dir_all(staging)?;
    }
    copy_backed_up(data_dir, staging)?;
    fs::write(
        staging.join(STAMP_FILE),
        settings::now_seconds().to_string(),
    )?;

    #[allow(unused_mut)]
    let mut recipient = age::scrypt::Recipient::new(SecretString::from(passphrase));
    #[cfg(feature = "fast-backup-tests")]
    recipient.set_work_factor(TEST_WORK_FACTOR);
    let encryptor = age::Encryptor::with_recipients(iter::once(&recipient as &dyn age::Recipient))
        .map_err(|e| CoreError::Refused(format!("Could not lock the backup: {e}")))?;
    // Its own sentence, naming the chosen folder, so a folder the user cannot
    // write to never reads as a data-folder problem (CH-73, the GNOME pass).
    let file = File::create(part).map_err(|_| save_folder_refused(part))?;
    let sealed = encryptor
        .wrap_output(file)
        .map_err(|e| CoreError::Refused(format!("Could not lock the backup: {e}")))?;
    let mut tar = tar::Builder::new(GzEncoder::new(sealed, Compression::default()));
    tar.follow_symlinks(false);
    tar.append_dir_all(".", staging)?;
    let sealed = tar.into_inner()?.finish()?;
    sealed.finish()?.sync_all()?;
    Ok(())
}

/// Unpack into `dest`, refusing anything that is not a plain file or folder
/// and anything that would leave `dest`.
fn unpack_archive(backup: &Path, passphrase: &str, dest: &Path) -> Result<(), CoreError> {
    let decryptor = age::Decryptor::new(File::open(backup)?).map_err(|_| not_a_backup())?;
    if !decryptor.is_scrypt() {
        return Err(not_a_backup());
    }
    let identity = age::scrypt::Identity::new(SecretString::from(passphrase));
    let plain = decryptor
        .decrypt(iter::once(&identity as &dyn age::Identity))
        .map_err(|error| match error {
            age::DecryptError::DecryptionFailed | age::DecryptError::NoMatchingKeys => {
                CoreError::Refused("That passphrase does not open this backup.".into())
            }
            _ => not_a_backup(),
        })?;

    fs::create_dir_all(dest)?;
    let (reader, cap) = cap_tar_records(GzDecoder::new(plain));
    let mut archive = Archive::new(reader);
    let entries = archive.entries().map_err(|_| not_a_backup())?;
    let mut unpacked = 0u64;
    for (count, entry) in entries.enumerate() {
        let mut entry = entry.map_err(|_| not_a_backup())?;
        cap.member_at(entry.raw_file_position(), entry.size());
        let kind = entry.header().entry_type();
        // The limit is on what comes out, since gzip can expand a thousand to one.
        unpacked = unpacked.saturating_add(entry.size());
        if count as u64 >= MAX_ENTRIES
            || unpacked > MAX_UNPACKED_BYTES
            || !matches!(kind, EntryType::Regular | EntryType::Directory)
            || !belongs_in_backup(&entry.path().map_err(|_| not_a_backup())?)
        {
            return Err(not_a_backup());
        }
        // A backup never holds a journal, so one was added by hand. SQLite would
        // read it beside the database it opens (RUSTSEC-2026-0459), so it stays out.
        if is_sqlite_journal(&entry.path().map_err(|_| not_a_backup())?) {
            continue;
        }
        // unpack_in returns false for a path that would leave `dest`.
        if !entry.unpack_in(dest).map_err(|_| not_a_backup())? {
            return Err(not_a_backup());
        }
    }
    Ok(())
}

/// A backup holds the data and its date, and nothing else. A file anywhere else
/// could reach a folder the app runs programs from, or the folder's own pointer.
fn belongs_in_backup(path: &Path) -> bool {
    let first = path.components().find(|part| part.as_os_str() != ".");
    match first {
        None => true,
        Some(part) => {
            let name = part.as_os_str().to_string_lossy();
            name == STAMP_FILE || is_backed_up_entry(&name)
        }
    }
}

/// Finish a restore staged before the last restart, before any database opens.
pub(crate) fn apply_pending_restore(data_dir: &Path) -> Result<(), CoreError> {
    let pending = data_dir.join(PENDING_RESTORE);
    let replaced = data_dir.join(REPLACED);
    if !pending.exists() {
        return Ok(());
    }
    if !pending.join(READY).exists() && !pending.join(APPLYING).exists() {
        // Unpacking stopped part way, so the live data is still whole.
        fs::remove_dir_all(&pending)?;
        return Ok(());
    }
    if pending.join(READY).exists() {
        fs::create_dir_all(&replaced)?;
        for entry in fs::read_dir(data_dir)? {
            let entry = entry?;
            if is_backed_up_entry(&entry.file_name().to_string_lossy()) {
                fs::rename(entry.path(), replaced.join(entry.file_name()))?;
            }
        }
        fs::rename(pending.join(READY), pending.join(APPLYING))?;
    }
    let made = fs::read_to_string(pending.join(STAMP_FILE)).ok();
    for entry in fs::read_dir(&pending)? {
        let entry = entry?;
        let name = entry.file_name();
        if is_backed_up_entry(&name.to_string_lossy()) {
            fs::rename(entry.path(), data_dir.join(name))?;
        }
    }
    let conn = storage::open_app_db(data_dir)?;
    keep_secret_list(&conn, &replaced)?;
    distrust_restored_settings(&conn)?;
    // A restored install keeps its own settings, so the setup is not shown (APP-46).
    settings::set(
        &conn,
        settings::SETUP_STEP,
        settings::setup_step_name(settings::SetupStep::Done),
    )?;
    if let Some(made) = made.and_then(|text| text.trim().parse().ok()) {
        settings::set_instant(&conn, settings::RESTORED_FROM, made)?;
        settings::set_instant(&conn, settings::LAST_BACKUP, made)?;
    }
    drop(conn);
    fs::remove_dir_all(&replaced).or_else(ignore_missing)?;
    fs::remove_dir_all(&pending)?;
    Ok(())
}

/// What a backup may not decide (SEC-TRUST): no job runs and no file is written
/// until the user starts it again, a server off this computer has to be entered
/// again, and every tool line asks first.
fn distrust_restored_settings(conn: &Connection) -> Result<(), CoreError> {
    storage::jobs::delete_all(conn)?;
    storage::files::clear_save_targets(conn)?;
    let address = settings::get(conn, settings::OLLAMA_ADDRESS)?;
    if address
        .as_deref()
        .is_some_and(|address| !crate::net::on_this_computer(address))
    {
        settings::clear(conn, settings::OLLAMA_ADDRESS)?;
    }
    storage::plugins::ask_every_tool_use(conn)?;
    // A server a plugin was given, such as a mail server, is entered again
    // unless it is on this computer, so a backup cannot pick where a
    // password goes (SEC-110).
    for (plugin_id, host_id, host) in storage::files::hosts(conn)? {
        if !is_this_computer(&host) {
            storage::files::delete_host(conn, &plugin_id, &host_id)?;
        }
    }
    // A tool server's removal takes each tool picked on it (plugin_tool_choice).
    for address in storage::plugins::tool_servers(conn)?
        .iter()
        .filter(|address| !crate::net::on_this_computer(address))
    {
        storage::plugins::remove_tool_server(conn, address)?;
    }
    Ok(())
}

fn ignore_missing(error: io::Error) -> io::Result<()> {
    match error.kind() {
        io::ErrorKind::NotFound => Ok(()),
        _ => Err(error),
    }
}

/// Keep the list of keychain entries the replaced data set, so an uninstall
/// can still clear them after a restore on the same computer, or after Use
/// this folder (SEC-126).
pub(crate) fn keep_secret_list(conn: &Connection, replaced: &Path) -> Result<(), CoreError> {
    let old = storage::paths::app_db_path(replaced);
    if !old.is_file() {
        return Ok(());
    }
    let old = Connection::open_with_flags(old, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    for (plugin_id, key) in saved_keys(&old)? {
        // The app's own entries are null; the restored data may predate a
        // plugin, so its row is added to say it is known.
        let owner = storage::owner_of(&plugin_id);
        if let Some(plugin_id) = owner {
            storage::plugins::know(conn, plugin_id)?;
        }
        storage::plugins::add_keychain_entry(conn, owner, &key)?;
    }
    Ok(())
}
