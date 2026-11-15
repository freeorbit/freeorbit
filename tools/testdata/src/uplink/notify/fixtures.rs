//! The stored files of `notify.md` (GM-20): DS-GM-36's manifest.

/// Every stored file of `notify/`, by name, with DS-GM-36's manifests.
pub(crate) fn fixture_files() -> Vec<(String, Vec<u8>)> {
    vec![(
        "d36-tiny-manifest.json".into(),
        super::manifest_json(super::Profile::Tiny, crate::DEFAULT_SEED).into_bytes(),
    )]
}
