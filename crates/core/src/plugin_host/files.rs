//! Files the user picked. The path stays here. A plugin gets the name, the
//! size, and a read-only handle.

use std::fs::File;
use std::path::{Path, PathBuf};

use freeorbit_plugin_api::{
    ApprovedFile, ApprovedFiles, ApprovedHost, ApprovedHosts, Capability, OfferedFile, PluginError,
};

use super::chosen::{self, Row};
use rusqlite::{params, OptionalExtension};

use crate::error::CoreError;
use crate::Core;

/// Where plugins' save targets are written, and the hosts each plugin has
/// approved: the two app-database records a plugin's files and network use read.
pub struct FileStore {
    app_db: std::sync::Arc<std::sync::Mutex<rusqlite::Connection>>,
}

impl FileStore {
    /// A store over the app database, which core shares with every plugin's context.
    pub fn new(app_db: std::sync::Arc<std::sync::Mutex<rusqlite::Connection>>) -> Self {
        Self { app_db }
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, rusqlite::Connection>, PluginError> {
        self.app_db.lock().map_err(|_| PluginError::StorageLock)
    }

    /// The files chosen under `key`, read under the lock, which is dropped
    /// before any disk work so a slow folder never stalls the database (ERR-060).
    fn chosen(&self, plugin_id: &str, key: &str) -> Result<Vec<Row>, PluginError> {
        chosen::rows(&*self.lock()?, plugin_id, key)
    }
}

impl ApprovedFiles for FileStore {
    fn info(&self, plugin_id: &str, key: &str) -> Result<Option<ApprovedFile>, PluginError> {
        Ok(self.chosen(plugin_id, key)?.first().map(chosen::describe))
    }

    fn list(&self, plugin_id: &str, key: &str) -> Result<Vec<ApprovedFile>, PluginError> {
        Ok(self
            .chosen(plugin_id, key)?
            .iter()
            .map(chosen::describe)
            .collect())
    }

    fn open(&self, plugin_id: &str, key: &str) -> Result<Vec<File>, PluginError> {
        self.chosen(plugin_id, key)?
            .iter()
            .map(|row| File::open(&row.path).map_err(|err| moved_file(err, &row.path)))
            .collect()
    }

    fn open_entries(
        &self,
        plugin_id: &str,
        key: &str,
        entries: &[u32],
    ) -> Result<Vec<File>, PluginError> {
        let rows = self.chosen(plugin_id, key)?;
        entries
            .iter()
            .map(|entry| {
                let row = rows
                    .iter()
                    .find(|row| row.entry == *entry)
                    .ok_or_else(|| PluginError::Other("That file is no longer chosen.".into()))?;
                File::open(&row.path).map_err(|err| moved_file(err, &row.path))
            })
            .collect()
    }

    fn offered(&self, plugin_id: &str, key: &str) -> Result<Vec<OfferedFile>, PluginError> {
        let rows = self.chosen(plugin_id, key)?;
        Ok(chosen::offered(&rows)
            .into_iter()
            .map(|(_, file)| file)
            .collect())
    }

    fn create(&self, plugin_id: &str, key: &str, append: bool) -> Result<File, PluginError> {
        let path = self.file_target(plugin_id, key, None)?;
        if append {
            resumed_part(&part_of(&path))
        } else {
            fresh_part(&part_of(&path))
        }
    }

    fn create_in(&self, plugin_id: &str, key: &str, name: &str) -> Result<File, PluginError> {
        let path = self.file_target(plugin_id, key, Some(name))?;
        fresh_part(&part_of(&path))
    }

    fn commit(&self, plugin_id: &str, key: &str, name: Option<&str>) -> Result<(), PluginError> {
        let path = self.file_target(plugin_id, key, name)?;
        let part = part_of(&path);
        // On disk before the rename, so a power cut cannot leave an empty target.
        std::fs::OpenOptions::new()
            .write(true)
            .open(&part)?
            .sync_all()?;
        std::fs::rename(&part, &path)?;
        Ok(())
    }

    fn discard(&self, plugin_id: &str, key: &str, name: Option<&str>) -> Result<(), PluginError> {
        let path = self.file_target(plugin_id, key, name)?;
        match std::fs::remove_file(part_of(&path)) {
            Err(err) if err.kind() != std::io::ErrorKind::NotFound => Err(err.into()),
            _ => Ok(()),
        }
    }
}

/// Where a write to a save target goes until it is committed: beside the
/// target, so the rename stays on one filesystem.
fn part_of(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".part");
    path.with_file_name(name)
}

/// A new `.part`, the user's alone (SEC-087). Whatever is at that name is
/// removed first (a link itself, never what it points to), and `create_new`
/// refuses anything that appears there before the open.
fn fresh_part(part: &Path) -> Result<File, PluginError> {
    match std::fs::remove_file(part) {
        Err(err) if err.kind() != std::io::ErrorKind::NotFound => return Err(err.into()),
        _ => {}
    }
    Ok(private_file().write(true).create_new(true).open(part)?)
}

/// A `.part` to carry on writing, only if it is the plain, private file this
/// app made: not a link, not shared, and the same file once opened (SEC-087).
fn resumed_part(part: &Path) -> Result<File, PluginError> {
    let before = match std::fs::symlink_metadata(part) {
        Ok(meta) => meta,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return fresh_part(part),
        Err(err) => return Err(err.into()),
    };
    if !before.file_type().is_file() || !private_mode(&before) {
        return Err(PluginError::Other(
            "The half-saved file is not one this app made. Save again to start over.".into(),
        ));
    }
    let file = std::fs::OpenOptions::new().append(true).open(part)?;
    if !same_file(&before, &file.metadata()?) {
        return Err(PluginError::Other(
            "The half-saved file changed. Save again to start over.".into(),
        ));
    }
    Ok(file)
}

#[cfg(unix)]
fn private_mode(meta: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    meta.mode() & 0o077 == 0 && meta.nlink() == 1
}

#[cfg(not(unix))]
fn private_mode(_meta: &std::fs::Metadata) -> bool {
    true
}

#[cfg(unix)]
fn same_file(a: &std::fs::Metadata, b: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    a.dev() == b.dev() && a.ino() == b.ino()
}

#[cfg(not(unix))]
fn same_file(a: &std::fs::Metadata, b: &std::fs::Metadata) -> bool {
    a.len() == b.len()
}

/// How a file with the user's data is opened: a new one is theirs alone
/// (SEC-STORE).
fn private_file() -> std::fs::OpenOptions {
    let mut options = std::fs::OpenOptions::new();
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options
}

impl ApprovedHosts for FileStore {
    fn host(&self, plugin_id: &str, host_id: &str) -> Result<Option<ApprovedHost>, PluginError> {
        let db = self.lock()?;
        let row: Option<(String, i64)> = db
            .query_row(
                "SELECT host, port FROM approved_host WHERE plugin_id = ?1 AND host_id = ?2",
                params![plugin_id, host_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        Ok(row.map(|(host, port)| ApprovedHost {
            host,
            port: port as u16,
        }))
    }
}

/// Record the server the user approved for one host line. Replaces any
/// earlier one, so a changed server is approved again.
pub fn approve_host(
    db: &rusqlite::Connection,
    plugin_id: &str,
    host_id: &str,
    host: &str,
    port: u16,
) -> Result<(), CoreError> {
    let host = host.trim().trim_end_matches('.').to_ascii_lowercase();
    let plain = !host.is_empty()
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.');
    if !plain || port == 0 {
        return Err(CoreError::Plugin(PluginError::Other(
            "Enter a server name such as imap.example.com.".into(),
        )));
    }
    db.execute(
        "INSERT INTO approved_host (plugin_id, host_id, host, port) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(plugin_id, host_id) DO UPDATE SET host = ?3, port = ?4",
        params![plugin_id, host_id, host, port],
    )?;
    Ok(())
}

impl FileStore {
    /// The file a save target names: the target itself, or `name` inside a
    /// folder target. A name the target's kind does not take is refused.
    fn file_target(
        &self,
        plugin_id: &str,
        key: &str,
        name: Option<&str>,
    ) -> Result<PathBuf, PluginError> {
        let (path, folder) = self.target(plugin_id, key)?;
        match (folder, name) {
            (false, None) => Ok(path),
            (false, Some(_)) => Err(PluginError::Other("That save target is a file.".into())),
            (true, None) => Err(PluginError::Other("That save target is a folder.".into())),
            (true, Some(name)) if plain_name(name) => Ok(path.join(name)),
            (true, Some(name)) => Err(PluginError::Other(format!(
                "`{name}` is not a plain file name."
            ))),
        }
    }

    fn target(&self, plugin_id: &str, key: &str) -> Result<(PathBuf, bool), PluginError> {
        let db = self.lock()?;
        let row: Option<(String, bool)> = db
            .query_row(
                "SELECT path, is_folder FROM save_target WHERE plugin_id = ?1 AND target_key = ?2",
                params![plugin_id, key],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        row.map(|(path, folder)| (PathBuf::from(path), folder))
            .ok_or_else(|| PluginError::Other("Choose where to save it first.".into()))
    }
}

/// A file name with no folder in it.
fn plain_name(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\', '\0'])
}

/// Record where the user chose to save. A file target must sit in a folder
/// that exists. A folder target must exist.
pub fn note_save_target(
    db: &rusqlite::Connection,
    plugin_id: &str,
    key: &str,
    path: &Path,
    folder: bool,
) -> Result<(), CoreError> {
    let place = if folder {
        path.to_path_buf()
    } else {
        path.parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."))
    };
    if !place.is_dir() {
        return Err(CoreError::Plugin(PluginError::Other(
            "Choose a folder that is on this computer.".into(),
        )));
    }
    let canonical = if folder {
        place.canonicalize()?
    } else {
        let name = path
            .file_name()
            .ok_or_else(|| CoreError::Plugin(PluginError::Other("Choose a file name.".into())))?;
        place.canonicalize()?.join(name)
    };
    db.execute(
        "INSERT INTO save_target (plugin_id, target_key, path, is_folder) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(plugin_id, target_key) DO UPDATE SET path = ?3, is_folder = ?4",
        params![plugin_id, key, canonical.to_string_lossy().as_ref(), folder],
    )?;
    Ok(())
}

/// Where a save target points, for the app to show. Plugins never get this.
pub fn save_target(
    db: &rusqlite::Connection,
    plugin_id: &str,
    key: &str,
) -> Result<Option<PathBuf>, CoreError> {
    let path: Option<String> = db
        .query_row(
            "SELECT path FROM save_target WHERE plugin_id = ?1 AND target_key = ?2",
            params![plugin_id, key],
            |row| row.get(0),
        )
        .optional()?;
    Ok(path.map(PathBuf::from))
}

/// Drop every file chosen under a key. The files on disk stay.
pub fn forget_file(db: &rusqlite::Connection, plugin_id: &str, key: &str) -> Result<(), CoreError> {
    db.execute(
        "DELETE FROM approved_file WHERE plugin_id = ?1 AND file_key = ?2",
        params![plugin_id, key],
    )?;
    Ok(())
}

/// Drop everything a plugin picked or was approved for.
pub fn forget_plugin(db: &rusqlite::Connection, plugin_id: &str) -> Result<(), CoreError> {
    db.execute(
        "DELETE FROM approved_file WHERE plugin_id = ?1",
        params![plugin_id],
    )?;
    db.execute(
        "DELETE FROM save_target WHERE plugin_id = ?1",
        params![plugin_id],
    )?;
    db.execute(
        "DELETE FROM approved_host WHERE plugin_id = ?1",
        params![plugin_id],
    )?;
    Ok(())
}

fn moved_file(error: std::io::Error, path: &Path) -> PluginError {
    if error.kind() == std::io::ErrorKind::NotFound {
        PluginError::Other(format!(
            "{} is no longer where you picked it. Pick it again, or forget it.",
            chosen::file_name(path)
        ))
    } else {
        error.into()
    }
}

impl Core {
    /// Remember the one file the user picked under a key, in place of any
    /// before it. The plugin can read it, and cannot see the path.
    pub fn note_file(
        &self,
        plugin_id: &str,
        key: &str,
        path: &Path,
    ) -> Result<ApprovedFile, CoreError> {
        self.require_on(plugin_id)?;
        let pick = chosen::check_pick(path)?;
        let db = self.app_db()?;
        forget_file(&db, plugin_id, key)?;
        let entry = chosen::add_rows(&db, plugin_id, key, std::slice::from_ref(&pick))?[0];
        Ok(chosen::describe(&Row {
            entry,
            path: pick.0,
            name: pick.1,
        }))
    }

    /// Add the files the user chose to the key's list (D-GM-149). One
    /// chosen already, by path or by its bytes, is kept once (D-GM-167).
    /// Returns the files added.
    pub fn add_files(
        &self,
        plugin_id: &str,
        key: &str,
        paths: &[PathBuf],
    ) -> Result<Vec<ApprovedFile>, CoreError> {
        self.require_on(plugin_id)?;
        let picks = paths
            .iter()
            .map(|path| chosen::check_pick(path))
            .collect::<Result<Vec<_>, _>>()?;
        let db = self.app_db()?;
        let rows = chosen::rows(&db, plugin_id, key)?;
        // A file chosen again by name after it moved takes its old entry's
        // place, keeping what was read from it (GM-01.13).
        let picks = chosen::repoint_moved(&db, plugin_id, key, &rows, picks)?;
        let rows = chosen::rows(&db, plugin_id, key)?;
        drop(db);
        let picks = chosen::new_picks(&rows, picks);
        self.add_checked(plugin_id, key, picks)
    }

    /// Add every file the key offers: the chosen exports' other files beside
    /// them, on the user's word (D-GM-153). Returns the files added.
    pub fn add_offered(&self, plugin_id: &str, key: &str) -> Result<Vec<ApprovedFile>, CoreError> {
        self.require_on(plugin_id)?;
        let rows = chosen::rows(&*self.app_db()?, plugin_id, key)?;
        let picks = chosen::offered(&rows)
            .into_iter()
            .map(|(path, file)| (path, file.name, file.bytes))
            .collect();
        let picks = chosen::new_picks(&rows, picks);
        self.add_checked(plugin_id, key, picks)
    }

    fn add_checked(
        &self,
        plugin_id: &str,
        key: &str,
        picks: Vec<(PathBuf, String, u64)>,
    ) -> Result<Vec<ApprovedFile>, CoreError> {
        let entries = chosen::add_rows(&*self.app_db()?, plugin_id, key, &picks)?;
        Ok(entries
            .into_iter()
            .zip(picks)
            .map(|(entry, (path, name, _))| chosen::describe(&Row { entry, path, name }))
            .collect())
    }

    /// Take one file off the key's list. The file on disk stays.
    pub fn remove_file(&self, plugin_id: &str, key: &str, entry: u32) -> Result<(), CoreError> {
        self.require_on(plugin_id)?;
        self.app_db()?.execute(
            "DELETE FROM approved_file WHERE plugin_id = ?1 AND file_key = ?2 AND id = ?3",
            params![plugin_id, key, entry],
        )?;
        Ok(())
    }

    /// Remember where the user chose to save, a file or a folder. The plugin
    /// can write there and cannot see the path.
    pub fn note_save_target(
        &self,
        plugin_id: &str,
        key: &str,
        path: &Path,
        folder: bool,
    ) -> Result<(), CoreError> {
        self.require_on(plugin_id)?;
        let db = self.app_db()?;
        note_save_target(&db, plugin_id, key, path, folder)
    }

    /// Approve the server the user typed for a host line marked
    /// `user_entered` (an IMAP server). The plugin can then connect to it.
    pub fn approve_host(
        &self,
        plugin_id: &str,
        host_id: &str,
        host: &str,
        port: u16,
    ) -> Result<(), CoreError> {
        self.check(plugin_id, &Capability::Host(host_id.to_owned()))?;
        let entered = self
            .plugins
            .iter()
            .map(|p| p.manifest())
            .find(|m| m.id == plugin_id)
            .and_then(|m| m.hosts.iter().find(|h| h.id == host_id))
            .is_some_and(|h| h.user_entered);
        if !entered {
            return Err(CoreError::Plugin(PluginError::Other(format!(
                "`{host_id}` is not a server the user enters"
            ))));
        }
        let db = self.app_db()?;
        approve_host(&db, plugin_id, host_id, host, port)
    }

    /// Where a save target points, for the app to show the user.
    pub fn save_target(&self, plugin_id: &str, key: &str) -> Result<Option<PathBuf>, CoreError> {
        let db = self.app_db()?;
        save_target(&db, plugin_id, key)
    }

    /// Forget every file chosen under a key. The files on disk are left as they are.
    pub fn forget_file(&self, plugin_id: &str, key: &str) -> Result<(), CoreError> {
        self.require_on(plugin_id)?;
        let db = self.app_db()?;
        forget_file(&db, plugin_id, key)
    }
}

#[cfg(all(test, unix))]
mod part_tests {
    use super::*;
    use std::io::Write;
    use std::os::unix::fs::PermissionsExt;

    // SEC-087: a planted .part, file or link, never receives the user's data.
    #[test]
    fn a_planted_part_is_replaced_and_a_shared_one_is_not_resumed() {
        let dir = tempfile::tempdir().unwrap();
        let elsewhere = dir.path().join("elsewhere.txt");
        std::fs::write(&elsewhere, "theirs").unwrap();
        let part = dir.path().join("letter.txt.part");
        std::os::unix::fs::symlink(&elsewhere, &part).unwrap();
        fresh_part(&part).unwrap().write_all(b"mine").unwrap();
        assert_eq!(std::fs::read_to_string(&elsewhere).unwrap(), "theirs");
        let meta = std::fs::symlink_metadata(&part).unwrap();
        assert!(meta.file_type().is_file());
        assert_eq!(meta.permissions().mode() & 0o777, 0o600);

        std::fs::set_permissions(&part, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert!(
            resumed_part(&part).is_err(),
            "a shared .part is not resumed"
        );
        std::fs::set_permissions(&part, std::fs::Permissions::from_mode(0o600)).unwrap();
        resumed_part(&part).unwrap().write_all(b" more").unwrap();
        assert_eq!(std::fs::read_to_string(&part).unwrap(), "mine more");

        std::fs::remove_file(&part).unwrap();
        std::os::unix::fs::symlink(&elsewhere, &part).unwrap();
        assert!(resumed_part(&part).is_err(), "a link is not resumed");
    }
}
