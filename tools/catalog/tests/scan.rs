//! The scan's privacy gate, on archives from `tools/testdata` only.

use std::path::{Path, PathBuf};

use dealphabet_catalog::scan::{read_candidates, scan, write_candidates, Candidate};
use dealphabet_degoogle_gmail::shipped_catalog;
use dealphabet_testdata::degoogle_gmail::{scan_mailbox, takeout};

/// D17 with the token senders, as a Takeout zip and as a bare mbox.
fn archives(dir: &Path) -> (PathBuf, PathBuf) {
    let mut built = scan_mailbox::build();
    takeout::add_token_senders(&mut built);
    let zip = dir.join("Takeout.zip");
    takeout::write_zip(&built, &zip).unwrap();
    let mbox = dir.join("All mail.mbox");
    std::fs::write(&mbox, &built.files[0].1).unwrap();
    (zip, mbox)
}

fn scanned(path: &Path) -> Vec<Candidate> {
    scan(path, shipped_catalog()).unwrap()
}

fn row<'a>(candidates: &'a [Candidate], organization: &str) -> &'a Candidate {
    candidates
        .iter()
        .find(|candidate| candidate.organization == organization)
        .unwrap()
}

#[test]
fn a_takeout_and_an_mbox_give_the_same_candidates() {
    let dir = tempfile::tempdir().unwrap();
    let (zip, mbox) = archives(dir.path());
    let candidates = scanned(&zip);
    assert!(!candidates.is_empty());
    assert_eq!(candidates, scanned(&mbox));
}

#[test]
fn a_token_address_and_a_person_never_reach_a_candidate() {
    let dir = tempfile::tempdir().unwrap();
    let (zip, _) = archives(dir.path());
    let candidates = scanned(&zip);
    let addresses: Vec<&str> = candidates
        .iter()
        .flat_map(|candidate| &candidate.addresses)
        .map(String::as_str)
        .collect();
    assert!(addresses.contains(&"noreply@mail.bright-loom.test"));
    assert!(!addresses.iter().any(|address| address.contains("a1b2")));
    assert!(!addresses.contains(&"nia.okonkwo@acme-widgets.test"));
    assert_eq!(row(&candidates, "bright-loom.test").messages, 5);
}

#[test]
fn a_personal_domain_never_reaches_a_candidate() {
    let dir = tempfile::tempdir().unwrap();
    let (zip, _) = archives(dir.path());
    let text = toml::to_string(&serde_json::json!({ "c": scanned(&zip) })).unwrap();
    for personal in ["example.com", "example.org", "ada.pell", "jonas.berg"] {
        assert!(!text.contains(personal), "{personal}");
    }
}

#[test]
fn every_tick_starts_off() {
    let dir = tempfile::tempdir().unwrap();
    let (zip, _) = archives(dir.path());
    let candidates = scanned(&zip);
    assert!(candidates.iter().all(|candidate| !candidate.ticked));
}

#[test]
fn the_written_list_holds_no_subject_or_body() {
    let dir = tempfile::tempdir().unwrap();
    let (zip, _) = archives(dir.path());
    let path = dir.path().join("cache/candidates.toml");
    let candidates = scanned(&zip);
    write_candidates(&path, &candidates).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    for word in ["DLPH-CANARY", "Lunch Thursday", "Your receipt", "4242"] {
        assert!(!text.contains(word), "{word}");
    }
    assert_eq!(read_candidates(&path).unwrap(), candidates);
}

#[test]
fn a_known_service_keeps_its_id_and_a_new_one_has_none() {
    let dir = tempfile::tempdir().unwrap();
    let (zip, _) = archives(dir.path());
    let candidates = scanned(&zip);
    let netflix = row(&candidates, "netflix.com");
    assert_eq!(netflix.service.as_deref(), Some("netflix"));
    assert_eq!(netflix.name, "Netflix");
    assert!(netflix.domains.contains(&"member.netflix.com".to_owned()));
    assert_eq!(row(&candidates, "bright-loom.test").service, None);
}

#[test]
fn no_scan_yet_is_an_empty_list_and_a_broken_file_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("candidates.toml");
    assert_eq!(read_candidates(&path).unwrap(), Vec::new());
    std::fs::write(&path, "[[candidate]]\nsubject = \"x\"\n").unwrap();
    assert!(read_candidates(&path).is_err());
}

#[test]
fn another_kind_of_file_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("notes.txt");
    std::fs::write(&path, "not mail").unwrap();
    assert!(scan(&path, shipped_catalog()).is_err());
}
