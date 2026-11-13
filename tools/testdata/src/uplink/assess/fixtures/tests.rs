use super::*;
use crate::uplink::assess::counts;
use crate::uplink::takeout::inspect_takeout;

fn written() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    write_fixtures(dir.path()).unwrap();
    dir
}

#[test]
fn the_archive_faults_read_or_fail_as_their_names_say() {
    let dir = written();
    let at = |name: &str| dir.path().join(name);
    let small = counts(&build(Profile::Small, DEFAULT_SEED));
    let tiny = counts(&build(Profile::Tiny, DEFAULT_SEED));
    // R-95: only same-stamp parts join.
    let first = inspect_takeout(&at("arc-two-exports/takeout-20261028T000000Z-001.zip")).unwrap();
    assert_eq!(first.messages, small.messages);
    let later = inspect_takeout(&at("arc-two-exports/takeout-20261113T000000Z-002.zip")).unwrap();
    assert_eq!(later.messages, tiny.messages);
    assert!(inspect_takeout(&at("arc-truncated.zip")).is_err());
    assert!(inspect_takeout(&at("arc-crc-bad.zip")).is_err());
    assert!(inspect_takeout(&at("arc-empty-part/takeout-20261028T000000Z-001.zip")).is_err());
    assert!(inspect_takeout(&at("arc-not-takeout.zip")).is_err());
    let no_mail = inspect_takeout(&at("arc-no-mail.zip")).unwrap();
    assert_eq!(no_mail.messages, 0);
    assert!(no_mail.missing.iter().any(|m| m == "mail"));
    let from = inspect_takeout(&at("arc-from-lines.zip")).unwrap();
    assert_eq!(from.messages, small.messages, "R-45");
    let mix = inspect_takeout(&at("arc-charset-mix.zip")).unwrap();
    assert_eq!(mix.messages, tiny.messages, "R-46");
    assert!(mix.charsets.len() >= 8, "{:?}", mix.charsets);
    assert_eq!(small_mbox().len() as u64, small.mailbox_bytes);
}

#[test]
fn arc_bomb_is_small_and_arc_path_escape_climbs_out() {
    let dir = written();
    let bomb = std::fs::metadata(dir.path().join("arc-bomb.zip"))
        .unwrap()
        .len();
    let base = small_zip().unwrap().len() as u64;
    assert!(
        bomb - base < 64 * 1024,
        "the bomb entry is about 40 KB: {}",
        bomb - base
    );
    let escape = std::fs::read(dir.path().join("arc-path-escape.zip")).unwrap();
    let mut archive = zip::ZipArchive::new(Cursor::new(escape)).unwrap();
    let names: Vec<String> = archive
        .file_names()
        .map(|n| n.unwrap().into_owned())
        .collect();
    assert!(names.iter().any(|n| n == "../../escape.mbox"));
    assert!(names.iter().any(|n| n.starts_with('/')));
    let link = archive.by_name("Takeout/Mail/linked.mbox").unwrap();
    assert!(link.is_symlink());
}

#[test]
fn arc_read_only_reads_and_leaves_the_part_alone() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("arc-read-only");
    let parts = super::super::write_parts(&build(Profile::Small, DEFAULT_SEED), Form::Zip, &folder)
        .unwrap();
    let before = std::fs::read(&parts[0]).unwrap();
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o555)).unwrap();
    let snap = inspect_takeout(&parts[0]);
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(
        snap.unwrap().messages,
        counts(&build(Profile::Small, DEFAULT_SEED)).messages
    );
    assert_eq!(std::fs::read(&parts[0]).unwrap(), before, "R-94");
    assert_eq!(
        std::fs::read_dir(&folder).unwrap().count(),
        1,
        "nothing written beside it"
    );
}

#[test]
fn arc_zip64_is_zip64_and_counts_its_padding() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("arc-zip64.zip");
    let messages = write_zip64(&path, 3).unwrap();
    let small = counts(&build(Profile::Small, DEFAULT_SEED)).messages;
    assert_eq!(messages, small + 3);
    assert_eq!(inspect_takeout(&path).unwrap().messages, messages);
}

/// Minutes of writing and reading 4.5 GB, so never in a normal run:
/// `cargo test -p freeorbit-testdata arc_zip64_full -- --ignored`
#[test]
#[ignore = "writes and reads a 4.5 GB entry"]
fn arc_zip64_full_reads_as_its_manifest() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("arc-zip64.zip");
    let messages = write_zip64(&path, ZIP64_PADDING).unwrap();
    assert_eq!(inspect_takeout(&path).unwrap().messages, messages);
}
