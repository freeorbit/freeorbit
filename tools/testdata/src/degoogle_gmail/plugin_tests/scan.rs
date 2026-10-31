//! Header scans of the size profiles. Tiny is the small end. Typical is the
//! size the spec uses for Mara's main run.

use dealphabet_degoogle_gmail::{read_scan, read_takeout, scan_status, ScanPhase, FILE_KEY};
use dealphabet_plugin_api::JobRun;

use crate::degoogle_gmail::takeout::{self, Profile};
use crate::open;
use crate::DEFAULT_SEED;

fn scan(profile: Profile) -> (tempfile::TempDir, dealphabet_core::Core) {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path()).unwrap();
    core.install("degoogle-gmail", &[]).unwrap();
    let path = dir.path().join(format!("Takeout-{}.zip", profile.name()));
    let built = takeout::build(profile, DEFAULT_SEED);
    takeout::write_zip(&built, &path).unwrap();
    let before = std::fs::read(&path).unwrap();
    core.note_file("degoogle-gmail", FILE_KEY, &path).unwrap();
    let ctx = core.context("degoogle-gmail").unwrap();
    read_takeout(&ctx, &mut || false).unwrap();
    assert_eq!(read_scan(&ctx, &mut || false).unwrap(), JobRun::Finished);
    assert_eq!(std::fs::read(&path).unwrap(), before);
    (dir, core)
}

#[test]
fn a_tiny_archive_scans_to_its_eight_services() {
    let (dir, core) = scan(Profile::Tiny);
    let ctx = core.context("degoogle-gmail").unwrap();
    let status = scan_status(&ctx, None).unwrap();
    assert_eq!(status.phase, ScanPhase::Done);
    assert_eq!(status.total, 25);
    assert_eq!(status.services.len(), 8);
    let amazon = status
        .services
        .iter()
        .find(|row| row.organization == "amazon.com")
        .unwrap();
    assert_eq!(amazon.count, 4);
    assert!(amazon.kinds.is_empty());
    for row in &status.services {
        let expected = if row.organization == "amazon.com" {
            4
        } else {
            3
        };
        assert_eq!(row.count, expected, "{}", row.organization);
        assert!(row.kinds.is_empty(), "{}", row.organization);
        assert_eq!(row.earliest.as_deref(), Some("2026-10-28"));
        assert_eq!(row.latest.as_deref(), Some("2026-10-28"));
    }
    let orgs: Vec<_> = status
        .services
        .iter()
        .map(|row| row.organization.as_str())
        .collect();
    for absent in ["example.com", "example.org", "example.net", "gmail.test"] {
        assert!(!orgs.contains(&absent), "{absent}");
    }
    let stored = std::fs::read(dir.path().join("plugins/degoogle-gmail/plugin.sqlite")).unwrap();
    let needle = b"DLPH-CANARY-BODY";
    assert!(!stored.windows(needle.len()).any(|w| w == needle));
}

#[test]
fn a_typical_archive_scans_to_its_one_hundred_eighty_services() {
    let (dir, core) = scan(Profile::Typical);
    let ctx = core.context("degoogle-gmail").unwrap();
    let status = scan_status(&ctx, None).unwrap();
    assert_eq!(status.phase, ScanPhase::Done);
    assert_eq!(status.total, 9_000);
    assert_eq!(status.services.len(), 180);
    assert!(status.services.iter().all(|row| row.count == 50));
    assert!(status.services.iter().all(|row| row.kinds.is_empty()));
    assert!(status
        .services
        .iter()
        .all(|row| row.earliest.as_deref() == Some("2026-10-28")));
    let orgs: Vec<_> = status
        .services
        .iter()
        .map(|row| row.organization.as_str())
        .collect();
    assert!(orgs.contains(&"amazon.com"));
    assert!(orgs.contains(&"clock-shop.test"));
    assert!(orgs.contains(&"harbor-20.test"));
    assert!(orgs.contains(&"harbor-179.test"));
    assert!(!orgs.contains(&"harbor-180.test"));
    for absent in ["example.com", "example.org", "example.net", "gmail.test"] {
        assert!(!orgs.contains(&absent), "{absent}");
    }
    let stored = std::fs::read(dir.path().join("plugins/degoogle-gmail/plugin.sqlite")).unwrap();
    let needle = b"DLPH-CANARY-BODY";
    assert!(!stored.windows(needle.len()).any(|w| w == needle));
}
