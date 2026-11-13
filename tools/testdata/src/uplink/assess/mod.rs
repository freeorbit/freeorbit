//! D27, the Assess archives (GM-01, GM-02), and D28, the IMAP door (GM-26).
//! D27 is D23's mailbox as a Takeout (R-43, R-44) with core.md's contacts
//! and calendars for each profile, Mara's, seed 20261028, fixed today
//! 2026-11-13 (R-37, R-67). `large` comes in 3 parts, `small` also as
//! `.tgz`, and the `ines` variant is Ines Varga's nearly empty account.
//!
//! D23's mail keeps its `DLPH-D23-` markers; what D27 adds carries
//! `DLPH-D27-` (R-101). From `small` up, some of the extras' mail sits in
//! Spam, Trash, and Drafts, so the summary counts them too (GM-02). The
//! same seed and profile give the same bytes (R-38).

pub mod fixtures;
pub mod imap;
pub mod people;
pub(crate) mod states;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::json;

use super::checklist_mailbox::{self as d23, render, Message, MARA};
use super::takeout::{tgz_bytes, write_file, zip_bytes};
use people::People;

pub use states::all;
pub(crate) use states::{NAMES as STATE_NAMES, PATH_FOLDER};

/// The day the archives were exported, in the R-43 file name.
pub const STAMP: &str = "20261028T000000Z";
/// The fixed today of every D27, D28, and D29 state (R-37).
pub const TODAY: &str = "2026-11-13";
pub(crate) const MBOX: &str = "Takeout/Mail/All mail Including Spam and Trash.mbox";
const INES: &str = "Ines Varga <ines.varga@gmail.test>";

/// D27's profiles and its `ines` variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    Empty,
    Tiny,
    Small,
    Typical,
    Large,
    Huge,
    Ines,
}

impl Profile {
    pub const EVERY: [Profile; 7] = [
        Profile::Empty,
        Profile::Tiny,
        Profile::Small,
        Profile::Typical,
        Profile::Large,
        Profile::Huge,
        Profile::Ines,
    ];

    pub fn parse(name: &str) -> Option<Self> {
        Self::EVERY.into_iter().find(|p| p.name() == name)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::Tiny => "tiny",
            Self::Small => "small",
            Self::Typical => "typical",
            Self::Large => "large",
            Self::Huge => "huge",
            Self::Ines => "ines",
        }
    }

    /// The D23 profile whose mail it carries.
    pub fn d23(self) -> Option<d23::Profile> {
        match self {
            Self::Tiny | Self::Ines => Some(d23::Profile::Tiny),
            Self::Small => Some(d23::Profile::Small),
            Self::Typical => Some(d23::Profile::Typical),
            Self::Large => Some(d23::Profile::Large),
            Self::Huge => Some(d23::Profile::Huge),
            Self::Empty => None,
        }
    }

    /// Contacts, groups, calendars, and events, as core.md gives them.
    pub fn people(self) -> People {
        let (contacts, groups, calendars, events) = match self {
            Self::Empty | Self::Ines => (0, 0, 0, 0),
            Self::Tiny => (6, 0, 1, 12),
            Self::Small => (60, 3, 2, 150),
            Self::Typical => (400, 8, 4, 1_500),
            Self::Large => (2_500, 8, 8, 10_000),
            Self::Huge => (10_000, 8, 20, 40_000),
        };
        People {
            contacts,
            groups,
            calendars,
            events,
        }
    }

    /// How many numbered parts it comes in: core.md's 2 GB parts, by share.
    pub fn parts(self) -> usize {
        match self {
            Self::Large => 3,
            Self::Huge => 10,
            _ => 1,
        }
    }
}

/// Who the mail is addressed to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Owner {
    Mara,
    Ines,
    /// D28's owner. His name is an RFC 2047 word, so the header stays ASCII.
    Tomas,
}

impl Owner {
    pub fn header(self) -> &'static str {
        match self {
            Self::Mara => MARA,
            Self::Ines => INES,
            Self::Tomas => "=?UTF-8?Q?Tom=C3=A1s_Okafor?= <tomas.okafor@gmail.test>",
        }
    }
}

/// Where a message sits in Gmail, as Takeout's `X-Gmail-Labels` says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Inbox,
    Spam,
    Trash,
    Drafts,
}

/// Where one of the extras' messages goes, by its place among them: about
/// 3% in Spam, 4% in Trash, and 0.5% in Drafts, as core.md's shares.
fn place_of(i: usize) -> Place {
    if i % 200 == 11 {
        Place::Drafts
    } else if i % 25 == 7 {
        Place::Trash
    } else if i % 33 == 5 {
        Place::Spam
    } else {
        Place::Inbox
    }
}

/// The place of a message from its labels.
pub(crate) fn place(message: &Message) -> Place {
    let has = |label: &str| message.labels.split(',').any(|l| l == label);
    if has("Spam") {
        Place::Spam
    } else if has("Trash") {
        Place::Trash
    } else if has("Drafts") {
        Place::Drafts
    } else {
        Place::Inbox
    }
}

/// The mail of a profile, in mbox order, with the places set.
pub(crate) fn messages(profile: Profile, seed: u64) -> Vec<Message> {
    let Some(base) = profile.d23() else {
        return Vec::new();
    };
    let mut all = d23::messages(base, seed);
    if profile == Profile::Ines {
        // 4 from Netflix's main domain and 3 from Etsy: 2 services, 2 domains.
        let netflix = all
            .iter()
            .filter(|m| m.service == 1 && m.host == "netflix.com")
            .take(4);
        let etsy = all.iter().filter(|m| m.service == 5).take(3);
        return netflix.chain(etsy).cloned().collect();
    }
    if profile != Profile::Tiny {
        for (i, message) in all.iter_mut().filter(|m| m.service > 100).enumerate() {
            message.labels = match place_of(i) {
                Place::Inbox => continue,
                Place::Spam => "Spam".to_owned(),
                Place::Trash => "Trash".to_owned(),
                Place::Drafts => "All Mail,Drafts".to_owned(),
            };
        }
    }
    all
}

/// One mbox, addressed to `owner`.
pub(crate) fn mbox(messages: &[Message], owner: Owner) -> Vec<u8> {
    let text = render(messages);
    if owner == Owner::Mara {
        return text;
    }
    String::from_utf8_lossy(&text)
        .replace(
            &format!("To: {MARA}\n"),
            &format!("To: {}\n", owner.header()),
        )
        .into_bytes()
}

/// An archive before it is packed: each part's files, in order.
#[derive(Debug, Clone)]
pub struct Archive {
    pub profile: Profile,
    pub seed: u64,
    pub parts: Vec<Vec<(String, Vec<u8>)>>,
}

impl Archive {
    /// Every file of every part, in order.
    pub fn files(&self) -> impl Iterator<Item = &(String, Vec<u8>)> {
        self.parts.iter().flatten()
    }
}

/// Build a profile: the mail split evenly over its parts at message
/// boundaries, the contacts in part 1, and the calendars in part 2 when
/// there is one. `empty` and `ines` have an empty contacts file and no
/// calendar (core.md, `assess/data.md`).
pub fn build(profile: Profile, seed: u64) -> Archive {
    build_split(profile, seed, profile.parts())
}

/// `build`, in `count` parts whatever the profile, for the split fixtures.
pub fn build_split(profile: Profile, seed: u64, count: usize) -> Archive {
    let mail = messages(profile, seed);
    let people = profile.people();
    let count = count.max(1);
    let mut parts: Vec<Vec<(String, Vec<u8>)>> = vec![Vec::new(); count];
    let owner = if profile == Profile::Ines {
        Owner::Ines
    } else {
        Owner::Mara
    };
    let each = mail.len().div_ceil(count).max(1);
    for (n, part) in parts.iter_mut().enumerate() {
        let start = (n * each).min(mail.len());
        let end = ((n + 1) * each).min(mail.len());
        part.push((MBOX.to_owned(), mbox(&mail[start..end], owner)));
    }
    parts[0].push((people::CONTACTS.to_owned(), people::contacts(people)));
    let calendar_part = usize::from(count > 1);
    parts[calendar_part].extend(people::calendars(people));
    Archive {
        profile,
        seed,
        parts,
    }
}

/// How an archive is packed (R-43).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    Zip,
    Tgz,
}

impl Form {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "zip" => Some(Self::Zip),
            "tgz" => Some(Self::Tgz),
            _ => None,
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Self::Zip => "zip",
            Self::Tgz => "tgz",
        }
    }
}

/// The R-43 name of part `n`, from 1.
pub fn part_name(n: usize, form: Form) -> String {
    format!("takeout-{STAMP}-{n:03}.{}", form.extension())
}

/// Each part's file name and bytes.
pub fn pack(archive: &Archive, form: Form) -> Result<Vec<(String, Vec<u8>)>, String> {
    archive
        .parts
        .iter()
        .enumerate()
        .map(|(n, files)| {
            let bytes = match form {
                Form::Zip => zip_bytes(files, archive.seed)?,
                Form::Tgz => tgz_bytes(files, archive.seed)?,
            };
            Ok((part_name(n + 1, form), bytes))
        })
        .collect()
}

/// Write every part into `folder`, and return their paths.
pub fn write_parts(archive: &Archive, form: Form, folder: &Path) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    for (name, bytes) in pack(archive, form)? {
        let path = folder.join(name);
        write_file(&path, &bytes)?;
        out.push(path);
    }
    Ok(out)
}

pub(crate) fn sha256(bytes: &[u8]) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The counts a summary of this archive must show (GM-02).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Counts {
    pub messages: u64,
    pub mailbox_bytes: u64,
    pub contacts: u64,
    pub calendars: u64,
    pub events: u64,
    /// Sender domains, as the summary's service estimate counts them.
    pub service_estimate: u64,
    pub spam: u64,
    pub trash: u64,
    pub drafts: u64,
}

pub fn counts(archive: &Archive) -> Counts {
    let mail = messages(archive.profile, archive.seed);
    let people = archive.profile.people();
    let mailbox_bytes = archive
        .files()
        .filter(|(name, _)| name == MBOX)
        .map(|(_, bytes)| bytes.len() as u64)
        .sum();
    let hosts: BTreeSet<&str> = mail.iter().map(|m| m.host.as_str()).collect();
    let placed = |want: Place| mail.iter().filter(|m| place(m) == want).count() as u64;
    Counts {
        messages: mail.len() as u64,
        mailbox_bytes,
        contacts: people.contacts,
        calendars: people.calendars,
        events: people.events,
        service_estimate: hosts.len() as u64,
        spam: placed(Place::Spam),
        trash: placed(Place::Trash),
        drafts: placed(Place::Drafts),
    }
}

/// The ground-truth manifest: counts, the estimate, and each part's name and
/// hash in `form`. It names no address, subject, body, or canary.
pub fn manifest_json(archive: &Archive, form: Form) -> Result<String, String> {
    let counts = counts(archive);
    let people = archive.profile.people();
    let parts: Vec<_> = pack(archive, form)?
        .into_iter()
        .map(
            |(name, bytes)| json!({ "file": name, "bytes": bytes.len(), "sha256": sha256(&bytes) }),
        )
        .collect();
    let mut missing = Vec::new();
    if counts.calendars == 0 {
        missing.push("calendars");
    }
    let persona = if archive.profile == Profile::Ines {
        "Ines Varga"
    } else {
        "Mara Lindqvist"
    };
    let value = json!({
        "dataset": "D27",
        "seed": archive.seed,
        "profile": archive.profile.name(),
        "today": TODAY,
        "persona": persona,
        "form": form.extension(),
        "parts": parts,
        "messages": counts.messages,
        "mailbox_bytes": counts.mailbox_bytes,
        "spam": counts.spam,
        "trash": counts.trash,
        "drafts": counts.drafts,
        "contacts": counts.contacts,
        "contact_groups": people.groups,
        "calendars": counts.calendars,
        "events": counts.events,
        "service_estimate": counts.service_estimate,
        "missing": missing,
        "path_folder": PATH_FOLDER,
    });
    let mut text = serde_json::to_string_pretty(&value).unwrap_or_default();
    text.push('\n');
    Ok(text)
}

/// `generate uplink d27-<profile>`: every part beside `out`, named
/// `<out>-NNN.<ext>` when there are several, and the manifest.
pub fn generate(profile: Profile, format: &str, out: &Path, seed: u64) -> Result<(), String> {
    let form = Form::parse(format).ok_or("format must be zip or tgz")?;
    let archive = build(profile, seed);
    let packed = pack(&archive, form)?;
    let many = packed.len() > 1;
    for (n, (_, bytes)) in packed.iter().enumerate() {
        let path = if many {
            let stem = out.with_extension("");
            PathBuf::from(format!(
                "{}-{:03}.{}",
                stem.display(),
                n + 1,
                form.extension()
            ))
        } else {
            out.to_owned()
        };
        write_file(&path, bytes)?;
        println!(
            "wrote {} (d27-{}, seed {seed})",
            path.display(),
            profile.name()
        );
    }
    let manifest = out.with_extension(format!("{}.manifest.json", form.extension()));
    write_file(&manifest, manifest_json(&archive, form)?.as_bytes())?;
    println!("wrote {}", manifest.display());
    Ok(())
}

#[cfg(test)]
mod tests;
