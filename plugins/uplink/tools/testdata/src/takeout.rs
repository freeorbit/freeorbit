//! Packing a synthetic Google Takeout: zip and tgz with fixed stamps, so the
//! same files and seed always give the same bytes, and the reader the
//! shape check and the fixtures use. The datasets that fill an archive live
//! in their own modules (DS-GM-23 `checklist_mailbox`, DS-GM-27 `assess`, and later).

use std::fs::File;
use std::io::{Cursor, Write};
use std::path::Path;

use flate2::Compression;
use freeorbit_uplink::{TakeoutSnapshot, FILE_KEY};
use tar::Builder;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipWriter};

/// Where Gmail's filter file goes. Placeholder until a shape check of a real
/// export says where Takeout puts it.
pub const FILTERS: &str = "Takeout/Mail/User Settings/Filters.xml";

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

pub fn write_zip(built: &Built, path: &Path) -> Result<(), String> {
    let bytes = zip_bytes(&built.files, built.manifest.seed)?;
    write_file(path, &bytes)
}

pub fn write_tgz(built: &Built, path: &Path) -> Result<(), String> {
    let bytes = tgz_bytes(&built.files, built.manifest.seed)?;
    write_file(path, &bytes)
}

/// Read an archive the way the app does: core approves it and the export's
/// other numbered parts beside it, then the plugin reads it, in a throwaway
/// data folder.
pub fn inspect_takeout(path: &Path) -> Result<TakeoutSnapshot, String> {
    let uplink = freeorbit_uplink::ID;
    let data = tempfile::tempdir().map_err(|err| err.to_string())?;
    let core = crate::open(data.path()).map_err(|err| err.to_string())?;
    core.install(uplink, &[]).map_err(|err| err.to_string())?;
    core.note_file(uplink, FILE_KEY, path)
        .map_err(|err| err.to_string())?;
    // The export's other numbered parts beside it, as "Add them" adds them.
    core.add_offered(uplink, FILE_KEY)
        .map_err(|err| err.to_string())?;
    let ctx = core.context(uplink).map_err(|err| err.to_string())?;
    freeorbit_uplink::inspect_takeout(&ctx).map_err(|err| err.to_string())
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

fn stamp(seed: u64) -> DateTime {
    let second = (seed % 60) as u8;
    DateTime::from_date_and_time(2026, 10, 28, 0, 0, second)
        .expect("2026-10-28 is a valid zip time")
}

fn mtime(seed: u64) -> u64 {
    1_761_619_200 + (seed % 86_400)
}

pub(crate) fn zip_bytes(files: &[(String, Vec<u8>)], seed: u64) -> Result<Vec<u8>, String> {
    zip_with(files, zip_options(seed))
}

/// The same archive, with the zip64 record forced on every entry.
pub(super) fn zip64_bytes(files: &[(String, Vec<u8>)], seed: u64) -> Result<Vec<u8>, String> {
    zip_with(files, zip_options(seed).large_file(true))
}

pub(super) fn zip_options(seed: u64) -> SimpleFileOptions {
    SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .last_modified_time(stamp(seed))
        .unix_permissions(0o644)
}

fn zip_with(files: &[(String, Vec<u8>)], options: SimpleFileOptions) -> Result<Vec<u8>, String> {
    let mut cursor = Cursor::new(Vec::new());
    {
        let mut writer = ZipWriter::new(&mut cursor);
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

pub(super) fn tgz_bytes(files: &[(String, Vec<u8>)], seed: u64) -> Result<Vec<u8>, String> {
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

pub(crate) fn write_file(path: &Path, bytes: &[u8]) -> Result<(), String> {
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
    use std::path::PathBuf;

    use freeorbit_core::Core;
    use freeorbit_plugin_api::{JobRun, JobState};
    use freeorbit_uplink::{
        clear_takeout, read_takeout, takeout_summary, JOB_KIND, JOB_PART, JOB_TITLE,
    };

    use super::*;
    use crate::assess::{self, Profile};
    use crate::DEFAULT_SEED;

    const UPLINK: &str = freeorbit_uplink::ID;

    fn files(profile: Profile) -> Vec<(String, Vec<u8>)> {
        assess::build(profile, DEFAULT_SEED)
            .files()
            .cloned()
            .collect()
    }

    #[test]
    fn the_same_seed_writes_the_same_zip_and_tgz() {
        let files = files(Profile::Tiny);
        let zip_a = zip_bytes(&files, DEFAULT_SEED).unwrap();
        assert_eq!(zip_a, zip_bytes(&files, DEFAULT_SEED).unwrap());
        let mut archive = zip::ZipArchive::new(Cursor::new(&zip_a)).unwrap();
        assert_eq!(
            archive.by_index(0).unwrap().last_modified(),
            Some(stamp(DEFAULT_SEED))
        );
        let tgz_a = tgz_bytes(&files, DEFAULT_SEED).unwrap();
        assert_eq!(tgz_a, tgz_bytes(&files, DEFAULT_SEED).unwrap());
        let decoder = flate2::read::GzDecoder::new(Cursor::new(&tgz_a));
        let mut archive = tar::Archive::new(decoder);
        let entry = archive.entries().unwrap().next().unwrap().unwrap();
        assert_eq!(entry.header().mtime().unwrap(), mtime(DEFAULT_SEED));
    }

    #[test]
    fn the_shape_report_of_d27_tiny_names_no_value() {
        let archive = assess::build(Profile::Tiny, DEFAULT_SEED);
        let counts = assess::counts(&archive);
        let files: Vec<_> = archive.files().cloned().collect();
        let dir = tempfile::tempdir().unwrap();
        for (name, bytes) in [
            ("tiny.zip", zip_bytes(&files, DEFAULT_SEED).unwrap()),
            ("tiny.tgz", tgz_bytes(&files, DEFAULT_SEED).unwrap()),
        ] {
            let path = dir.path().join(name);
            write_file(&path, &bytes).unwrap();
            let snap = inspect_takeout(&path).unwrap();
            assert_eq!(snap.messages, counts.messages);
            assert_eq!(snap.contacts, counts.contacts);
            assert_eq!(snap.calendars, counts.calendars);
            assert!(snap.missing.is_empty());
            let report = shape_report(&path).unwrap();
            assert!(report.contains(&format!("messages: {}\n", counts.messages)));
            assert!(report.contains("header names:\n"));
            assert!(report.contains("\n  from\n"));
            assert!(report.contains("encodings:\n"));
            assert!(report.contains("charsets:\n"));
            assert!(!report.contains("DLPH-"), "R-GM-21: no canary or marker");
            assert!(!report.contains("mara.lindqvist"));
            assert!(!report.contains("netflix"), "no domain");
        }
    }

    #[test]
    fn an_empty_archive_has_no_mail_and_no_calendar() {
        let dir = tempfile::tempdir().unwrap();
        let zip = dir.path().join("empty.zip");
        write_file(
            &zip,
            &zip_bytes(&files(Profile::Empty), DEFAULT_SEED).unwrap(),
        )
        .unwrap();
        let snap = inspect_takeout(&zip).unwrap();
        assert_eq!(snap.messages, 0);
        assert_eq!(snap.contacts, 0);
        assert_eq!(snap.calendars, 0);
        assert_eq!(snap.missing, vec!["calendars".to_owned()]);
        assert!(snap.domains.is_empty());
    }

    /// A fresh install with this DS-GM-27 profile chosen as `Takeout.zip`.
    fn chosen(profile: Profile) -> (tempfile::TempDir, Core, PathBuf, assess::Counts) {
        let dir = tempfile::tempdir().unwrap();
        let core = crate::open(dir.path()).unwrap();
        core.install(UPLINK, &[]).unwrap();
        let path = dir.path().join("Takeout.zip");
        let archive = assess::build(profile, DEFAULT_SEED);
        let files: Vec<_> = archive.files().cloned().collect();
        write_file(&path, &zip_bytes(&files, DEFAULT_SEED).unwrap()).unwrap();
        core.note_file(UPLINK, FILE_KEY, &path).unwrap();
        (dir, core, path, assess::counts(&archive))
    }

    #[test]
    fn a_takeout_is_named_before_it_is_read_and_the_file_stays_put() {
        // GM-01.2
        let (_dir, core, path, counts) = chosen(Profile::Tiny);
        let before = std::fs::read(&path).unwrap();
        let noted = core.note_file(UPLINK, FILE_KEY, &path).unwrap();
        assert_eq!(noted.name, "Takeout.zip");
        assert!(noted.bytes > 0);
        let ctx = core.context(UPLINK).unwrap();
        assert!(takeout_summary(&ctx).unwrap().is_none());

        assert_eq!(read_takeout(&ctx, &mut || false).unwrap(), JobRun::Finished);
        assert_eq!(std::fs::read(&path).unwrap(), before);
        let summary = takeout_summary(&ctx).unwrap().unwrap();
        assert_eq!(summary.messages, counts.messages);
        assert_eq!(summary.contacts, counts.contacts);
        assert_eq!(summary.calendars, counts.calendars);
        assert_eq!(summary.service_estimate, counts.service_estimate);
        assert!(summary.missing.is_empty());
        assert!(!format!("{summary:?}").contains("DLPH-"));
        assert!(!format!("{summary:?}").contains("netflix.com"));

        clear_takeout(&ctx).unwrap();
        core.forget_file(UPLINK, FILE_KEY).unwrap();
        let ctx = core.context(UPLINK).unwrap();
        assert!(ctx.file(FILE_KEY).unwrap().is_none());
        assert!(takeout_summary(&ctx).unwrap().is_none());
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }

    #[test]
    fn a_paused_read_resumes_without_counting_twice() {
        let (_dir, core, _path, counts) = chosen(Profile::Small);
        let ctx = core.context(UPLINK).unwrap();
        let mut checks = 0u32;
        let paused = read_takeout(&ctx, &mut || {
            checks += 1;
            checks > 2
        })
        .unwrap();
        assert_eq!(paused, JobRun::Paused);
        assert!(takeout_summary(&ctx).unwrap().is_none());
        assert_eq!(read_takeout(&ctx, &mut || false).unwrap(), JobRun::Finished);
        let summary = takeout_summary(&ctx).unwrap().unwrap();
        assert_eq!(summary.messages, counts.messages);
        assert_eq!(summary.service_estimate, counts.service_estimate);
    }

    #[test]
    fn the_job_thread_finishes_the_read() {
        let (_dir, core, _path, counts) = chosen(Profile::Tiny);
        core.start_job(UPLINK, JOB_KIND, JOB_TITLE, JOB_PART)
            .unwrap();
        let ctx = core.context(UPLINK).unwrap();
        let mut found = None;
        for _ in 0..100 {
            found = takeout_summary(&ctx).unwrap();
            if found.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let summary = found.expect("the job thread should finish the read");
        assert_eq!(summary.messages, counts.messages);
        assert!(!format!("{summary:?}").contains("DLPH-"));
        let job = core
            .jobs()
            .unwrap()
            .into_iter()
            .find(|job| job.kind == JOB_KIND)
            .unwrap();
        assert_eq!(job.state, JobState::Done);
    }
}
