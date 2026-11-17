//! Files the user picked. The path stays here. A plugin gets the name, the
//! size, and a read-only handle.

use std::fs::File;
use std::path::{Path, PathBuf};

use freeorbit_plugin_api::{
    ApprovedFile, ApprovedFiles, ApprovedHost, ApprovedHosts, Capability, PluginError,
};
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

    /// The path picked under `key`, read under the lock, which is dropped
    /// before any disk work so a slow folder never stalls the database (ERR-060).
    fn picked_path(&self, plugin_id: &str, key: &str) -> Result<Option<String>, PluginError> {
        Ok(self
            .lock()?
            .query_row(
                "SELECT path FROM approved_file WHERE plugin_id = ?1 AND key = ?2",
                params![plugin_id, key],
                |row| row.get(0),
            )
            .optional()?)
    }
}

impl ApprovedFiles for FileStore {
    fn info(&self, plugin_id: &str, key: &str) -> Result<Option<ApprovedFile>, PluginError> {
        let Some(path) = self.picked_path(plugin_id, key)? else {
            return Ok(None);
        };
        let path = Path::new(&path);
        if !path.is_file() {
            // Moved or deleted since it was picked: say so by name, so the
            // plugin can offer to pick it again or forget it (GM-01).
            return Ok(Some(ApprovedFile {
                name: file_name(path),
                bytes: 0,
                parts: 1,
                missing: true,
            }));
        }
        let parts = parts_of(path).map_err(PluginError::Other)?;
        Ok(Some(describe(&parts)?))
    }

    fn open(&self, plugin_id: &str, key: &str) -> Result<Vec<File>, PluginError> {
        let Some(path) = self.picked_path(plugin_id, key)? else {
            return Ok(Vec::new());
        };
        let parts = parts_of(Path::new(&path)).map_err(PluginError::Other)?;
        let mut files = Vec::with_capacity(parts.len());
        for part in parts {
            files.push(File::open(&part).map_err(|err| moved_file(err, &part))?);
        }
        Ok(files)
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
                "SELECT path, folder FROM save_target WHERE plugin_id = ?1 AND key = ?2",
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
        "INSERT INTO save_target (plugin_id, key, path, folder) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(plugin_id, key) DO UPDATE SET path = ?3, folder = ?4",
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
            "SELECT path FROM save_target WHERE plugin_id = ?1 AND key = ?2",
            params![plugin_id, key],
            |row| row.get(0),
        )
        .optional()?;
    Ok(path.map(PathBuf::from))
}

/// Check a file the user picked and describe it: its real path and what a
/// plugin sees. Disk work only, so it runs without the database lock.
fn describe_pick(path: &Path) -> Result<(PathBuf, ApprovedFile), CoreError> {
    let meta = std::fs::metadata(path).map_err(|err| {
        CoreError::Plugin(PluginError::Other(
            if err.kind() == std::io::ErrorKind::NotFound {
                "That file is not there. It may have been moved or deleted. Choose the archive again."
            } else {
                "Choose an archive that is on this computer."
            }
            .into(),
        ))
    })?;
    if !meta.is_file() {
        return Err(CoreError::Plugin(PluginError::Other(
            "Choose an archive file, not a folder.".into(),
        )));
    }
    let canonical = path.canonicalize()?;
    let parts = parts_of(&canonical).map_err(PluginError::Other)?;
    let described = describe(&parts)?;
    Ok((canonical, described))
}

/// Record a described pick. Replaces any earlier file under the same key.
fn record_file(
    db: &rusqlite::Connection,
    plugin_id: &str,
    key: &str,
    canonical: &Path,
    described: &ApprovedFile,
) -> Result<(), CoreError> {
    db.execute(
        "INSERT INTO approved_file (plugin_id, key, path, name, bytes)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(plugin_id, key) DO UPDATE SET path = ?3, name = ?4, bytes = ?5",
        params![
            plugin_id,
            key,
            canonical.to_string_lossy().as_ref(),
            described.name.as_str(),
            described.bytes as i64,
        ],
    )?;
    Ok(())
}

/// Drop one picked file. The file on disk stays.
pub fn forget_file(db: &rusqlite::Connection, plugin_id: &str, key: &str) -> Result<(), CoreError> {
    db.execute(
        "DELETE FROM approved_file WHERE plugin_id = ?1 AND key = ?2",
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

fn describe(parts: &[PathBuf]) -> Result<ApprovedFile, PluginError> {
    let first = parts
        .first()
        .ok_or_else(|| PluginError::Other("Choose an archive that is on this computer.".into()))?;
    let mut bytes = 0u64;
    for part in parts {
        bytes += std::fs::metadata(part)
            .map_err(|err| moved_file(err, part))?
            .len();
    }
    Ok(ApprovedFile {
        name: file_name(first),
        bytes,
        parts: parts.len() as u32,
        missing: false,
    })
}

/// A path's file name, for the user; never the folder it is in.
fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "archive".to_owned())
}

/// The picked file, plus numbered siblings (`name-001.zip` …) when the name
/// has that shape. A gap is an error. A file without a part number is alone.
fn parts_of(path: &Path) -> Result<Vec<PathBuf>, String> {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .ok_or_else(|| "Choose an archive file, not a folder.".to_owned())?;
    let Some((head, _num, ext)) = split_part(&name) else {
        return Ok(vec![path.to_owned()]);
    };
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let unreadable = || {
        "Freeorbit could not read the folder this file is in. Check you can open it, then choose the file again.".to_owned()
    };
    let mut found = Vec::new();
    for entry in std::fs::read_dir(parent).map_err(|_| unreadable())? {
        let entry = entry.map_err(|_| unreadable())?;
        let sibling = entry.file_name().to_string_lossy().into_owned();
        if let Some((sib_head, n, sib_ext)) = split_part(&sibling) {
            if sib_head.eq_ignore_ascii_case(&head) && sib_ext == ext {
                found.push((n, entry.path()));
            }
        }
    }
    found.sort_by_key(|(n, _)| *n);
    if found.is_empty() {
        return Ok(vec![path.to_owned()]);
    }
    let max = found.last().map(|(n, _)| *n).unwrap_or(1);
    for expected in 1..=max {
        if !found.iter().any(|(n, _)| *n == expected) {
            return Err(format!("Part {expected} of {max} is missing."));
        }
    }
    Ok(found.into_iter().map(|(_, path)| path).collect())
}

/// `prefix`, part number, and extension (`zip`, `tgz`, or `tar.gz`).
fn split_part(name: &str) -> Option<(String, u32, String)> {
    let lower = name.to_ascii_lowercase();
    let (stem, ext) = if let Some(stem) = lower.strip_suffix(".tar.gz") {
        (stem, "tar.gz")
    } else if let Some(stem) = lower.strip_suffix(".tgz") {
        (stem, "tgz")
    } else {
        let stem = lower.strip_suffix(".zip")?;
        (stem, "zip")
    };
    let (head, num) = stem.rsplit_once('-')?;
    if num.len() != 3 || !num.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let n: u32 = num.parse().ok()?;
    if n == 0 || head.is_empty() {
        return None;
    }
    Some((head.to_owned(), n, ext.to_owned()))
}

/// The plain reason for a picked file that has gone, as after a restore on
/// another computer (APP-21).
fn moved_file(error: std::io::Error, path: &Path) -> PluginError {
    if error.kind() == std::io::ErrorKind::NotFound {
        PluginError::Other(format!(
            "{} is no longer where you picked it. Pick it again, or forget it.",
            file_name(path)
        ))
    } else {
        error.into()
    }
}

impl Core {
    /// Remember a file the user picked. The plugin can read it, and cannot see the path.
    pub fn note_file(
        &self,
        plugin_id: &str,
        key: &str,
        path: &Path,
    ) -> Result<ApprovedFile, CoreError> {
        self.require_on(plugin_id)?;
        let (canonical, described) = describe_pick(path)?;
        record_file(&*self.app_db()?, plugin_id, key, &canonical, &described)?;
        Ok(described)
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

    /// Forget a picked file. The file on disk is left as it is.
    pub fn forget_file(&self, plugin_id: &str, key: &str) -> Result<(), CoreError> {
        self.require_on(plugin_id)?;
        let db = self.app_db()?;
        forget_file(&db, plugin_id, key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_name_is_one_file() {
        let path = Path::new("/tmp/takeout.zip");
        assert!(split_part("takeout.zip").is_none());
        assert!(split_part(path.file_name().unwrap().to_str().unwrap()).is_none());
    }

    #[test]
    fn a_numbered_name_splits() {
        let (head, n, ext) = split_part("Takeout-20260101T000000Z-001.zip").unwrap();
        assert_eq!(head, "takeout-20260101t000000z");
        assert_eq!(n, 1);
        assert_eq!(ext, "zip");
        assert!(split_part("Takeout-001.tar.gz").is_some());
        assert!(split_part("Takeout-001.tgz").is_some());
    }

    /// The `takeout-parts` input classes of Uplink's `formats.md` that the
    /// pick decides (R-GM-95): which files on disk join the picked one. A part
    /// of 0 bytes joins, and the archive reader refuses it.
    #[test]
    fn each_takeout_parts_class_joins_its_own_parts() {
        type Row = (
            &'static str,
            &'static [&'static str],
            &'static str,
            Result<&'static [&'static str], &'static str>,
        );
        const ROWS: &[Row] = &[
            (
                "All parts present",
                &["t-001.tgz", "t-002.tgz", "t-003.tgz"],
                "t-002.tgz",
                Ok(&["t-001.tgz", "t-002.tgz", "t-003.tgz"]),
            ),
            (
                "Last part absent",
                &["t-001.zip", "t-002.zip"],
                "t-002.zip",
                Ok(&["t-001.zip", "t-002.zip"]),
            ),
            (
                "A middle part absent",
                &["t-001.zip", "t-003.zip"],
                "t-003.zip",
                Err("Part 2 of 3"),
            ),
            (
                "Two exports in one folder",
                &[
                    "t-20261028T000000Z-001.zip",
                    "t-20261028T000000Z-002.zip",
                    "t-20261113T000000Z-001.zip",
                    "t-20261113T000000Z-002.zip",
                    "t-20261113T000000Z-003.zip",
                ],
                "t-20261028T000000Z-001.zip",
                Ok(&["t-20261028T000000Z-001.zip", "t-20261028T000000Z-002.zip"]),
            ),
        ];
        for (class, files, picked, want) in ROWS {
            let dir = tempfile::tempdir().unwrap();
            for name in *files {
                std::fs::write(dir.path().join(name), b"part").unwrap();
            }
            let got = parts_of(&dir.path().join(picked));
            match (got, want) {
                (Ok(parts), Ok(names)) => {
                    let got: Vec<String> = parts
                        .iter()
                        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
                        .collect();
                    assert_eq!(got, *names, "{class}");
                }
                (Err(err), Err(reason)) => assert!(err.contains(reason), "{class}: {err}"),
                (got, want) => panic!("{class}: got {got:?}, want {want:?}"),
            }
        }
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
