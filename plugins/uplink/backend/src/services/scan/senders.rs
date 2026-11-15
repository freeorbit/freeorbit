//! The organization grouping for tools outside the app. It reads one file
//! with no plugin context and keeps nothing, so the catalog tool, `plugins/uplink/tools/catalog`, uses the same
//! reader and the same rows as the app's scan (GM-13).

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::path::Path;

use freeorbit_plugin_api::PluginError;

use super::organizations::absorb;
use super::{is_visible, Org};
use crate::mail::day::Clock;
use crate::mail::mbox::{MboxScan, Pull};
use crate::takeout::archive::{kind_of, CHUNK, INCOMPLETE};
use crate::takeout::mail_pass::scan_mail;

/// One organization the app's scan would list. Subjects, bodies, and dates
/// are left out. `addresses` is every address seen, people's too, so a caller
/// that passes them on filters them first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SenderGroup {
    pub organization: String,
    pub name: String,
    pub count: u64,
    /// The kinds the scan found, such as `receipt`, which decide a category
    /// as GM-14 does. Labels only, never a subject.
    pub kinds: BTreeSet<String>,
    pub domains: BTreeSet<String>,
    pub addresses: BTreeSet<String>,
}

/// Group the senders in a Takeout `.zip` or `.tgz`, or in one `.mbox`.
pub fn group_senders(path: &Path) -> Result<Vec<SenderGroup>, PluginError> {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut orgs = BTreeMap::new();
    let clock = Clock::system();
    if name.to_ascii_lowercase().ends_with(".mbox") {
        read_mbox(File::open(path)?, &mut orgs, &clock)?;
    } else {
        let kind = kind_of(&name)?;
        scan_mail(
            &mut [File::open(path)?],
            kind,
            0,
            &mut || false,
            &mut |_| {},
            &mut |headers| absorb(&mut orgs, headers, &clock),
        )?;
    }
    Ok(orgs
        .into_iter()
        .filter(|(_, org)| is_visible(org))
        .map(|(organization, org)| SenderGroup {
            organization,
            name: org.name,
            count: org.count,
            kinds: org.kinds,
            domains: org.domains,
            addresses: org.addresses,
        })
        .collect())
}

fn read_mbox(
    file: File,
    orgs: &mut BTreeMap<String, Org>,
    clock: &Clock,
) -> Result<(), PluginError> {
    let mut scan = MboxScan::new(file, 0);
    loop {
        let step = scan
            .pull_visiting(CHUNK, &mut || false, &mut |headers| {
                absorb(orgs, headers, clock)
            })
            .map_err(|_| PluginError::Other(INCOMPLETE.to_owned()))?;
        if step != Pull::Chunk {
            return Ok(());
        }
    }
}
