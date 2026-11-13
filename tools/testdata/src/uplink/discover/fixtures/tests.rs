use freeorbit_uplink as gmail;

use super::*;
use crate::uplink::local;
use crate::uplink::takeout::inspect_takeout;

fn tiny_messages() -> u64 {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("d29.zip");
    write_file(
        &path,
        &zip_bytes(&files(Profile::Tiny, DEFAULT_SEED), DEFAULT_SEED).unwrap(),
    )
    .unwrap();
    inspect_takeout(&path).unwrap().messages
}

#[test]
fn each_sweep_fixture_reads_with_its_added_mail() {
    let dir = tempfile::tempdir().unwrap();
    write_fixtures(dir.path()).unwrap();
    let base = tiny_messages();
    for (name, added) in [
        ("sweep-encoded-kind.zip", 3),
        ("sweep-foreign-kind.zip", 3),
        ("sweep-display-spoof.zip", 2),
        ("sweep-confusable.zip", 2),
        ("sweep-shared-suffix.zip", 4),
        ("sweep-platform-alone.zip", 2),
        ("sweep-missing-headers.zip", 4),
        ("sweep-bad-dates.zip", 5),
        ("sweep-year-edge.zip", 0),
        ("sweep-dup-ids.zip", 2),
        ("sweep-huge-header.zip", 1),
        ("sweep-bad-charset.zip", 2),
        ("sweep-own-mail.zip", 2),
        ("sweep-sent-mixed.zip", 1),
        ("sweep-list-forms.zip", 3),
        ("sweep-label-only.zip", 3),
    ] {
        let snap = inspect_takeout(&dir.path().join(name)).unwrap();
        assert_eq!(snap.messages, base + added, "{name}");
    }
    let cut = inspect_takeout(&dir.path().join("sweep-truncated.zip")).unwrap();
    assert!(cut.messages > base, "earlier rows kept");
}

/// `sweep-catalog-address`, a unit run (R-41): fixture v1's S3 lists
/// one address on a shared domain. A row seen from that address is S3,
/// Government; one seen only from another address there is not.
#[test]
fn sweep_catalog_address_joins_only_the_listed_address() {
    let v1 = local::d23_catalog_with(&[("revenue-office.toml", CATALOG_ADDRESS)]);
    let mail = catalog_address_mail();
    let place = |local: &str| {
        gmail::place(
            "govmail-shared.test",
            "Govmail",
            &[],
            &["govmail-shared.test".to_owned()],
            &[format!("{local}@govmail-shared.test")],
            &v1,
        )
    };
    let listed = place("notices");
    assert_eq!(
        (listed.name.as_str(), listed.category),
        ("Revenue Office", gmail::Category::Government)
    );
    let other = place("office");
    assert_ne!(other.name, "Revenue Office");
    assert_eq!(mail.len(), 4);
}
