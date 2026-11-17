//! The scan's privacy gate, on archives from `tools/testdata` only.

use std::path::{Path, PathBuf};

use freeorbit_catalog::scan::{read_candidates, scan, write_candidates, Candidate};
use freeorbit_testdata_uplink::discover::{self, Profile};
use freeorbit_testdata_uplink::takeout::{self, Built, Manifest};
use freeorbit_uplink::shipped_catalog;

/// The `.test` service whose three mails come from token addresses.
const TOKEN_HOST: &str = "tokenline.test";

/// Three Inbox mails from one service: a role address, a role address with
/// a per-person tag, and a bounce address with a per-person token.
fn token_senders() -> String {
    let mut out = String::new();
    for (n, local) in ["noreply", "noreply+a1b2", "bounce+a1b2"]
        .iter()
        .enumerate()
    {
        out.push_str(&format!(
            "From {local}@mail.{TOKEN_HOST} Mon Oct 26 00:00:00 2026\n\
             X-Gmail-Labels: All Mail,Inbox\n\
             From: Tokenline <{local}@mail.{TOKEN_HOST}>\n\
             To: mara.lindqvist@gmail.test\n\
             Subject: DLPH-D29-FIX-TOKEN-SUBJECT-{n}\n\
             \n\
             DLPH-D29-FIX-TOKEN-BODY-{n}\n\
             \n"
        ));
    }
    out
}

/// DS-GM-29 `tiny` with the token senders, as a Takeout zip and as a bare mbox.
fn archives(dir: &Path) -> (PathBuf, PathBuf) {
    let mut files = discover::files(Profile::Tiny, freeorbit_testdata_base::DEFAULT_SEED);
    files[0].1.extend_from_slice(token_senders().as_bytes());
    let mbox_bytes = files[0].1.clone();
    let built = Built {
        files,
        manifest: Manifest {
            seed: freeorbit_testdata_base::DEFAULT_SEED,
            profile: "d29-tiny-tokens".into(),
            messages: 0,
            services: 0,
            contacts: 0,
            calendars: 0,
            events: 0,
        },
    };
    let zip = dir.join("Takeout.zip");
    takeout::write_zip(&built, &zip).unwrap();
    let mbox = dir.join("All mail.mbox");
    std::fs::write(&mbox, mbox_bytes).unwrap();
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
    assert!(addresses.contains(&"noreply@mail.tokenline.test"));
    assert!(!addresses.iter().any(|address| address.contains("a1b2")));
    assert!(
        !addresses.iter().any(|address| address.contains("CANARY")),
        "DS-GM-29's tagged canary addresses"
    );
    assert!(!addresses.contains(&"ada.brennan@example.com"));
    assert_eq!(row(&candidates, TOKEN_HOST).messages, 3);
}

#[test]
fn a_personal_domain_never_reaches_a_candidate() {
    let dir = tempfile::tempdir().unwrap();
    let (zip, _) = archives(dir.path());
    let text = toml::to_string(&serde_json::json!({ "c": scanned(&zip) })).unwrap();
    for personal in [
        "example.com",
        "example.org",
        "example.net",
        "ada.brennan",
        "Moonbeam",
    ] {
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
    for word in ["CANARY", "Re: dinner", "DLPH-D29-FIX-TOKEN"] {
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
    assert!(netflix.domains.contains(&"mailer.netflix.com".to_owned()));
    assert_eq!(row(&candidates, TOKEN_HOST).service, None);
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

#[test]
fn a_second_scan_keeps_the_ticks_and_adds_the_kinds() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("plugins/uplink/data/services")).unwrap();
    let repo = freeorbit_catalog::repo::Repo::at(dir.path());
    let (zip, _) = archives(dir.path());
    freeorbit_catalog::scan::scan_file(&repo, &zip).unwrap();
    let mut first = read_candidates(&repo.candidates_file()).unwrap();
    for item in &mut first {
        item.ticked = item.organization == "ledgerline.test";
        item.kinds.clear();
    }
    write_candidates(&repo.candidates_file(), &first).unwrap();
    freeorbit_catalog::scan::scan_file(&repo, &zip).unwrap();
    let second = read_candidates(&repo.candidates_file()).unwrap();
    let ticked: Vec<&str> = second
        .iter()
        .filter(|c| c.ticked)
        .map(|c| c.organization.as_str())
        .collect();
    assert_eq!(ticked, ["ledgerline.test"]);
    assert!(
        !row(&second, "ledgerline.test").kinds.is_empty(),
        "the kinds come back"
    );
}
