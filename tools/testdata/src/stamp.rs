//! The dates that say a generator still matches its plugin's test-data spec.
//! Each plugin module holds the three records. This check fails when the
//! spec's `Updated:` line, those records, and the spec folder disagree. The
//! fingerprint leaves out each file's `## Rules`, so a rule Ken accepts does
//! not ask for a new generator.

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    struct Tracked {
        plugin: &'static str,
        spec_updated: &'static str,
        generator_updated: &'static str,
        spec_fingerprint: &'static str,
    }

    fn tracked() -> Vec<Tracked> {
        vec![
            Tracked {
                plugin: freeorbit_uplink::ID,
                spec_updated: crate::uplink::SPEC_UPDATED,
                generator_updated: crate::uplink::GENERATOR_UPDATED,
                spec_fingerprint: crate::uplink::SPEC_FINGERPRINT,
            },
            Tracked {
                plugin: freeorbit_downlink::ID,
                spec_updated: crate::downlink::SPEC_UPDATED,
                generator_updated: crate::downlink::GENERATOR_UPDATED,
                spec_fingerprint: crate::downlink::SPEC_FINGERPRINT,
            },
        ]
    }

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn fingerprint(bytes: &[u8]) -> String {
        let mut hash = 0xcbf29ce484222325u64;
        for byte in bytes {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
        format!("{hash:016x}")
    }

    fn is_date(value: &str) -> bool {
        let bytes = value.as_bytes();
        bytes.len() == 10
            && bytes[4] == b'-'
            && bytes[7] == b'-'
            && bytes
                .iter()
                .enumerate()
                .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit())
    }

    #[test]
    fn every_spec_matches_the_generator_stamp() {
        let plugins = repo_root().join("docs/plugins");
        let mut specs = Vec::new();
        for entry in std::fs::read_dir(&plugins).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path().join("test-data");
            if path.is_dir() {
                specs.push((entry.file_name().into_string().unwrap(), path));
            }
        }
        specs.sort();
        let tracked = tracked();
        assert_eq!(
            specs.len(),
            tracked.len(),
            "every test-data folder needs a stamp, and every stamp needs a spec"
        );
        for (id, path) in &specs {
            let row = tracked
                .iter()
                .find(|row| row.plugin == id)
                .unwrap_or_else(|| panic!("{id} has a spec and no stamp"));
            let files = crate::areas::read(path).unwrap();
            let readme = &files
                .iter()
                .find(|file| file.name == "README.md")
                .unwrap()
                .text;
            let updated = readme
                .lines()
                .find_map(|line| line.strip_prefix("Updated: "))
                .unwrap_or_else(|| panic!("{id} needs one line: Updated: YYYY-MM-DD"));
            assert!(
                is_date(updated) && is_date(row.spec_updated) && is_date(row.generator_updated),
                "{id} dates must be YYYY-MM-DD"
            );
            assert_eq!(
                updated, row.spec_updated,
                "{id}: the spec says {updated} and the generator records {}. Update the generator, set both dates and the fingerprint, and regenerate fixtures.",
                row.spec_updated
            );
            assert!(
                row.generator_updated >= row.spec_updated,
                "{id}: generator date {} is before the spec date {}",
                row.generator_updated,
                row.spec_updated
            );
            let got = fingerprint(crate::areas::spec_text(&files).as_bytes());
            assert_eq!(
                got, row.spec_fingerprint,
                "{id}: the spec changed after the generator was updated on {}. The fingerprint is now {got}. Update the generator, set the dates and SPEC_FINGERPRINT, and regenerate fixtures.",
                row.generator_updated
            );
        }
    }
}
