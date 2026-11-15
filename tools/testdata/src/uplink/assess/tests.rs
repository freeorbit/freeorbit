use std::path::{Path, PathBuf};

use freeorbit_uplink as gmail;

use super::*;
use crate::scenarios::build as build_state;
use crate::uplink::takeout::inspect_takeout;
use crate::DEFAULT_SEED;

const UPLINK: &str = freeorbit_uplink::ID;

fn written(profile: Profile, form: Form) -> (tempfile::TempDir, Vec<PathBuf>) {
    let dir = tempfile::tempdir().unwrap();
    let parts = write_parts(&build(profile, DEFAULT_SEED), form, dir.path()).unwrap();
    (dir, parts)
}

/// The summary the app reads equals the manifest's counts (GM-02).
fn assert_summary_is_the_manifest(profile: Profile, part: &Path) {
    let expected = counts(&build(profile, DEFAULT_SEED));
    let snap = inspect_takeout(part).unwrap();
    assert_eq!(snap.messages, expected.messages, "{profile:?}");
    assert_eq!(snap.mailbox_bytes, expected.mailbox_bytes, "{profile:?}");
    assert_eq!(snap.contacts, expected.contacts, "{profile:?}");
    assert_eq!(snap.calendars, expected.calendars, "{profile:?}");
    assert_eq!(
        snap.domains.len() as u64,
        expected.service_estimate,
        "{profile:?}"
    );
    let events: u64 = snap.calendar_list.iter().map(|(_, n)| n).sum();
    assert_eq!(events, expected.events, "{profile:?}");
}

#[test]
fn each_profile_has_core_mds_counts() {
    for (profile, contacts, calendars, events, parts) in [
        (Profile::Empty, 0, 0, 0, 1),
        (Profile::Tiny, 6, 1, 12, 1),
        (Profile::Small, 60, 2, 150, 1),
        (Profile::Typical, 400, 4, 1_500, 1),
        (Profile::Ines, 0, 0, 0, 1),
    ] {
        let archive = build(profile, DEFAULT_SEED);
        let got = counts(&archive);
        assert_eq!(
            (got.contacts, got.calendars, got.events, archive.parts.len()),
            (contacts, calendars, events, parts),
            "{profile:?}"
        );
    }
    assert_eq!(counts(&build(Profile::Empty, DEFAULT_SEED)).messages, 0);
    let ines = counts(&build(Profile::Ines, DEFAULT_SEED));
    assert_eq!((ines.messages, ines.service_estimate), (7, 2));
    let small = counts(&build(Profile::Small, DEFAULT_SEED));
    assert!(
        small.spam > 0 && small.trash > 0 && small.drafts > 0,
        "{small:?}"
    );
    assert_eq!(Profile::Large.parts(), 3);
    assert_eq!(
        Profile::Large.people(),
        People {
            contacts: 2_500,
            groups: 8,
            calendars: 8,
            events: 10_000
        }
    );
}

#[test]
fn the_app_reads_each_profile_as_its_manifest_says() {
    // R-GM-43
    for profile in [
        Profile::Empty,
        Profile::Tiny,
        Profile::Small,
        Profile::Typical,
        Profile::Ines,
    ] {
        let (_dir, parts) = written(profile, Form::Zip);
        assert_summary_is_the_manifest(profile, &parts[0]);
    }
    let (_dir, parts) = written(Profile::Small, Form::Tgz);
    assert_summary_is_the_manifest(Profile::Small, &parts[0]);
    let ines = inspect_takeout(&written(Profile::Ines, Form::Zip).1[0]).unwrap();
    assert_eq!(ines.missing, ["calendars"]);
    assert_eq!(ines.owner.as_deref(), Some("ines.varga@gmail.test"));
}

#[test]
fn large_comes_in_three_parts_and_any_part_finds_the_others() {
    // GM-01.3
    let archive = build(Profile::Large, DEFAULT_SEED);
    assert_eq!(counts(&archive).messages, 60_000);
    let dir = tempfile::tempdir().unwrap();
    let parts = write_parts(&archive, Form::Zip, dir.path()).unwrap();
    let names: Vec<_> = parts
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        names,
        [
            "takeout-20261028T000000Z-001.zip",
            "takeout-20261028T000000Z-002.zip",
            "takeout-20261028T000000Z-003.zip"
        ]
    );
    assert_summary_is_the_manifest(Profile::Large, &parts[1]);
}

/// The bytes come from the seed alone, so no real archive, mailbox, or
/// person enters the generator (R-GM-20).
// R-GM-20
#[test]
fn the_same_seed_writes_the_same_bytes() {
    for profile in [Profile::Empty, Profile::Small, Profile::Ines] {
        for form in [Form::Zip, Form::Tgz] {
            let one = pack(&build(profile, DEFAULT_SEED), form).unwrap();
            let two = pack(&build(profile, DEFAULT_SEED), form).unwrap();
            assert_eq!(one, two, "{profile:?} {form:?}");
        }
        let archive = build(profile, DEFAULT_SEED);
        assert_eq!(
            manifest_json(&archive, Form::Zip).unwrap(),
            manifest_json(&archive, Form::Zip).unwrap()
        );
    }
    assert_ne!(
        pack(&build(Profile::Small, 1), Form::Zip).unwrap(),
        pack(&build(Profile::Small, DEFAULT_SEED), Form::Zip).unwrap()
    );
}

#[test]
fn markers_and_canaries_sit_only_where_allowed() {
    let archive = build(Profile::Small, DEFAULT_SEED);
    for (name, bytes) in archive.files() {
        let text = String::from_utf8_lossy(bytes);
        let (own, other) = if name == MBOX {
            ("DLPH-D23-", "DLPH-D27-")
        } else {
            ("DLPH-D27-", "DLPH-D23-")
        };
        assert!(text.contains(own), "{name}");
        assert!(
            !text.contains(other),
            "{name}: DS-GM-23 mail keeps DS-GM-23, the rest is DS-GM-27's (R-GM-101)"
        );
        assert!(
            !text.replace(own, "").contains("DLPH-"),
            "{name}: one range (R-GM-29)"
        );
        assert!(
            !text.contains(PATH_FOLDER),
            "{name}: the path canary is only a folder name"
        );
    }
    let contacts = String::from_utf8_lossy(&people::contacts(Profile::Small.people())).into_owned();
    assert_eq!(contacts.matches(people::CONTACT_CANARY).count(), 1);
    for (name, _) in [
        ("Ada Brennan", 0),
        ("Zoë Ñúñez-Gómez", 0),
        ("Анна Петрова", 0),
        ("山田 花子", 0),
        ("ليلى حداد", 0),
        ("Moonbeam", 0),
        ("Maximiliana Theodora von Achternbusch-Pfeilschifter", 0),
    ] {
        assert!(contacts.contains(name), "{name}");
    }
    for profile in Profile::EVERY
        .into_iter()
        .filter(|p| !matches!(p, Profile::Large | Profile::Huge))
    {
        let manifest = manifest_json(&build(profile, DEFAULT_SEED), Form::Zip).unwrap();
        assert!(!manifest.contains('@') && !manifest.contains("CANARY-CONTACT"));
    }
}

#[test]
fn tomas_gets_d27s_mail_over_imap_in_each_folder() {
    let filled = imap::mailbox(Profile::Small, DEFAULT_SEED);
    let small = counts(&build(Profile::Small, DEFAULT_SEED));
    let unique: std::collections::BTreeSet<_> = filled.iter().map(|(_, _, raw)| raw).collect();
    assert_eq!(
        unique.len() as u64,
        small.messages,
        "R-GM-97: the same mail"
    );
    let folders = imap::folder_counts(Profile::Small, DEFAULT_SEED);
    let count = |name: &str| folders.iter().find(|(f, _)| *f == name).unwrap().1;
    assert_eq!(count("[Gmail]/Spam"), small.spam);
    assert_eq!(count("[Gmail]/Trash"), small.trash);
    assert_eq!(count("[Gmail]/Drafts"), small.drafts);
    assert_eq!(count("INBOX") + small.drafts, count("[Gmail]/All Mail"));
    for (_, _, raw) in &filled {
        assert!(raw.contains("To: =?UTF-8?Q?Tom=C3=A1s_Okafor?= <tomas.okafor@gmail.test>"));
        assert!(!raw.starts_with("From "), "no mbox line");
        assert!(!raw.contains(imap::PASSWORD));
    }
}

/// Each part's bytes and modified time (R-GM-94).
fn hashes(folder: &Path) -> Vec<(String, String, std::time::SystemTime)> {
    let mut out: Vec<_> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| {
            let path = entry.unwrap().path();
            let meta = std::fs::metadata(&path).unwrap();
            (
                path.file_name().unwrap().to_string_lossy().into_owned(),
                sha256(&std::fs::read(&path).unwrap()),
                meta.modified().unwrap(),
            )
        })
        .collect();
    out.sort();
    out
}

/// Every file under `dir`, the archive folder left out.
fn home_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.ends_with(PATH_FOLDER) {
            continue;
        }
        if path.is_dir() {
            home_files(&path, out);
        } else {
            out.push(path);
        }
    }
}

#[test]
fn the_assess_states_hold_what_they_say_and_leave_the_archive_alone() {
    // GM-01.2, GM-01.8, GM-01.4, GM-13.7
    let (dir, core) = build_state("gmail-assess-picked");
    let ctx = core.context(UPLINK).unwrap();
    let file = ctx.file(gmail::FILE_KEY).unwrap().unwrap();
    assert_eq!(file.name, "takeout-20261028T000000Z-001.zip");
    let folder = dir.path().join(PATH_FOLDER);
    assert_eq!(
        file.bytes,
        std::fs::metadata(folder.join(&file.name)).unwrap().len()
    );
    assert!(gmail::takeout_summary(&ctx).unwrap().is_none());
    let before = hashes(&folder);
    gmail::read_takeout(&ctx, &mut || false).unwrap();
    crate::uplink::read_scan(&ctx, &mut || false).unwrap();
    assert_eq!(
        hashes(&folder),
        before,
        "R-GM-94: read and scan change nothing"
    );

    let (dir, core) = build_state("gmail-assess-parts-missing");
    let ctx = core.context(UPLINK).unwrap();
    let file = ctx.file(gmail::FILE_KEY).unwrap().unwrap();
    // Picking 002 finds 001 beside it; the app names an archive by its first part.
    assert_eq!(file.name, "takeout-20261028T000000Z-001.zip");
    assert_eq!(file.parts, 2, "001 and 002 are found; 003 is absent");
    // GM-01.8: a missing last part cannot be seen, so the parts read are named.
    let status = gmail::prepare_status(&ctx, None, None).unwrap();
    assert_eq!(
        status.file_last_part.as_deref(),
        Some("takeout-20261028T000000Z-002.zip")
    );
    assert!(!dir
        .path()
        .join(PATH_FOLDER)
        .join("takeout-20261028T000000Z-003.zip")
        .exists());

    let (_dir, core) = build_state("gmail-assess-empty");
    let summary = gmail::takeout_summary(&core.context(UPLINK).unwrap())
        .unwrap()
        .unwrap();
    assert_eq!(
        (
            summary.messages,
            summary.contacts,
            summary.calendars,
            summary.service_estimate
        ),
        (0, 0, 0, 0)
    );

    let (_dir, core) = build_state("gmail-assess-ines");
    let summary = gmail::takeout_summary(&core.context(UPLINK).unwrap())
        .unwrap()
        .unwrap();
    assert_eq!(
        (
            summary.messages,
            summary.contacts,
            summary.calendars,
            summary.service_estimate
        ),
        (7, 0, 0, 2)
    );

    let (dir, core) = build_state("gmail-assess-summary");
    let summary = gmail::takeout_summary(&core.context(UPLINK).unwrap())
        .unwrap()
        .unwrap();
    let small = counts(&build(Profile::Small, DEFAULT_SEED));
    assert_eq!(
        (
            summary.messages,
            summary.mailbox_bytes,
            summary.contacts,
            summary.calendars
        ),
        (small.messages, small.mailbox_bytes, 60, 2)
    );
    assert_eq!(summary.service_estimate, small.service_estimate);
    assert!(!format!("{summary:?}").contains("DLPH-"));
    let place = core.journey_place().unwrap().unwrap();
    assert_eq!(place.part, "prepare");
    let folder = dir.path().join(PATH_FOLDER);
    let before = hashes(&folder);

    let (dir, core) = build_state("gmail-assess-forgotten");
    let ctx = core.context(UPLINK).unwrap();
    assert!(ctx.file(gmail::FILE_KEY).unwrap().is_none());
    assert!(gmail::takeout_summary(&ctx).unwrap().is_none());
    assert_eq!(
        hashes(&dir.path().join(PATH_FOLDER)).len(),
        before.len(),
        "the archive stays"
    );
    drop(ctx);
    drop(core);
    let mut files = Vec::new();
    home_files(dir.path(), &mut files);
    for path in files {
        let bytes = std::fs::read(&path).unwrap();
        let text = String::from_utf8_lossy(&bytes);
        assert!(
            !text.contains(PATH_FOLDER),
            "R-GM-96: {} holds the path canary after Forget",
            path.display()
        );
    }
}

/// Every phone number the contacts carry is in NANP's fictional range,
/// 555-0100 to 555-0199 (R-GM-28).
// R-GM-28
#[test]
fn every_phone_number_is_in_a_fictional_range() {
    let mut cards = crate::uplink::notify::cards();
    for profile in Profile::EVERY {
        cards.push_str(&String::from_utf8_lossy(&people::contacts(
            profile.people(),
        )));
    }
    let phones: Vec<&str> = cards
        .lines()
        .filter_map(|line| line.strip_prefix("TEL"))
        .filter_map(|line| line.split_once(':').map(|(_, number)| number))
        .collect();
    assert!(!phones.is_empty());
    for phone in phones {
        let line = phone
            .strip_prefix("+1-")
            .and_then(|rest| rest.split_once("-555-01"))
            .map(|(_, last)| last);
        assert!(
            line.is_some_and(|last| last.len() == 2 && last.chars().all(|c| c.is_ascii_digit())),
            "{phone}"
        );
    }
}

/// A read cut short leaves no summary and no checklist, so nothing can be
/// scanned or copied from it. A failed read is `a_failed_read_leaves_no_summary`
/// in the plugin.
// GM-01.5
#[test]
fn a_read_cut_short_leaves_no_summary_and_no_checklist() {
    let (_dir, core) = build_state("gmail-assess-picked");
    let ctx = core.context(UPLINK).unwrap();
    let mut calls = 0;
    let run = gmail::read_takeout(&ctx, &mut || {
        calls += 1;
        calls > 1
    })
    .unwrap();
    assert_eq!(run, freeorbit_plugin_api::JobRun::Paused);
    assert!(gmail::takeout_summary(&ctx).unwrap().is_none());
    assert!(gmail::scan_status(&ctx, None).unwrap().services.is_empty());
    assert!(
        crate::uplink::read_scan(&ctx, &mut || false).is_err(),
        "no scan without a summary"
    );
}

/// R-GM-94 once for each way Assess reaches the archive that the read and scan
/// above do not: a pick, a pick that finds the other parts, and a forget.
/// Every archive file in the app home is byte for byte what the generator
/// writes.
#[test]
fn each_way_in_leaves_its_archive_as_written() {
    let fresh = |profile: Profile| pack(&build(profile, DEFAULT_SEED), Form::Zip).unwrap();
    for (state, profile, kept) in [
        ("gmail-assess-picked", Profile::Small, 1),
        ("gmail-assess-parts-missing", Profile::Large, 2),
        ("gmail-assess-forgotten", Profile::Small, 1),
    ] {
        let (dir, _core) = build_state(state);
        let folder = dir.path().join(PATH_FOLDER);
        let expected = fresh(profile);
        let found = hashes(&folder);
        assert_eq!(found.len(), kept, "{state}");
        for (name, hash, _) in found {
            let (_, bytes) = expected.iter().find(|(n, _)| *n == name).unwrap();
            assert_eq!(hash, sha256(bytes), "{state}: {name}");
        }
    }
}
