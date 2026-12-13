//! Header scans of DS-GM-29 (GM-13): `tiny`, the rows of `discover/data.md`, and
//! `small`, with DS-GM-23 `small`'s extras. Each stores no body (R-GM-21). That a
//! read and a scan leave the archive as it was (R-GM-94) is the Assess states'
//! test.

use freeorbit_plugin_api::JobRun;
use freeorbit_testdata_uplink::read_scan;
use freeorbit_uplink::{read_takeout, scan_status, ScanPhase, FILE_KEY};

use freeorbit_testdata_base::DEFAULT_SEED;
use freeorbit_testdata_uplink::discover::{files, rows, Profile};
use freeorbit_testdata_uplink::takeout::{write_file, zip_bytes};
use freeorbit_testdata_uplink::testkit::open;

/// Scan the profile's archive, paused once after `pause_after` checks when
/// given, then resumed, and check it gives the profile's rows.
fn scan(profile: Profile, pause_after: Option<usize>) {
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
    if let Some(after) = pause_after {
        let mut checks = 0;
        let mut pause = || {
            checks += 1;
            checks == after
        };
        assert_eq!(read_scan(&ctx, &mut pause).unwrap(), JobRun::Paused);
        assert_eq!(scan_status(&ctx, None).unwrap().phase, ScanPhase::Idle);
    }
    assert_eq!(read_scan(&ctx, &mut || false).unwrap(), JobRun::Finished);

    let status = scan_status(&ctx, None).unwrap();
    assert_eq!(status.phase, ScanPhase::Done);
    for expected in rows(profile, DEFAULT_SEED) {
        // F12's two endings are one row (GM-43).
        let counts: Vec<usize> = status
            .services
            .iter()
            .filter(|row| row.domains.iter().any(|d| expected.domains.contains(d)))
            .map(|row| row.count as usize)
            .collect();
        assert_eq!(counts, [expected.count], "{}", expected.id);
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
    scan(Profile::Tiny, None);
}

#[test]
fn a_small_d29_archive_scans_to_its_rows() {
    scan(Profile::Small, None);
}

// PERF-086: a save writes only the organizations changed since the last, so
// a scan paused partway and resumed still keeps every row and count.
#[test]
fn a_paused_and_resumed_scan_keeps_every_row() {
    scan(Profile::Small, Some(40));
}

/// D-APP-079, PERF-005: the scan status reply's size and time on DS-GM-29
/// large, paused at half. Run by hand:
/// `cargo test --release -p freeorbit-uplink-scenario-tests time_the_scan_status -- --ignored --nocapture`.
#[test]
#[ignore = "timing"]
fn time_the_scan_status() {
    let (_dir, core) = freeorbit_testdata_uplink::testkit::build("gmail-discover-paused");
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
