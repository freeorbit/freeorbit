//! The committed fixtures for Downlink, from 38f: each dataset's manifest,
//! the test company lists, the Uplink payloads P1 and P2, and one file per
//! edge-case fixture row. `committed_fixtures_match_a_fresh_write` keeps
//! the committed folder current.

use std::path::Path;

use super::manifest::{Dataset, Fx};
use super::shared::SEED;

const HEAD: &str = "\
# Downlink fixtures

Synthetic files for Downlink's test data, from `docs/plugins/downlink/test-data/` (38f). Every person uses a reserved domain, every company `.test` or `.invalid`, every reference `TEST-`, and every canary `DLCANARY-`. None of it is real.

`.claude/skills/make-test-files/scripts/generate.sh downlink none all` writes this folder again from seed 4417, so a second run matches. `generate downlink <empty|small|medium|large> --format json` writes a size profile's manifest, lists, and payload, which are not stored here.

An edge-case fixture's file holds the state it is reached from, the action, the values it varies, and what a passing run shows. A value too long to store, such as a 200,000-character reply, is a recipe for `shared::long_text`.

| File | What it is |
| --- | --- |
| `companies-v1.toml`, `companies-v2.toml` | The test company list v1 and v2 at 30 entries, in the shipped list's shape: every named entry and contact shape; v2 drops Ostrava Lamps, adds Wrenfield Post, and changes Bright Kettle's email. `downlink-list-v2-arrived` loads them in place of the shipped list (D-DR-060). DR-03, R-DR-33. |
| `d22-p1.json`, `d22-p2.json` | Uplink payloads P1 (8 services, each extra field a `DLCANARY-D22-` canary) and P2 (P1 plus Fjordlys and Pellucid Notes, on 2026-05-21). DR-05, R-DR-31. |
";

/// Every dataset of 38f, DS-DR-17 to DS-DR-32.
pub fn datasets() -> Vec<&'static Dataset> {
    super::overview::DATASETS
        .iter()
        .chain(&super::prepare::DATASETS)
        .chain(&super::hand_over::DATASETS)
        .chain(&super::ask::DATASETS)
        .chain(&super::wait::DATASETS)
        .chain(&super::follow_up::DATASETS)
        .chain(&super::records::DATASETS)
        .chain(&super::optional_ai::DATASETS)
        .collect()
}

/// Every edge-case fixture row of 38f.
pub fn edge_fixtures() -> Vec<Fx> {
    let mut all = super::prepare::fixtures();
    all.extend(super::hand_over::fixtures());
    all.extend(super::ask::fixtures());
    all.extend(super::wait::fixtures());
    all.extend(super::follow_up::fixtures());
    all.extend(super::records::fixtures());
    all.extend(super::optional_ai::fixtures());
    all
}

fn readme(datasets: &[&Dataset], fixtures: &[Fx]) -> String {
    let mut text = HEAD.to_owned();
    for set in datasets {
        text.push_str(&format!(
            "| `{}` | {}'s manifest, {}: each state it starts from, read back through the plugin, and its data. {}. |\n",
            set.file_name(),
            set.id,
            set.title.to_lowercase(),
            set.covers.join(", ")
        ));
    }
    for one in fixtures {
        let reach = match one.reach {
            "unit" => "A unit test's input".to_owned(),
            reach => format!("{reach} at `{}`, {}", one.state, one.action),
        };
        text.push_str(&format!(
            "| `{}.json` | {}: {}. {}. |\n",
            one.id,
            reach,
            one.expect,
            one.stories.join(", ")
        ));
    }
    text
}

/// Every committed file, by name.
pub fn files() -> Vec<(String, Vec<u8>)> {
    let datasets = datasets();
    let fixtures = edge_fixtures();
    let mut out = super::prepare::list_files();
    out.extend(super::hand_over::payload_files());
    out.extend(
        datasets
            .iter()
            .map(|set| (set.file_name(), set.manifest().into_bytes())),
    );
    out.extend(
        fixtures
            .iter()
            .map(|one| (format!("{}.json", one.id), one.json().into_bytes())),
    );
    out.push((
        "README.md".into(),
        readme(&datasets, &fixtures).into_bytes(),
    ));
    out
}

/// Write the committed fixtures into `dir`.
pub fn write_fixtures(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|err| err.to_string())?;
    for (name, bytes) in files() {
        std::fs::write(dir.join(&name), bytes).map_err(|err| format!("{name}: {err}"))?;
    }
    println!(
        "wrote Downlink's fixtures to {} (seed {SEED})",
        dir.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn committed_fixtures_match_a_fresh_write() {
        let committed = Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures");
        for (name, expected) in files() {
            let got = std::fs::read(committed.join(&name))
                .unwrap_or_else(|_| panic!("missing committed fixture {name}"));
            assert_eq!(got, expected, "{name} drifted from the fixture writer");
        }
    }

    /// Runs of ASCII digits in `text` exactly `len` long, not part of a longer run.
    fn digit_runs(text: &str, len: usize) -> Vec<String> {
        text.split(|c: char| !c.is_ascii_digit())
            .filter(|run| run.len() == len)
            .map(str::to_owned)
            .collect()
    }

    /// A UK National Insurance number: two letters, six digits, A to D.
    fn ni_numbers(text: &str) -> Vec<String> {
        text.split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|word| {
                let b = word.as_bytes();
                b.len() == 9
                    && b[..2].iter().all(u8::is_ascii_uppercase)
                    && b[2..8].iter().all(u8::is_ascii_digit)
                    && (b'A'..=b'D').contains(&b[8])
            })
            .map(str::to_owned)
            .collect()
    }

    #[test]
    fn no_fixture_holds_an_id_number() {
        // R-DR-03: no real or format-valid passport, ID card, national ID, or
        // tax number in the committed fixtures: no nine-digit run, as a UK
        // passport or a US SSN without dashes is, and no NI number.
        for (name, bytes) in files() {
            let text = String::from_utf8_lossy(&bytes);
            assert_eq!(digit_runs(&text, 9), Vec::<String>::new(), "{name}");
            assert_eq!(ni_numbers(&text), Vec::<String>::new(), "{name}");
        }
        assert_eq!(digit_runs("a 123456789 b 1234567890", 9), ["123456789"]);
        assert_eq!(ni_numbers("QQ123456C and AB12345C"), ["QQ123456C"]);
    }

    #[test]
    fn every_fixture_id_is_unique_and_names_a_story_and_a_reach() {
        let all = edge_fixtures();
        let mut seen = std::collections::BTreeSet::new();
        for one in &all {
            assert!(seen.insert(one.id), "{} twice", one.id);
            assert!(!one.stories.is_empty(), "{}", one.id);
            assert!(
                ["typed", "stored", "date", "unit"].contains(&one.reach),
                "{}",
                one.id
            );
            assert_eq!(one.state.is_empty(), one.reach == "unit", "{}", one.id);
        }
        assert_eq!(all.len(), 24);
        assert_eq!(datasets().len(), 8, "one dataset per flow area");
    }

    #[test]
    fn no_fixture_holds_a_real_address() {
        for (name, bytes) in files() {
            let text = String::from_utf8_lossy(&bytes);
            for word in text.split(|c: char| c.is_whitespace() || "\"'<>(),[]\\".contains(c)) {
                let Some((_, domain)) = word.rsplit_once('@') else {
                    continue;
                };
                let domain = domain.trim_end_matches(['.', ';']).to_lowercase();
                if domain.is_empty() || !domain.contains('.') {
                    continue;
                }
                let reserved = [".test", ".invalid", "example.com", "example.org", "example.net"]
                    .iter()
                    .any(|end| domain.ends_with(end))
                    || domain.starts_with('[')
                    // An address given as a domain (uplink-domains Unusable entries), a real public domain the spec names.
                    || domain == "netflix.com";
                assert!(reserved, "{name}: {word}");
            }
        }
    }
}
