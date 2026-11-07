//! Reads headers from a Takeout or mbox into the candidate list. This is the
//! privacy gate in `catalog-tool.md`: every tick starts off, only role
//! addresses are kept, and no subject or body has a field to land in. The
//! plugin's grouping already leaves out personal-mail domains.

use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

use freeorbit_uplink::{group_senders, Catalog, SenderGroup};
use serde::{Deserialize, Serialize};

use crate::cli::Report;
use crate::error::{CatalogError, Result};
use crate::repo::Repo;

/// Where the list lives, from the repo root. It is gitignored.
pub const CANDIDATES_FILE: &str = ".cache/catalog/candidates.toml";

/// Every word of a role address. A local part counts only when all its words
/// are here, so a name or a per-person token can never pass.
const ROLE_WORDS: &[&str] = &[
    "account",
    "accounts",
    "admin",
    "alert",
    "alerts",
    "billing",
    "care",
    "contact",
    "customer",
    "customerservice",
    "do",
    "donotreply",
    "email",
    "feedback",
    "hello",
    "help",
    "info",
    "mail",
    "mailer",
    "marketing",
    "messages",
    "news",
    "newsletter",
    "newsletters",
    "no",
    "noreply",
    "not",
    "notification",
    "notifications",
    "notify",
    "offers",
    "order",
    "orders",
    "payments",
    "receipts",
    "reply",
    "sales",
    "security",
    "service",
    "shipping",
    "support",
    "team",
    "update",
    "updates",
    "verify",
];

/// One organization found in mail, for Ken to tick.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Candidate {
    /// The plugin's key for the row, such as `github.com`.
    pub organization: String,
    pub name: String,
    /// The catalog id, when the service is already known, so a new domain on
    /// it needs no model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service: Option<String>,
    /// Stays in this file. It never reaches the state file, a service file,
    /// or the model.
    pub messages: u64,
    pub domains: Vec<String>,
    /// Role addresses only.
    pub addresses: Vec<String>,
    /// The kinds the scan found, such as `receipt`, so the category can come
    /// from the mail as GM-14 does. Labels only. A scan from before chunk 34b
    /// has none, and the model picks the category then.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub kinds: Vec<String>,
    /// Ken's approval. Nothing leaves the machine until this is set.
    pub ticked: bool,
}

/// The file's shape: one `[[candidate]]` table each.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CandidateFile {
    #[serde(default)]
    candidate: Vec<Candidate>,
}

/// Read one Takeout archive or mbox into candidates, every tick off. Nothing
/// is written. `catalog` names the services already known.
pub fn scan(mail: &Path, catalog: &Catalog) -> Result<Vec<Candidate>> {
    let groups = group_senders(mail).map_err(|err| CatalogError::new(err.to_string()))?;
    Ok(groups
        .into_iter()
        .map(|group| candidate(group, catalog))
        .collect())
}

fn candidate(group: SenderGroup, catalog: &Catalog) -> Candidate {
    let addresses: BTreeSet<String> = group
        .addresses
        .into_iter()
        .filter(|address| is_role_address(address))
        .collect();
    let known = catalog.hit(&group.organization, &group.domains, &addresses);
    Candidate {
        name: known.map_or(group.name, |service| service.name.clone()),
        service: known.map(|service| service.id.clone()),
        organization: group.organization,
        messages: group.count,
        domains: group.domains.into_iter().collect(),
        addresses: addresses.into_iter().collect(),
        kinds: group.kinds.into_iter().collect(),
        ticked: false,
    }
}

/// Whether an address names a role and not a person. The plugin gives it in
/// lower case. A `+` tag or an unknown word in the local part fails.
fn is_role_address(address: &str) -> bool {
    let Some((local, _)) = address.rsplit_once('@') else {
        return false;
    };
    local
        .split(['-', '_', '.'])
        .all(|word| ROLE_WORDS.contains(&word))
}

/// The candidate list, or an empty one before the first scan.
pub fn read_candidates(path: &Path) -> Result<Vec<Candidate>> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(_) => return Err(CatalogError::new(READ_FAILED)),
    };
    let file: CandidateFile = toml::from_str(&text).map_err(|_| CatalogError::new(READ_FAILED))?;
    Ok(file.candidate)
}

const READ_FAILED: &str = "The candidate list could not be read. Run scan again to replace it.";

/// Replace the list in one step, readable only by this user, so a stopped
/// run leaves the old list whole.
pub fn write_candidates(path: &Path, candidates: &[Candidate]) -> Result<()> {
    let failed = |_| {
        CatalogError::new("The candidate list could not be written. Check that its folder can be written to, then scan again.")
    };
    let text = toml::to_string(&CandidateFile {
        candidate: candidates.to_vec(),
    })
    .map_err(|_| CatalogError::new("The candidate list could not be written."))?;
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(failed)?;
    }
    let staged = path.with_extension("toml.tmp");
    let mut file = private_file(&staged).map_err(failed)?;
    file.write_all(text.as_bytes()).map_err(failed)?;
    fs::rename(&staged, path).map_err(failed)
}

#[cfg(unix)]
fn private_file(path: &Path) -> io::Result<fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)
}

#[cfg(not(unix))]
fn private_file(path: &Path) -> io::Result<fs::File> {
    fs::File::create(path)
}

/// What `scan` found. Counts stay in the list, so this says only how many.
#[derive(Debug, Serialize)]
pub struct ScanReport {
    pub candidates: usize,
    /// How many keep the tick an earlier scan's list gave them.
    pub ticked: usize,
}

impl Report for ScanReport {
    fn plain(&self) -> String {
        format!(
            "Found {} senders, {} still ticked from before. Tick the ones to send to the model, on step 1 or in {CANDIDATES_FILE}.\n",
            self.candidates,
            self.ticked
        )
    }
}

/// Read a file and write the candidate list. A sender ticked in the last list
/// keeps its tick, and every other tick is off.
pub fn scan_file(repo: &Repo, mail: &Path) -> Result<ScanReport> {
    let mut list = scan(mail, &repo.catalog()?)?;
    // A second scan keeps what Ken ticked, so it only adds what the first
    // missed, such as the mail kinds (decided 2026-11-07).
    let ticked: std::collections::BTreeSet<String> = read_candidates(&repo.candidates_file())
        .unwrap_or_default()
        .into_iter()
        .filter(|item| item.ticked)
        .map(|item| item.organization)
        .collect();
    for item in &mut list {
        item.ticked = ticked.contains(&item.organization);
    }
    write_candidates(&repo.candidates_file(), &list)?;
    Ok(ScanReport {
        candidates: list.len(),
        ticked: list.iter().filter(|item| item.ticked).count(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_whole_role_local_part_passes() {
        for kept in [
            "noreply@bright-loom.test",
            "no-reply@bright-loom.test",
            "do-not-reply@bright-loom.test",
            "messages-noreply@bright-loom.test",
            "support@bright-loom.test",
        ] {
            assert!(is_role_address(kept), "{kept}");
        }
        for dropped in [
            "bounce+a1b2@bright-loom.test",
            "noreply+a1b2@bright-loom.test",
            "noreply-a1b2@bright-loom.test",
            "info.a1b2@bright-loom.test",
            "support+mara=gmail.test@bright-loom.test",
            "mara.lindqvist@bright-loom.test",
            "bright-loom.test",
        ] {
            assert!(!is_role_address(dropped), "{dropped}");
        }
    }
}
