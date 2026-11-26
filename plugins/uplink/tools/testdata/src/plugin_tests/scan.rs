//! Header scans of DS-GM-29 (GM-13): `tiny`, the rows of `discover/data.md`, and
//! `small`, with DS-GM-23 `small`'s extras. Each stores no body (R-GM-21). That a
//! read and a scan leave the archive as it was (R-GM-94) is the Assess states'
//! test.

use crate::read_scan;
use freeorbit_plugin_api::JobRun;
use freeorbit_uplink::{read_takeout, scan_status, ScanPhase, FILE_KEY};

use crate::discover::{files, rows, Profile};
use crate::open;
use crate::takeout::{write_file, zip_bytes};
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

    let status = scan_status(&ctx, None).unwrap();
    assert_eq!(status.phase, ScanPhase::Done);
    for expected in rows(profile, DEFAULT_SEED) {
        // F12's two endings are two rows until CH-41 joins them (GM-43).
        let counts: Vec<usize> = status
            .services
            .iter()
            .filter(|row| row.domains.iter().any(|d| expected.domains.contains(d)))
            .map(|row| row.count as usize)
            .collect();
        assert!(!counts.is_empty(), "{} has a row", expected.id);
        assert_eq!(
            counts.iter().sum::<usize>(),
            expected.count,
            "{}",
            expected.id
        );
    }
    let stored = std::fs::read(dir.path().join("plugins/uplink/plugin.sqlite")).unwrap();
    let needle = b"DLPH-D29-CANARY-BODY";
    assert!(
        !stored.windows(needle.len()).any(|w| w == needle),
        "R-GM-21"
    );
}

#[test]
fn a_tiny_d29_archive_scans_to_its_rows() {
    scan(Profile::Tiny);
}

#[test]
fn a_small_d29_archive_scans_to_its_rows() {
    scan(Profile::Small);
}

/// D-APP-079, PERF-005: the scan status reply's size and time on DS-GM-29
/// large, paused at half. Run by hand:
/// `cargo test --release -p freeorbit-testdata-uplink time_the_scan_status -- --ignored --nocapture`.
#[test]
#[ignore = "timing"]
fn time_the_scan_status() {
    let (_dir, core) = crate::testkit::build("gmail-discover-paused");
    let ctx = core.context(freeorbit_uplink::ID).unwrap();
    let started = std::time::Instant::now();
    let status = freeorbit_uplink::scan_for_list(scan_status(&ctx, None).unwrap());
    let took = started.elapsed();
    let bytes = serde_json::to_vec(&status).unwrap().len();
    println!(
        "scan status: {} rows, {bytes} bytes, {} ms",
        status.services.len(),
        took.as_millis()
    );
}
