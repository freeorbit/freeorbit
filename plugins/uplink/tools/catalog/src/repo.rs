//! Where the tool's files sit in a checkout, and how they are read and
//! written. Every path built from an id goes through `is_service_id`.

use std::collections::BTreeSet;
use std::fs;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};

use freeorbit_uplink::{parse_service_files, Catalog};

use crate::error::{CatalogError, Result};
use crate::scan::{read_candidates, Candidate, CANDIDATES_FILE};

const SERVICES: &str = "plugins/uplink/data/services";
const STATE: &str = "plugins/uplink/data/catalog-state.toml";
const BATCH: &str = ".cache/catalog/batch";
const DRAFTS: &str = ".cache/catalog/drafts";

/// One checkout, found from its root.
#[derive(Debug, Clone)]
pub struct Repo {
    root: PathBuf,
}

impl Repo {
    /// The checkout at this root.
    pub fn at(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// The nearest checkout at or above this folder.
    pub fn find(start: &Path) -> Result<Self> {
        start
            .ancestors()
            .find(|folder| folder.join(SERVICES).is_dir())
            .map(Self::at)
            .ok_or_else(|| {
                CatalogError::new("No service folder here. Run this inside the Freeorbit repo.")
            })
    }

    pub fn services_dir(&self) -> PathBuf {
        self.root.join(SERVICES)
    }

    /// The categories the categorise step picked for new services (decided
    /// 2026-11-07), as `id = "category"`.
    pub fn categories_file(&self) -> PathBuf {
        self.batch_dir().with_file_name("categories.toml")
    }

    /// The picked categories, by id. A missing or broken file is no picks.
    pub fn picked_categories(&self) -> std::collections::BTreeMap<String, String> {
        read_limited(&self.categories_file(), 1024 * 1024)
            .ok()
            .and_then(|text| toml::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn candidates_file(&self) -> PathBuf {
        self.root.join(CANDIDATES_FILE)
    }

    pub fn state_file(&self) -> PathBuf {
        self.root.join(STATE)
    }

    pub fn batch_dir(&self) -> PathBuf {
        self.root.join(BATCH)
    }

    pub fn service_file(&self, id: &str) -> PathBuf {
        self.services_dir().join(format!("{id}.toml"))
    }

    pub fn request_file(&self, id: &str) -> PathBuf {
        self.batch_dir().join(format!("{id}.request.json"))
    }

    pub fn response_file(&self, id: &str) -> PathBuf {
        self.batch_dir().join(format!("{id}.response.json"))
    }

    pub fn draft_file(&self, id: &str) -> PathBuf {
        self.root.join(DRAFTS).join(format!("{id}.toml"))
    }

    /// What `apply` learned about a draft's sources, kept until `accept`.
    pub fn draft_record_file(&self, id: &str) -> PathBuf {
        self.root.join(DRAFTS).join(format!("{id}.sources.json"))
    }

    /// Every service file as `(file name, text)`, sorted, read from disk so a
    /// run sees files written since the build.
    pub fn service_files(&self) -> Result<Vec<(String, String)>> {
        let dir = self.services_dir();
        let entries = fs::read_dir(&dir).map_err(|_| CatalogError::file("read", &dir))?;
        let mut files = Vec::new();
        for entry in entries {
            let path = entry.map_err(|_| CatalogError::file("read", &dir))?.path();
            let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            if name.ends_with(".toml") {
                let text =
                    fs::read_to_string(&path).map_err(|_| CatalogError::file("read", &path))?;
                files.push((name.to_owned(), text));
            }
        }
        files.sort();
        Ok(files)
    }

    /// The catalog the service files on disk make.
    pub fn catalog(&self) -> Result<Catalog> {
        load_catalog(&self.service_files()?)
    }

    /// Only the services Ken ticked. An unticked candidate is never looked at.
    pub fn approved_candidates(&self) -> Result<Vec<Candidate>> {
        let list = read_candidates(&self.candidates_file())?;
        Ok(list.into_iter().filter(|item| item.ticked).collect())
    }

    /// The ids of the response files waiting, sorted.
    pub fn response_ids(&self) -> Result<BTreeSet<String>> {
        let dir = self.batch_dir();
        let Ok(entries) = fs::read_dir(&dir) else {
            return Ok(BTreeSet::new());
        };
        let mut ids = BTreeSet::new();
        for entry in entries {
            let entry = entry.map_err(|_| CatalogError::file("read", &dir))?;
            if let Some(id) = entry
                .file_name()
                .to_str()
                .and_then(|name| name.strip_suffix(".response.json"))
            {
                ids.insert(id.to_owned());
            }
        }
        Ok(ids)
    }
}

/// Load service files with the plugin's own loader. The loader panics on a bad
/// file, which is right for a shipped one and wrong for a draft, so the panic
/// comes back here as an error.
pub fn load_catalog(files: &[(String, String)]) -> Result<Catalog> {
    let borrowed: Vec<(&str, &str)> = files
        .iter()
        .map(|(name, text)| (name.as_str(), text.as_str()))
        .collect();
    catch_unwind(AssertUnwindSafe(|| parse_service_files(&borrowed))).map_err(|payload| {
        let why = payload
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| payload.downcast_ref::<&str>().copied())
            .unwrap_or("the loader refused it");
        CatalogError::new(format!("The service files do not load: {why}."))
    })
}

/// The same rule the loader has for an id, so an id from a file name or an
/// argument cannot leave the folder it is joined to (SEC-PATH).
pub fn is_service_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Write a file through a staged copy, so a stopped run leaves the old one whole.
pub fn write_file(path: &Path, text: &str) -> Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(|_| CatalogError::file("create", folder))?;
    }
    let staged = path.with_extension("tmp");
    fs::write(&staged, text).map_err(|_| CatalogError::file("write", &staged))?;
    fs::rename(&staged, path).map_err(|_| CatalogError::file("write", path))
}

/// Write a file only when its text would change. True when it was written.
pub fn write_if_changed(path: &Path, text: &str) -> Result<bool> {
    if fs::read_to_string(path).is_ok_and(|old| old == text) {
        return Ok(false);
    }
    write_file(path, text)?;
    Ok(true)
}

/// Remove a file that may already be gone.
pub fn remove_file(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Err(err) if err.kind() != std::io::ErrorKind::NotFound => {
            Err(CatalogError::file("remove", path))
        }
        _ => Ok(()),
    }
}

/// Read a text file no larger than `limit` bytes (SEC-PARSE).
pub fn read_limited(path: &Path, limit: u64) -> Result<String> {
    let size = fs::metadata(path)
        .map_err(|_| CatalogError::file("read", path))?
        .len();
    if size > limit {
        return Err(CatalogError::new(format!(
            "{} is larger than {limit} bytes. Replace it with a smaller one.",
            path.display()
        )));
    }
    fs::read_to_string(path).map_err(|_| CatalogError::file("read", path))
}
