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
        "bright-loom.toml",
        include_str!("local_catalog/bright-loom.toml"),
    ),
    (
        "city-permits.toml",
        include_str!("local_catalog/city-permits.toml"),
    ),
    (
        "first-harbor-bank.toml",
        include_str!("local_catalog/first-harbor-bank.toml"),
    ),
    (
        "greenleaf-clinic.toml",
        include_str!("local_catalog/greenleaf-clinic.toml"),
    ),
];

/// The `.test` catalog D17 is scored against: the services of D17's mail
/// that the shipped catalog cannot hold. The rest of D20's v1 was retired
/// with D20 in chunk 38c2.
pub fn catalog() -> Catalog {
    parse_service_files(FILES)
}

/// D23 fixture catalog v1: S1 to S10 and S12. S11 is Unsorted, which no
/// catalog file holds (R-41, R-69).
const D23: &[(&str, &str)] = &[
    (
        "netflix.toml",
        include_str!("local_catalog/d23/netflix.toml"),
    ),
    (
        "northbank.toml",
        include_str!("local_catalog/d23/northbank.toml"),
    ),
    (
        "revenue-office.toml",
        include_str!("local_catalog/d23/revenue-office.toml"),
    ),
    (
        "harbour-clinic.toml",
        include_str!("local_catalog/d23/harbour-clinic.toml"),
    ),
    ("etsy.toml", include_str!("local_catalog/d23/etsy.toml")),
    (
        "corner-shop.toml",
        include_str!("local_catalog/d23/corner-shop.toml"),
    ),
    (
        "weekly-digest.toml",
        include_str!("local_catalog/d23/weekly-digest.toml"),
    ),
    (
        "club-news.toml",
        include_str!("local_catalog/d23/club-news.toml"),
    ),
    (
        "facebook.toml",
        include_str!("local_catalog/d23/facebook.toml"),
    ),
    ("github.toml", include_str!("local_catalog/d23/github.toml")),
    (
        "spotify.toml",
        include_str!("local_catalog/d23/spotify.toml"),
    ),
];

/// D23 catalog v2 (R-70): S2's Change email rewritten, S9 naming
/// Unsubscribe, and S4's new Change email. The rest are v1, byte for byte.
const D23_V2: &[(&str, &str)] = &[
    (
        "northbank.toml",
        include_str!("local_catalog/d23/v2/northbank.toml"),
    ),
    (
        "facebook.toml",
        include_str!("local_catalog/d23/v2/facebook.toml"),
    ),
    (
        "harbour-clinic.toml",
        include_str!("local_catalog/d23/v2/harbour-clinic.toml"),
    ),
];

/// D23's fixture-catalog files for a profile, v1 or v2: S1 to S12's files,
/// then the generated extras'. It is used alone, never merged with the
/// shipped catalog, so its real domains do not meet the shipped files'.
pub fn d23_files(profile: super::checklist_mailbox::Profile, v2: bool) -> Vec<(String, String)> {
    let mut files: Vec<(String, String)> = D23
        .iter()
        .map(|(name, text)| {
            let text = D23_V2
                .iter()
                .find(|(changed, _)| v2 && changed == name)
                .map_or(*text, |(_, changed)| *changed);
            ((*name).to_owned(), text.to_owned())
        })
        .collect();
    files.extend(super::checklist_mailbox::extra_catalog_files(profile));
    files
}

fn parse_owned(files: &[(String, String)]) -> Catalog {
    let borrowed: Vec<(&str, &str)> = files
        .iter()
        .map(|(name, text)| (name.as_str(), text.as_str()))
        .collect();
    parse_service_files(&borrowed)
}

/// D23 fixture catalog v1 for a profile.
pub fn d23_catalog(profile: super::checklist_mailbox::Profile) -> Catalog {
    parse_owned(&d23_files(profile, false))
}

/// D23 fixture catalog v2 for a profile.
pub fn d23_catalog_v2(profile: super::checklist_mailbox::Profile) -> Catalog {
    parse_owned(&d23_files(profile, true))
}

/// D23 catalog v1 with some files swapped for a fixture's, by file name.
pub fn d23_catalog_with(swapped: &[(&str, &str)]) -> Catalog {
    let files: Vec<(String, String)> = d23_files(super::checklist_mailbox::Profile::Tiny, false)
        .into_iter()
        .map(|(name, text)| {
            let text = swapped
                .iter()
                .find(|(changed, _)| *changed == name)
                .map_or(text, |(_, changed)| (*changed).to_owned());
            (name, text)
        })
        .collect();
    parse_owned(&files)
}
