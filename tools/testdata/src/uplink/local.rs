//! Invented `.test` services the enumerated mailbox is scored against.
//! Real public domains use the catalog that ships with the plugin.

use freeorbit_uplink::{parse_service_files, Catalog};

const FILES: &[(&str, &str)] = &[
    (
        "acme-billing.toml",
        include_str!("local_catalog/acme-billing.toml"),
    ),
    (
        "acme-widgets.toml",
        include_str!("local_catalog/acme-widgets.toml"),
    ),
    (
        "blue-kettle.toml",
        include_str!("local_catalog/blue-kettle.toml"),
    ),
    (
        "bluepeak-pharmacy.toml",
        include_str!("local_catalog/bluepeak-pharmacy.toml"),
    ),
    (
        "bright-loom.toml",
        include_str!("local_catalog/bright-loom.toml"),
    ),
    (
        "city-permits.toml",
        include_str!("local_catalog/city-permits.toml"),
    ),
    (
        "cloudbox-storage.toml",
        include_str!("local_catalog/cloudbox-storage.toml"),
    ),
    (
        "etsy-lane.toml",
        include_str!("local_catalog/etsy-lane.toml"),
    ),
    (
        "first-harbor-bank.toml",
        include_str!("local_catalog/first-harbor-bank.toml"),
    ),
    (
        "greenleaf-clinic.toml",
        include_str!("local_catalog/greenleaf-clinic.toml"),
    ),
    (
        "pinecone-social.toml",
        include_str!("local_catalog/pinecone-social.toml"),
    ),
    (
        "tax-office.toml",
        include_str!("local_catalog/tax-office.toml"),
    ),
    (
        "the-weekly-fern.toml",
        include_str!("local_catalog/the-weekly-fern.toml"),
    ),
];

/// D20 catalog v2: First Harbor Bank and City permits changed. Greenleaf
/// and the rest are the v1 files, byte for byte.
const V2: &[(&str, &str)] = &[
    (
        "first-harbor-bank.toml",
        include_str!("local_catalog/v2/first-harbor-bank.toml"),
    ),
    (
        "city-permits.toml",
        include_str!("local_catalog/v2/city-permits.toml"),
    ),
];

/// D20 catalog v1, the one D17 is scored against.
pub fn catalog() -> Catalog {
    parse_service_files(FILES)
}

pub fn catalog_v2() -> Catalog {
    catalog_v2_with(&[])
}

/// Catalog v2 with some of its files swapped for a variant's, by file name.
pub fn catalog_v2_with(swapped: &[(&str, &str)]) -> Catalog {
    let files: Vec<(&str, &str)> = FILES
        .iter()
        .map(|(name, text)| {
            swapped
                .iter()
                .chain(V2.iter())
                .find(|(changed, _)| changed == name)
                .copied()
                .unwrap_or((name, text))
        })
        .collect();
    parse_service_files(&files)
}

/// The shipped catalog with the dataset's services, as the plugin would
/// see them after an update to that catalog.
pub fn with_shipped(local: &Catalog) -> Catalog {
    freeorbit_uplink::shipped_catalog().merge(local)
}
