//! A seeded Google Takeout archive. The same profile and seed always write
//! the same bytes. Bodies stay one line long: the size profiles name message
//! counts, and they do not pad the file out to the spec's megabytes.
//!
//! A filter file is not written. Where Takeout puts filters is still open.

use std::fs::File;
use std::io::{Cursor, Write};
use std::path::Path;

use dealphabet_degoogle_gmail::{TakeoutSnapshot, FILE_KEY};
use flate2::Compression;
use tar::Builder;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipWriter};

use crate::rng::Rng;
use crate::DEFAULT_SEED;

const MBOX: &str = "Takeout/Mail/All mail Including Spam and Trash.mbox";
const VCF: &str = "Takeout/Contacts/All Contacts.vcf";
/// Where Gmail's filter file goes. Placeholder until a shape check of a real
/// export says where Takeout puts it.
pub const FILTERS: &str = "Takeout/Mail/User Settings/Filters.xml";

/// D05 filters, in the Atom shape Gmail exports: by sender, by a contact
/// address, by subject, by attachment, one that forwards, one that points at
/// a deleted label, and one with non-ASCII criteria (GM-12).
pub const FILTERS_XML: &str = r#"<?xml version='1.0' encoding='UTF-8'?>
<feed xmlns='http://www.w3.org/2005/Atom' xmlns:apps='http://schemas.google.com/apps/2006'>
  <title>Mail Filters</title>
  <entry>
    <category term='filter'></category>
    <title>Mail Filter</title>
    <apps:property name='from' value='newsletter@harbor-weekly.test'/>
    <apps:property name='shouldArchive' value='true'/>
    <apps:property name='label' value='News'/>
  </entry>
  <entry>
    <category term='filter'></category>
    <apps:property name='from' value='lena.okafor@example.org'/>
    <apps:property name='label' value='Family'/>
  </entry>
  <entry>
    <category term='filter'></category>
    <apps:property name='subject' value='Your receipt'/>
    <apps:property name='label' value='Receipts'/>
    <apps:property name='shouldMarkAsRead' value='true'/>
  </entry>
  <entry>
    <category term='filter'></category>
    <apps:property name='hasAttachment' value='true'/>
    <apps:property name='shouldStar' value='true'/>
  </entry>
  <entry>
    <category term='filter'></category>
    <apps:property name='from' value='alerts@first-harbor-bank.test'/>
    <apps:property name='forwardTo' value='old.forward@example.org'/>
  </entry>
  <entry>
    <category term='filter'></category>
    <apps:property name='hasTheWord' value='trip &amp; itinerary'/>
    <apps:property name='label' value='Old trips'/>
  </entry>
  <entry>
    <category term='filter'></category>
    <apps:property name='subject' value='Rechnung für Oktober'/>
    <apps:property name='shouldTrash' value='true'/>
  </entry>
</feed>
"#;
const ACCOUNT: &str = "mara.lindqvist@gmail.test";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    Empty,
    Tiny,
    Small,
    Typical,
    Large,
    Huge,
}

impl Profile {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "empty" => Self::Empty,
            "tiny" => Self::Tiny,
            "small" => Self::Small,
            "typical" => Self::Typical,
            "large" => Self::Large,
            "huge" => Self::Huge,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::Tiny => "tiny",
            Self::Small => "small",
            Self::Typical => "typical",
            Self::Large => "large",
            Self::Huge => "huge",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    pub messages: u64,
    pub services: u64,
    pub contacts: u64,
    pub calendars: u64,
    pub events: u64,
}

pub fn counts(profile: Profile) -> Counts {
    match profile {
        Profile::Empty => Counts {
            messages: 0,
            services: 0,
            contacts: 0,
            calendars: 0,
            events: 0,
        },
        Profile::Tiny => Counts {
            messages: 25,
            services: 8,
            contacts: 6,
            calendars: 1,
            events: 12,
        },
        Profile::Small => Counts {
            messages: 600,
            services: 40,
            contacts: 60,
            calendars: 2,
            events: 150,
        },
        Profile::Typical => Counts {
            messages: 9_000,
            services: 180,
            contacts: 400,
            calendars: 4,
            events: 1_500,
        },
        Profile::Large => Counts {
            messages: 60_000,
            services: 600,
            contacts: 2_500,
            calendars: 8,
            events: 10_000,
        },
        Profile::Huge => Counts {
            messages: 250_000,
            services: 1_500,
            contacts: 10_000,
            calendars: 20,
            events: 40_000,
        },
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    pub seed: u64,
    pub profile: String,
    pub messages: u64,
    pub services: u64,
    pub contacts: u64,
    pub calendars: u64,
    pub events: u64,
}

impl Manifest {
    pub fn json(&self) -> String {
        format!(
            "{{\n  \"seed\": {},\n  \"profile\": \"{}\",\n  \"messages\": {},\n  \"services\": {},\n  \"contacts\": {},\n  \"calendars\": {},\n  \"events\": {}\n}}\n",
            self.seed, self.profile, self.messages, self.services, self.contacts, self.calendars, self.events
        )
    }
}

pub struct Built {
    pub files: Vec<(String, Vec<u8>)>,
    pub manifest: Manifest,
}

/// The archive's files, before they are packed. Empty has an empty mbox, an
/// empty contacts file, and no calendar.
pub fn build(profile: Profile, seed: u64) -> Built {
    let counts = counts(profile);
    let mut rng = Rng::new(seed ^ profile_mix(profile));
    let mut files = Vec::new();
    files.push((MBOX.to_owned(), mbox(&counts, &mut rng)));
    files.push((VCF.to_owned(), vcards(counts.contacts)));
    let each = counts.events.checked_div(counts.calendars).unwrap_or(0);
    let extra = counts.events.checked_rem(counts.calendars).unwrap_or(0);
    for n in 0..counts.calendars {
        let events = each + u64::from(n < extra);
        let name = if counts.calendars == 1 {
            "Takeout/Calendar/Personal.ics".to_owned()
        } else {
            format!("Takeout/Calendar/Calendar-{n}.ics")
        };
        files.push((name, calendar(n, events)));
    }
    if counts.messages > 0 {
        files.push((FILTERS.to_owned(), FILTERS_XML.as_bytes().to_vec()));
    }
    Built {
        files,
        manifest: Manifest {
            seed,
            profile: profile.name().to_owned(),
            messages: counts.messages,
            services: counts.services,
            contacts: counts.contacts,
            calendars: counts.calendars,
            events: counts.events,
        },
    }
}

pub fn write_zip(built: &Built, path: &Path) -> Result<(), String> {
    let bytes = zip_bytes(&built.files, built.manifest.seed)?;
    write_file(path, &bytes)
}

pub fn write_tgz(built: &Built, path: &Path) -> Result<(), String> {
    let bytes = tgz_bytes(&built.files, built.manifest.seed)?;
    write_file(path, &bytes)
}

/// Read an archive the way the app does: core approves it and finds its
/// numbered parts, then the plugin reads it, in a throwaway data folder.
pub fn inspect_takeout(path: &Path) -> Result<TakeoutSnapshot, String> {
    let gmail = "degoogle-gmail";
    let data = tempfile::tempdir().map_err(|err| err.to_string())?;
    let core = crate::open(data.path()).map_err(|err| err.to_string())?;
    core.install(gmail, &[]).map_err(|err| err.to_string())?;
    core.note_file(gmail, FILE_KEY, path)
        .map_err(|err| err.to_string())?;
    let ctx = core.context(gmail).map_err(|err| err.to_string())?;
    dealphabet_degoogle_gmail::inspect_takeout(&ctx).map_err(|err| err.to_string())
}

/// What `shape-check` prints. Paths, names, counts, header names, encodings,
/// and line endings. Never a header value, a domain, or a body.
pub fn shape_report(path: &Path) -> Result<String, String> {
    let snap = inspect_takeout(path)?;
    let mut out = String::new();
    out.push_str(&format!("messages: {}\n", snap.messages));
    out.push_str(&format!("mailbox bytes: {}\n", snap.mailbox_bytes));
    out.push_str(&format!("contacts: {}\n", snap.contacts));
    out.push_str(&format!("calendars: {}\n", snap.calendars));
    if snap.missing.is_empty() {
        out.push_str("missing: none\n");
    } else {
        out.push_str(&format!("missing: {}\n", snap.missing.join(", ")));
    }
    out.push_str("paths:\n");
    for path in &snap.paths {
        out.push_str(&format!("  {path}\n"));
    }
    out.push_str("header names:\n");
    for name in &snap.header_names {
        out.push_str(&format!("  {name}\n"));
    }
    out.push_str("charsets:\n");
    for name in &snap.charsets {
        out.push_str(&format!("  {name}\n"));
    }
    out.push_str("encodings:\n");
    for name in &snap.encodings {
        out.push_str(&format!("  {name}\n"));
    }
    out.push_str(&format!("line endings: {}\n", snap.line_endings));
    Ok(out)
}

const FIXTURE_README: &str = "\
# De-Google Gmail fixtures

Small archives for the Takeout reader. They are synthetic. None of them is a real export.

`cargo run -p dealphabet-testdata -- fixtures degoogle-gmail --out <folder>` writes this folder again. The bytes come from that command, so a second run matches.

| File | What it is |
| --- | --- |
| `takeout-truncated.zip` | A tiny archive cut off halfway through. |
| `takeout-not-takeout.zip` | A zip of unrelated files, with no Takeout folder. |
| `takeout-path-traversal.zip` | An entry whose path leaves the archive. |
| `takeout-no-mail.zip` | A Takeout folder with only a Drive-like file. |
| `takeout-localized.zip` | A Takeout folder whose mail folder is not named Mail. The names are placeholders until a shape check of a real export. |
| `mbox-empty.zip` | The `empty` profile: an empty mbox, an empty contacts file, and no calendar. |
| `takeout-split-missing-part/` | `takeout-001.zip` and `takeout-003.zip`, with part 2 absent. |
| `guide-v2-plus-new/` | D20 catalog v2, plus a shipped guide for `harbor-weekly.test`. Asserts nothing yet. GM-16, GM-31. |
| `guide-empty-heading.toml` | A service file whose section has an empty heading. Asserts nothing yet. APP-24, GM-16. |
| `guide-empty-text.toml` | A service file whose section has empty text. Asserts nothing yet. APP-24, GM-16. |
| `guide-link-not-https.toml` | Buttons on `http://`, `mailto:`, and `javascript:` addresses. Asserts nothing yet. GM-16, GM-31. |
| `own-note-long.txt` | A pasted note of 100,000 characters with mixed CRLF and LF, a tab, and CJK, ending in `DLPH-OWN-GUIDE-15-NOTE`. GM-31, GM-27. |
| `addr-inputs.toml` | D13 and the `addr-own` inputs, each listed as accepted or refused by the new-address check. GM-06, GM-24. |
| `setup-guide-missing.toml` | A provider snapshot whose one provider has no setup guide. No verdict yet, so it asserts only that the parser refuses it. GM-06. |

An archive over 4 GB is not stored here. The reader test forces the zip64 record on a small file instead.

`cargo run -p dealphabet-testdata -- shape-check degoogle-gmail <path>` prints folder paths, file names, counts, header names, charsets, encodings, and line endings. It does not print a header value. Read the output before sharing it.
";

/// Write the committed edge fixtures. `takeout-zip64` is a unit test, not a file.
pub fn write_fixtures(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|err| err.to_string())?;
    let tiny = build(Profile::Tiny, DEFAULT_SEED);
    let full = zip_bytes(&tiny.files, DEFAULT_SEED)?;
    let cut = &full[..full.len() / 2];
    write_file(&dir.join("takeout-truncated.zip"), cut)?;
    write_file(
        &dir.join("takeout-not-takeout.zip"),
        &zip_bytes(&[("notes/hello.txt".into(), b"placeholder".to_vec())], 1)?,
    )?;
    write_file(
        &dir.join("takeout-path-traversal.zip"),
        &zip_bytes(&[("../../outside.txt".into(), b"no".to_vec())], 1)?,
    )?;
    write_file(
        &dir.join("takeout-no-mail.zip"),
        &zip_bytes(
            &[("Takeout/Drive/notes.txt".into(), b"placeholder".to_vec())],
            1,
        )?,
    )?;
    let mbox = b"\
From a@lane-and-co.test Mon Oct 28 00:00:00 2026\n\
From: Shop <a@lane-and-co.test>\n\
\n\
Hi\n"
        .to_vec();
    write_file(
        &dir.join("takeout-localized.zip"),
        &zip_bytes(&[("Takeout/Courrier/Boite.mbox".into(), mbox)], 1)?,
    )?;
    let empty = build(Profile::Empty, DEFAULT_SEED);
    write_file(
        &dir.join("mbox-empty.zip"),
        &zip_bytes(&empty.files, DEFAULT_SEED)?,
    )?;
    let split = dir.join("takeout-split-missing-part");
    std::fs::create_dir_all(&split).map_err(|err| err.to_string())?;
    let one = zip_bytes(&tiny.files, DEFAULT_SEED)?;
    write_file(&split.join("takeout-001.zip"), &one)?;
    write_file(&split.join("takeout-003.zip"), &one)?;
    super::guides::write_fixtures(dir)?;
    super::addresses::write_fixtures(dir)?;
    super::providers::write_fixtures(dir)?;
    write_file(&dir.join("README.md"), FIXTURE_README.as_bytes())?;
    Ok(())
}

/// One organization per service. The first eight are one per category, so
/// `tiny` does not collapse into a single domain. Later services are
/// `harbor-<n>.test`. None of them sit under `example.test`.
pub(crate) fn service_host(index: u64) -> String {
    const NAMED: &[&str] = &[
        "amazon.com",
        "the-weekly-fern.test",
        "netflix.com",
        "linkedin.com",
        "first-harbor-bank.test",
        "github.com",
        "city-permits.test",
        "greenleaf-clinic.test",
        "spotify.com",
        "paypal.com",
        "facebookmail.com",
        "etsy-lane.test",
        "cloudbox-storage.test",
        "pinecone-social.test",
        "acme-widgets.test",
        "tax-office.test",
        "bluepeak-pharmacy.test",
        "oak-and-ore.test",
        "lane-and-co.test",
        "clock-shop.test",
    ];
    if let Some(host) = NAMED.get(index as usize) {
        (*host).to_owned()
    } else {
        format!("harbor-{index}.test")
    }
}

fn profile_mix(profile: Profile) -> u64 {
    match profile {
        Profile::Empty => 1,
        Profile::Tiny => 2,
        Profile::Small => 3,
        Profile::Typical => 4,
        Profile::Large => 5,
        Profile::Huge => 6,
    }
}

fn mbox(counts: &Counts, rng: &mut Rng) -> Vec<u8> {
    let labels = ["Receipts", "Travel", "Family", "News"];
    let mut out = String::new();
    for n in 0..counts.messages {
        let service = if counts.services == 0 {
            0
        } else {
            n % counts.services
        };
        let host = service_host(service);
        let addr = format!("notes@{host}");
        let user = if counts.messages > 0 && n % 3 == 0 {
            labels[rng.below(labels.len() as u64) as usize]
        } else {
            ""
        };
        // Inbound mail stays in Inbox. A Sent label here would point at the
        // user's own address, and the scan would file that address as a service.
        let label_header = if user.is_empty() {
            "All Mail,Inbox".to_owned()
        } else {
            format!("All Mail,Inbox,{user}")
        };
        let thread = n / 2;
        out.push_str(&format!(
            "From {addr} Mon Oct 28 00:00:00 2026\n\
             From: Service {service} <{addr}>\n\
             To: {ACCOUNT}\n\
             Subject: Note {n}\n\
             Date: Tue, 28 Oct 2026 00:00:00 +0000\n\
             Message-ID: <{n}.{thread}@{host}>\n\
             X-Gmail-Labels: {label_header}\n\
             X-GM-THRID: {thread}\n\
             Content-Type: text/plain; charset=UTF-8\n\
             Content-Transfer-Encoding: 7bit\n\
             \n\
             DLPH-CANARY-BODY-{n}\n\
             \n"
        ));
    }
    out.into_bytes()
}

fn vcards(n: u64) -> Vec<u8> {
    // People use the reserved personal domains. A service never does.
    const PERSONAL: &[&str] = &["example.com", "example.org", "example.net"];
    let mut out = String::new();
    // D06: some contacts have no email, and some have two (GM-19).
    for i in 0..n {
        let host = PERSONAL[(i % PERSONAL.len() as u64) as usize];
        let emails = match (i % 5 == 4, i % 3 == 0) {
            (true, _) => String::new(),
            (false, true) => format!("EMAIL:person-{i}@{host}\nEMAIL:person-{i}.work@{host}\n"),
            (false, false) => format!("EMAIL:person-{i}@{host}\n"),
        };
        out.push_str(&format!(
            "BEGIN:VCARD\n\
             VERSION:3.0\n\
             FN:Person {i}\n\
             {emails}\
             END:VCARD\n"
        ));
    }
    out.into_bytes()
}

/// A contacts file for one group, to add to or replace `build`'s (GM-08).
pub fn contact_group(name: &str, contacts: u64) -> (String, Vec<u8>) {
    (
        format!("Takeout/Contacts/{name}/{name}.vcf"),
        vcards(contacts),
    )
}

/// Add an Inbox message to the mbox: `line` bytes of body on one line, and
/// no blank line after the headers when `open_headers` is set (GM-07).
pub fn add_long_line_message(built: &mut Built, line: usize, open_headers: bool) -> Vec<u8> {
    let mut message = b"From long-line@example.test Mon Oct 28 00:00:00 2026\n\
                        X-Gmail-Labels: Inbox\n\
                        From: Long Line <long-line@example.test>\n"
        .to_vec();
    if !open_headers {
        message.push(b'\n');
    }
    message.extend(std::iter::repeat_n(b'y', line));
    message.extend_from_slice(b"\nDLPH-CANARY-BODY-LONG\n");
    let (_, mbox) = built
        .files
        .iter_mut()
        .find(|(name, _)| name == MBOX)
        .expect("build always writes an mbox");
    mbox.extend_from_slice(&message);
    message
}

fn calendar(index: u64, events: u64) -> Vec<u8> {
    let mut out = String::from("BEGIN:VCALENDAR\nVERSION:2.0\nPRODID:-//Dealphabet testdata//EN\n");
    for n in 0..events {
        out.push_str(&format!(
            "BEGIN:VEVENT\n\
             UID:event-{index}-{n}@gmail.test\n\
             DTSTART:20261028T090000Z\n\
             SUMMARY:Event {n}\n\
             END:VEVENT\n"
        ));
    }
    out.push_str("END:VCALENDAR\n");
    out.into_bytes()
}

fn stamp(seed: u64) -> DateTime {
    let second = (seed % 60) as u8;
    DateTime::from_date_and_time(2026, 10, 28, 0, 0, second)
        .expect("2026-10-28 is a valid zip time")
}

fn mtime(seed: u64) -> u64 {
    1_761_619_200 + (seed % 86_400)
}

fn zip_bytes(files: &[(String, Vec<u8>)], seed: u64) -> Result<Vec<u8>, String> {
    let mut cursor = Cursor::new(Vec::new());
    {
        let mut writer = ZipWriter::new(&mut cursor);
        let options = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .last_modified_time(stamp(seed))
            .unix_permissions(0o644);
        for (name, body) in files {
            writer
                .start_file(name, options)
                .map_err(|err| err.to_string())?;
            writer.write_all(body).map_err(|err| err.to_string())?;
        }
        writer.finish().map_err(|err| err.to_string())?;
    }
    Ok(cursor.into_inner())
}

fn tgz_bytes(files: &[(String, Vec<u8>)], seed: u64) -> Result<Vec<u8>, String> {
    let when = mtime(seed);
    let cursor = Cursor::new(Vec::new());
    let encoder = flate2::GzBuilder::new()
        .mtime(u32::try_from(when).unwrap_or(0))
        .operating_system(3)
        .write(cursor, Compression::new(6));
    let mut builder = Builder::new(encoder);
    for (name, body) in files {
        let mut header = tar::Header::new_gnu();
        header.set_size(body.len() as u64);
        header.set_mode(0o644);
        header.set_mtime(when);
        header.set_cksum();
        builder
            .append_data(&mut header, name, Cursor::new(body))
            .map_err(|err| err.to_string())?;
    }
    let encoder = builder.into_inner().map_err(|err| err.to_string())?;
    let cursor = encoder.finish().map_err(|err| err.to_string())?;
    Ok(cursor.into_inner())
}

fn write_file(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
        }
    }
    let mut file = File::create(path).map_err(|err| err.to_string())?;
    file.write_all(bytes).map_err(|err| err.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_counts_match_the_spec() {
        assert_eq!(counts(Profile::Empty).messages, 0);
        assert_eq!(counts(Profile::Tiny).messages, 25);
        assert_eq!(counts(Profile::Tiny).services, 8);
        assert_eq!(counts(Profile::Tiny).contacts, 6);
        assert_eq!(counts(Profile::Tiny).events, 12);
        assert_eq!(counts(Profile::Small).messages, 600);
        assert_eq!(counts(Profile::Typical).messages, 9_000);
        assert_eq!(counts(Profile::Large).messages, 60_000);
        assert_eq!(counts(Profile::Huge).messages, 250_000);
    }

    #[test]
    fn the_same_seed_writes_the_same_zip_and_tgz() {
        let built = build(Profile::Tiny, DEFAULT_SEED);
        let dir = tempfile::tempdir().unwrap();
        let zip_a = dir.path().join("a.zip");
        let zip_b = dir.path().join("b.zip");
        write_zip(&built, &zip_a).unwrap();
        write_zip(&built, &zip_b).unwrap();
        assert_eq!(
            std::fs::read(&zip_a).unwrap(),
            std::fs::read(&zip_b).unwrap()
        );
        let mut archive = zip::ZipArchive::new(File::open(&zip_a).unwrap()).unwrap();
        assert_eq!(
            archive.by_index(0).unwrap().last_modified(),
            Some(stamp(DEFAULT_SEED))
        );
        let tgz_a = dir.path().join("a.tgz");
        let tgz_b = dir.path().join("b.tgz");
        write_tgz(&built, &tgz_a).unwrap();
        write_tgz(&built, &tgz_b).unwrap();
        assert_eq!(
            std::fs::read(&tgz_a).unwrap(),
            std::fs::read(&tgz_b).unwrap()
        );
        let decoder = flate2::read::GzDecoder::new(File::open(&tgz_a).unwrap());
        let mut archive = tar::Archive::new(decoder);
        let entry = archive.entries().unwrap().next().unwrap().unwrap();
        assert_eq!(entry.header().mtime().unwrap(), mtime(DEFAULT_SEED));
    }

    #[test]
    fn a_tiny_archive_matches_its_manifest_and_hides_bodies() {
        let built = build(Profile::Tiny, DEFAULT_SEED);
        let vcf = &built
            .files
            .iter()
            .find(|(n, _)| n.ends_with(".vcf"))
            .unwrap()
            .1;
        let ics = &built
            .files
            .iter()
            .find(|(n, _)| n.ends_with(".ics"))
            .unwrap()
            .1;
        let vcf = String::from_utf8(vcf.clone()).unwrap();
        let ics = String::from_utf8(ics.clone()).unwrap();
        assert_eq!(vcf.matches("BEGIN:VCARD").count(), 6);
        assert_eq!(ics.matches("BEGIN:VEVENT").count(), 12);
        let dir = tempfile::tempdir().unwrap();
        let zip = dir.path().join("tiny.zip");
        let tgz = dir.path().join("tiny.tgz");
        write_zip(&built, &zip).unwrap();
        write_tgz(&built, &tgz).unwrap();
        for path in [&zip, &tgz] {
            let snap = inspect_takeout(path).unwrap();
            assert_eq!(snap.messages, built.manifest.messages);
            assert_eq!(snap.contacts, built.manifest.contacts);
            assert_eq!(snap.calendars, built.manifest.calendars);
            assert_eq!(snap.domains.len() as u64, built.manifest.services);
            assert!(snap.missing.is_empty());
            assert!(!format!("{snap:?}").contains("DLPH-CANARY-BODY"));
            let report = shape_report(path).unwrap();
            assert!(report.contains("messages: 25\n"));
            assert!(report.contains("line endings: lf\n"));
            assert!(report.contains("header names:\n"));
            assert!(report.contains("\n  from\n"));
            assert!(report.contains("encodings:\n"));
            assert!(report.contains("\n  7bit\n"));
            assert!(report.contains("charsets:\n"));
            assert!(report.contains("\n  utf-8\n"));
            assert!(!report.contains("example.test"));
            let mbox = String::from_utf8(
                built
                    .files
                    .iter()
                    .find(|(name, _)| name.ends_with(".mbox"))
                    .unwrap()
                    .1
                    .clone(),
            )
            .unwrap();
            assert!(!mbox.contains("example.test"));
            assert!(!mbox.contains("example.com"));
            assert!(!mbox.contains("@mailchimp.com"));
            assert!(!mbox.contains("Sent"));
            let mut orgs = std::collections::BTreeSet::new();
            for line in mbox.lines().filter(|line| line.contains("From: Service")) {
                let host = line.rsplit('@').next().unwrap().trim_end_matches('>');
                let mut labels = host.rsplit('.');
                let tld = labels.next().unwrap();
                let name = labels.next().unwrap();
                orgs.insert(format!("{name}.{tld}"));
            }
            assert_eq!(orgs.len() as u64, built.manifest.services);
            assert!(!report.contains("DLPH-CANARY"));
            assert!(!report.contains("mara.lindqvist"));
        }
    }

    #[test]
    fn an_empty_archive_has_no_mail_and_no_calendar() {
        let built = build(Profile::Empty, DEFAULT_SEED);
        let dir = tempfile::tempdir().unwrap();
        let zip = dir.path().join("empty.zip");
        write_zip(&built, &zip).unwrap();
        let snap = inspect_takeout(&zip).unwrap();
        assert_eq!(snap.messages, 0);
        assert_eq!(snap.contacts, 0);
        assert_eq!(snap.calendars, 0);
        assert_eq!(snap.missing, vec!["calendars".to_owned()]);
        assert!(snap.domains.is_empty());
    }

    #[test]
    fn fixtures_fail_or_read_as_their_names_say() {
        let dir = tempfile::tempdir().unwrap();
        write_fixtures(dir.path()).unwrap();
        let err = inspect_takeout(&dir.path().join("takeout-truncated.zip")).unwrap_err();
        assert!(err.contains("incomplete"), "{err}");
        let err = inspect_takeout(&dir.path().join("takeout-not-takeout.zip")).unwrap_err();
        assert!(err.contains("does not look like"), "{err}");
        let err = inspect_takeout(&dir.path().join("takeout-path-traversal.zip")).unwrap_err();
        assert!(err.contains("leaves its folder"), "{err}");
        let snap = inspect_takeout(&dir.path().join("takeout-no-mail.zip")).unwrap();
        assert_eq!(snap.messages, 0);
        assert_eq!(snap.missing, vec!["mail", "contacts", "calendars"]);
        let snap = inspect_takeout(&dir.path().join("takeout-localized.zip")).unwrap();
        assert_eq!(snap.messages, 0);
        assert!(snap.missing.iter().any(|item| item == "mail"));
        let snap = inspect_takeout(&dir.path().join("mbox-empty.zip")).unwrap();
        assert_eq!(snap.messages, 0);
        assert_eq!(snap.contacts, 0);
        assert!(snap.missing.iter().any(|item| item == "calendars"));
        let split = dir
            .path()
            .join("takeout-split-missing-part/takeout-001.zip");
        let err = inspect_takeout(&split).unwrap_err();
        assert!(err.contains("Part 2 of 3 is missing"), "{err}");
    }

    #[test]
    fn committed_fixtures_match_a_fresh_write() {
        let committed = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/degoogle-gmail");
        let fresh = tempfile::tempdir().unwrap();
        write_fixtures(fresh.path()).unwrap();
        for name in [
            "README.md",
            "takeout-truncated.zip",
            "takeout-not-takeout.zip",
            "takeout-path-traversal.zip",
            "takeout-no-mail.zip",
            "takeout-localized.zip",
            "mbox-empty.zip",
            "takeout-split-missing-part/takeout-001.zip",
            "takeout-split-missing-part/takeout-003.zip",
            "guide-v2-plus-new/first-harbor-bank.toml",
            "guide-v2-plus-new/city-permits.toml",
            "guide-v2-plus-new/greenleaf-clinic.toml",
            "guide-v2-plus-new/harbor-weekly.toml",
            "guide-empty-heading.toml",
            "guide-empty-text.toml",
            "guide-link-not-https.toml",
            "own-note-long.txt",
            "addr-inputs.toml",
            "setup-guide-missing.toml",
        ] {
            let expected = std::fs::read(fresh.path().join(name)).unwrap();
            let got = std::fs::read(committed.join(name))
                .unwrap_or_else(|_| panic!("missing committed fixture {name}"));
            assert_eq!(got, expected, "{name} drifted from the fixture writer");
        }
    }
}
