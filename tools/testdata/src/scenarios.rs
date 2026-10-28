//! Seeded app states. The shell states live here. Each plugin adds its own
//! in `src/<plugin>/scenarios.rs`, and this list includes them.

use dealphabet_core::{Core, CoreError};

pub struct Scenario {
    pub name: &'static str,
    pub about: &'static str,
    pub build: fn(&Core) -> Result<(), CoreError>,
}

pub fn all() -> Vec<Scenario> {
    let mut list = vec![Scenario {
        name: "fresh",
        about:
            "First run finished, privacy promise accepted, nothing installed. Opens on the catalog.",
        build: fresh,
    }];
    list.extend(crate::degoogle_gmail::scenarios::all());
    list
}

pub fn find(name: &str) -> Option<Scenario> {
    all().into_iter().find(|s| s.name == name)
}

pub fn fresh(core: &Core) -> Result<(), CoreError> {
    core.accept_privacy()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build(name: &str) -> (tempfile::TempDir, Core) {
        let dir = tempfile::tempdir().unwrap();
        let core = crate::open(dir.path()).unwrap();
        (find(name).unwrap().build)(&core).unwrap();
        (dir, core)
    }

    #[test]
    fn names_are_unique_and_kebab_case() {
        let mut seen = std::collections::HashSet::new();
        for s in all() {
            assert!(seen.insert(s.name), "duplicate scenario {}", s.name);
            assert!(s
                .name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'));
        }
    }

    #[test]
    fn fresh_opens_on_the_catalog() {
        let (_dir, core) = build("fresh");
        assert!(core.app_state().unwrap().privacy_accepted);
        assert!(core.plugins().unwrap().iter().all(|p| !p.installed));
        assert_eq!(core.journey_place().unwrap(), None);
    }
}
