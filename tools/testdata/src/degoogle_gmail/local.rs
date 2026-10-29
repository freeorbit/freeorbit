//! Invented `.test` services the enumerated mailbox is scored against.
//! Real public domains use the catalog that ships with the plugin.

use dealphabet_degoogle_gmail::{parse_service_files, Catalog};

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

pub fn catalog() -> Catalog {
    parse_service_files(FILES)
}
