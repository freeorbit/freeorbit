use super::*;
use crate::uplink::assess::{counts, Form};
use crate::uplink::takeout::inspect_takeout;

#[test]
fn small_mbox_is_the_manifests_mailbox() {
    let small = counts(&build(Profile::Small, DEFAULT_SEED));
    assert_eq!(small_mbox().len() as u64, small.mailbox_bytes);
}

/// `picked-file` In a read-only folder (R-GM-94): the core opens the parts
/// read-only, so this is the one end-to-end check of it.
#[test]
fn a_picked_file_in_a_read_only_folder_reads_and_leaves_the_part_alone() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("read-only");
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
    assert_eq!(std::fs::read(&parts[0]).unwrap(), before, "R-GM-94");
    assert_eq!(
        std::fs::read_dir(&folder).unwrap().count(),
        1,
        "nothing written beside it"
    );
}

#[test]
fn the_4_gib_boundary_is_zip64_and_counts_its_padding() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("zip64.zip");
    let messages = write_zip64(&path, 3).unwrap();
    let small = counts(&build(Profile::Small, DEFAULT_SEED)).messages;
    assert_eq!(messages, small + 3);
    assert_eq!(inspect_takeout(&path).unwrap().messages, messages);
}

/// Minutes of writing and reading 4.5 GB, so never in a normal run:
/// `cargo test -p freeorbit-testdata the_4_gib_boundary_full -- --ignored`
#[test]
#[ignore = "writes and reads a 4.5 GB entry"]
fn the_4_gib_boundary_full_reads_as_its_manifest() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("zip64.zip");
    let messages = write_zip64(&path, ZIP64_PADDING).unwrap();
    assert_eq!(inspect_takeout(&path).unwrap().messages, messages);
}
