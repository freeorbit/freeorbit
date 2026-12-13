//! The files an E2E run picks in the app, written into the run's folder
//! before the walk: the plugin's fixtures, and an archive of each size
//! profile in each format with its manifest. The tester cannot run the
//! generator, so whatever it picks has to be on disk first. It also says
//! which typed fixtures in the spec have no file named after them, for a
//! person to judge: a typed text needs none, a picked archive does.

use std::path::Path;

use crate::journeys::{Reach, Spec};
use crate::{TestDataPlugin, DEFAULT_SEED};

/// What was written, and what could not be.
#[derive(Debug, Default)]
pub struct Written {
    pub lines: Vec<String>,
}

/// Write `plugin`'s fixtures to `out/fixtures` and its profile archives to
/// `out/<profile>.<format>`. A slow profile is left out unless `slow`.
pub fn write(plugin: &TestDataPlugin, out: &Path, slow: bool) -> Result<Written, String> {
    std::fs::create_dir_all(out).map_err(|err| err.to_string())?;
    let mut written = Written::default();
    let fixtures = out.join("fixtures");
    match (plugin.write_fixtures)(&fixtures) {
        Ok(()) => written
            .lines
            .push(format!("fixtures: {}", fixtures.display())),
        Err(message) => written.lines.push(format!("fixtures: none. {message}")),
    }
    for profile in plugin.profiles {
        if profile.slow && !slow {
            written.lines.push(format!(
                "profile {}: left out, slow to make. Add --slow to write it.",
                profile.name
            ));
            continue;
        }
        for format in plugin.formats {
            let path = out.join(format!("{}.{format}", profile.name));
            (plugin.generate)(profile.name, format, &path, DEFAULT_SEED)?;
            written
                .lines
                .push(format!("profile {}: {}", profile.name, path.display()));
        }
    }
    Ok(written)
}

/// Typed fixtures with no file or folder in `fixtures` whose name, before
/// any extension, is the fixture's ID.
pub fn typed_without_file(spec: &Spec, fixtures: &Path) -> Vec<String> {
    let names: Vec<String> = std::fs::read_dir(fixtures)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter_map(|entry| entry.file_name().into_string().ok())
                .collect()
        })
        .unwrap_or_default();
    let has_file = |id: &str| {
        names
            .iter()
            .any(|name| name == id || name.split('.').next() == Some(id))
    };
    spec.fixtures
        .iter()
        .filter(|fixture| matches!(fixture.reach, Reach::Typed(_)))
        .map(|fixture| fixture.id.trim_matches('`').to_owned())
        .filter(|id| !has_file(id))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journeys::parse;

    const SPEC: &str = "\
## Edge-case fixtures\n\n| Fixture | What | Stories | Reach |\n| --- | --- | --- | --- |\n\
| `cut-short` | A cut archive. | GM-01 | typed at `start`, pick it |\n\
| `split` | Parts. | GM-01 | typed at `start`, pick parts |\n\
| `odd-name` | A typed text. | GM-01 | typed at `start` |\n\
| `kept` | Stored. | GM-01 | stored in `start` |\n";

    #[test]
    fn a_typed_fixture_with_no_file_of_its_name_is_listed() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("cut-short.zip"), b"").unwrap();
        std::fs::create_dir(dir.path().join("split")).unwrap();
        let missing = typed_without_file(&parse(SPEC), dir.path());
        assert_eq!(missing, ["odd-name"]);
    }

    #[test]
    fn uplink_writes_its_fixtures_and_the_quick_profiles() {
        let dir = tempfile::tempdir().unwrap();
        let written = write(&crate::uplink::plugin(), dir.path(), false).unwrap();
        assert!(dir.path().join("fixtures/README.md").exists());
        assert!(dir.path().join("d27-tiny.zip").exists());
        assert!(dir.path().join("d27-tiny.zip.manifest.json").exists());
        assert!(dir.path().join("d27-small.tgz").exists());
        assert!(!dir.path().join("d27-huge.zip").exists());
        assert!(written
            .lines
            .iter()
            .any(|line| line.starts_with("profile d27-huge: left out")));
    }

    #[test]
    fn downlink_writes_its_fixtures_and_each_profile_as_json() {
        let dir = tempfile::tempdir().unwrap();
        write(&crate::downlink::plugin(), dir.path(), false).unwrap();
        assert!(dir.path().join("fixtures/README.md").exists());
        assert!(dir.path().join("small.json").exists());
        assert!(dir.path().join("medium-companies-v2.toml").exists());
        assert!(dir.path().join("large-payload.json").exists());
    }
}
