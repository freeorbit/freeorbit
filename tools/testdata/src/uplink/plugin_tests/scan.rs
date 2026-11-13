//! Header scans of D29 (GM-13): `tiny`, the rows of `discover/data.md`, and
//! `small`, with D23 `small`'s extras. Each leaves the archive as it was
//! (R-94) and stores no body (R-21).

use freeorbit_plugin_api::JobRun;
use freeorbit_uplink::{read_scan, read_takeout, scan_status, ScanPhase, FILE_KEY};

use crate::open;
use crate::uplink::discover::{files, rows, Profile};
use crate::uplink::takeout::{write_file, zip_bytes};
use crate::DEFAULT_SEED;

fn scan(profile: Profile) {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path()).unwrap();
    core.install(freeorbit_uplink::ID, &[]).unwrap();
    let path = dir
        .path()
        .join(format!("Takeout-d29-{}.zip", profile.name()));
    let bytes = zip_bytes(&files(profile, DEFAULT_SEED), DEFAULT_SEED).unwrap();
    write_file(&path, &bytes).unwrap();
    core.note_file(freeorbit_uplink::ID, FILE_KEY, &path)
        .unwrap();
    let ctx = core.context(freeorbit_uplink::ID).unwrap();
    read_takeout(&ctx, &mut || false).unwrap();
    assert_eq!(read_scan(&ctx, &mut || false).unwrap(), JobRun::Finished);
    assert_eq!(std::fs::read(&path).unwrap(), bytes, "R-94");

    let status = scan_status(&ctx, None).unwrap();
    assert_eq!(status.phase, ScanPhase::Done);
    for expected in rows(profile, DEFAULT_SEED) {
        let found = status
            .services
            .iter()
            .find(|row| expected.domains.contains(&row.organization))
            .unwrap_or_else(|| panic!("{} has a row", expected.id));
        assert_eq!(found.count as usize, expected.count, "{}", expected.id);
    }
    let stored = std::fs::read(dir.path().join("plugins/uplink/plugin.sqlite")).unwrap();
    let needle = b"DLPH-D29-CANARY-BODY";
    assert!(!stored.windows(needle.len()).any(|w| w == needle), "R-21");
}

#[test]
fn a_tiny_d29_archive_scans_to_its_rows() {
    scan(Profile::Tiny);
}

#[test]
fn a_small_d29_archive_scans_to_its_rows() {
    scan(Profile::Small);
}
