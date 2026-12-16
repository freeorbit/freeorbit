//! What each test-data journey can start from, and how each edge-case
//! fixture is reached (decided 2026-11-05). It reads a plugin's
//! `test-data.md`: each `### DS-<area>-<n>.` journey's `Covers:` and `Starts from:`
//! lines, the `## Journey states` list, and the fixture table's `Reach`
//! column. It reports facts for a person or model to judge, and fails nothing.

use std::collections::{BTreeMap, BTreeSet};

use crate::coverage::StoryId;

/// One `### DS-<area>-<n>.` section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Journey {
    pub id: String,
    pub title: String,
    pub covers: Vec<StoryId>,
    /// None until the spec gives the journey a `Starts from:` line.
    pub starts: Option<Vec<String>>,
}

/// How a fixture is reached, from the table's `Reach` column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reach {
    /// The user types it in the app, starting from this state.
    Typed(String),
    /// The user types a date there, on the state's fixed today.
    Date(String),
    /// Only a unit test can reach it.
    Unit,
    /// It is data this journey state holds.
    Stored(String),
    /// The column is missing or empty.
    NotSet,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fixture {
    pub id: String,
    pub stories: Vec<StoryId>,
    pub reach: Reach,
}

/// The test-data spec, read for this report.
#[derive(Debug, Default)]
pub struct Spec {
    pub journeys: Vec<Journey>,
    pub states: BTreeSet<String>,
    pub fixtures: Vec<Fixture>,
}

fn story_ids(text: &str) -> Vec<StoryId> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
        .filter_map(StoryId::parse)
        .collect()
}

/// Each `name` in backticks, in order.
fn ticked(text: &str) -> Vec<String> {
    text.split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

fn cells(line: &str) -> Option<Vec<String>> {
    let inner = line.trim().strip_prefix('|')?.strip_suffix('|')?;
    Some(
        inner
            .split('|')
            .map(|cell| cell.trim().to_owned())
            .collect(),
    )
}

/// A flow area file's journey states, datasets, and fixtures, read from its tables.
pub fn parse(spec: &str) -> Spec {
    let mut out = Spec::default();
    let mut section = "";
    let mut reach_column: Option<usize> = None;
    let mut stories_column: Option<usize> = None;
    for line in spec.lines() {
        if let Some(head) = line.strip_prefix("## ") {
            section = head.trim();
            reach_column = None;
            stories_column = None;
            continue;
        }
        if let Some(head) = line.strip_prefix("### ") {
            let (id, title) = head.split_once(". ").unwrap_or((head, ""));
            if crate::areas::is_dataset_id(id) {
                // A folder's `data.md` holds its datasets with no `##` above them.
                section = "Datasets";
                out.journeys.push(Journey {
                    id: id.to_owned(),
                    title: title.trim().to_owned(),
                    covers: Vec::new(),
                    starts: None,
                });
            }
            continue;
        }
        if section == "Datasets" {
            let Some(journey) = out.journeys.last_mut() else {
                continue;
            };
            if let Some(rest) = line.strip_prefix("Covers:") {
                journey.covers = story_ids(rest);
            } else if let Some(rest) = line.strip_prefix("Starts from:") {
                journey.starts = Some(ticked(rest));
            }
        } else if section == "Journey states" {
            // A list item, or a table row whose first cell names the state.
            let rest = line
                .strip_prefix("- `")
                .or_else(|| line.strip_prefix("| `"));
            if let Some((name, _)) = rest.and_then(|rest| rest.split_once('`')) {
                out.states.insert(name.to_owned());
            }
        } else if section == "Edge-case fixtures" {
            let Some(row) = cells(line) else { continue };
            if row
                .first()
                .is_some_and(|cell| cell == "ID" || cell == "Fixture" || cell.starts_with("---"))
            {
                if row
                    .first()
                    .is_some_and(|cell| cell == "ID" || cell == "Fixture")
                {
                    reach_column = row.iter().position(|cell| cell == "Reach");
                    stories_column = row
                        .iter()
                        .position(|cell| cell == "Covers" || cell == "Stories");
                }
                continue;
            }
            let reach = reach_column
                .and_then(|at| row.get(at))
                .map(|cell| read_reach(cell))
                .unwrap_or(Reach::NotSet);
            let stories = row
                .get(stories_column.unwrap_or(2))
                .map(|cell| story_ids(cell))
                .unwrap_or_default();
            // A row such as "X1 to X10" names a range; it is kept as written.
            out.fixtures.push(Fixture {
                id: row[0].clone(),
                stories,
                reach,
            });
        }
    }
    out
}

/// A `Reach` cell: ``typed at `state` ``, ``date at `state` ``,
/// ``stored in `state` ``, or `unit`, with any step after a comma.
fn read_reach(cell: &str) -> Reach {
    let state = || ticked(cell).into_iter().next();
    let cell = cell.trim();
    if cell == "unit" || cell.starts_with("unit,") {
        return Reach::Unit;
    }
    let kind = |word: &str| cell.starts_with(word);
    match state() {
        Some(state) if kind("typed at") => Reach::Typed(state),
        Some(state) if kind("date at") => Reach::Date(state),
        Some(state) if kind("stored in") => Reach::Stored(state),
        _ => Reach::NotSet,
    }
}

/// Every scenario that holds each state.
pub type Scenarios = BTreeMap<String, Vec<String>>;

/// Each journey state, with the scenarios that hold it.
pub fn scenarios_by_state(scenarios: &[(&str, &[&str])]) -> Scenarios {
    let mut out = Scenarios::new();
    for (name, states) in scenarios {
        for state in *states {
            out.entry((*state).to_owned())
                .or_default()
                .push((*name).to_owned());
        }
    }
    out
}

fn where_state(state: &str, spec: &Spec, scenarios: &Scenarios) -> String {
    match scenarios.get(state) {
        Some(names) => format!("`{state}` -> {}", names.join(", ")),
        None if spec.states.contains(state) => format!("`{state}` -> no scenario"),
        None => format!("`{state}` -> not in Journey states"),
    }
}

/// The report. `only` keeps the journeys and fixtures that cover those stories.
/// `named` says, for a unit fixture, the test files that name its ID.
pub fn report(
    spec: &Spec,
    scenarios: &Scenarios,
    only: Option<&[StoryId]>,
    named: &dyn Fn(&str) -> Vec<String>,
) -> String {
    let wanted =
        |stories: &[StoryId]| only.is_none_or(|ids| stories.iter().any(|id| ids.contains(id)));
    let mut out = String::new();
    for journey in spec
        .journeys
        .iter()
        .filter(|journey| wanted(&journey.covers))
    {
        let covers: Vec<_> = journey.covers.iter().map(ToString::to_string).collect();
        out.push_str(&format!(
            "{}. {} ({})\n",
            journey.id,
            journey.title,
            covers.join(", ")
        ));
        match &journey.starts {
            None => out.push_str("  starts from: not set\n"),
            Some(states) if states.is_empty() => out.push_str("  starts from: not set\n"),
            Some(states) => {
                let lines: Vec<_> = states
                    .iter()
                    .map(|state| where_state(state, spec, scenarios))
                    .collect();
                out.push_str(&format!("  starts from: {}\n", lines.join("; ")));
            }
        }
        let fixtures: Vec<&Fixture> = spec
            .fixtures
            .iter()
            .filter(|fixture| fixture.stories.iter().any(|id| journey.covers.contains(id)))
            .collect();
        let not_set: Vec<_> = fixtures
            .iter()
            .filter(|fixture| fixture.reach == Reach::NotSet)
            .map(|fixture| fixture.id.clone())
            .collect();
        if !not_set.is_empty() {
            out.push_str(&format!(
                "  fixtures, reach not set: {}\n",
                not_set.join(", ")
            ));
        }
        // Fixtures reached the same way share one line.
        let mut grouped: Vec<(String, Vec<String>)> = Vec::new();
        for fixture in &fixtures {
            let line = match &fixture.reach {
                Reach::Typed(state) => format!("typed at {}", where_state(state, spec, scenarios)),
                Reach::Date(state) => format!("date at {}", where_state(state, spec, scenarios)),
                Reach::Stored(state) => {
                    format!("stored in {}", where_state(state, spec, scenarios))
                }
                Reach::Unit => {
                    let files = named(&fixture.id);
                    if files.is_empty() {
                        "unit, not named in a test".to_owned()
                    } else {
                        format!("unit, named in {}", files.join(", "))
                    }
                }
                Reach::NotSet => continue,
            };
            match grouped.iter_mut().find(|(said, _)| *said == line) {
                Some((_, ids)) => ids.push(fixture.id.clone()),
                None => grouped.push((line, vec![fixture.id.clone()])),
            }
        }
        for (line, ids) in grouped {
            let label = if ids.len() == 1 {
                "fixture"
            } else {
                "fixtures"
            };
            out.push_str(&format!("  {label} {}: {line}\n", ids.join(", ")));
        }
    }
    if out.is_empty() {
        out.push_str("no journeys\n");
    }
    out
}

/// Whether `text` holds `id` as a word of its own, such as `X11` but not `X110`.
pub fn names(text: &str, id: &str) -> bool {
    text.match_indices(id).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + id.len()..].chars().next();
        let edge = |c: Option<char>| c.is_none_or(|c| !c.is_ascii_alphanumeric());
        edge(before) && edge(after)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPEC: &str = "# Spec\n\n## Datasets\n\n\
        ### DS-DR-1. Fresh start\nCovers: DR-01 (before), DR-02.\nStarts from: `fresh-install`.\n\n\
        ### DS-DR-13. Export\nCovers: DR-16, all lines.\nStarts from: `export-rows`, `gone`.\n\n\
        ### DS-DR-14. Remove\nCovers: DR-17.\n\n\
        ## Edge-case fixtures\n\n| Fixture | What | Stories | Reach |\n| --- | --- | --- | --- |\n\
        | C14 | A formula name. | DR-04, DR-16 | typed at `fresh-install`, then Add |\n\
        | T1 | A date. | DR-01 | date at `fresh-install` |\n\
        | X11 | Out of order. | DR-16 | stored in `export-rows`, then Export |\n\
        | X12 | Same day. | DR-16 | unit |\n\
        | S4 | Broken row. | DR-17 | |\n\n\
        ## Journey states\n\n- `fresh-install`. Nothing set.\n- `export-rows`. The X rows.\n";

    fn scenarios() -> Scenarios {
        scenarios_by_state(&[("downlink-fresh", &["fresh-install"])])
    }

    #[test]
    fn a_journey_says_where_it_starts_and_how_its_fixtures_are_reached() {
        let spec = parse(SPEC);
        assert_eq!(spec.journeys.len(), 3);
        assert_eq!(
            spec.journeys[0].starts.as_deref(),
            Some(&["fresh-install".to_owned()][..])
        );
        let text = report(&spec, &scenarios(), None, &|id| {
            if id == "X12" {
                vec!["remove.rs".into()]
            } else {
                Vec::new()
            }
        });
        assert!(text.contains("DS-DR-1. Fresh start (DR-01, DR-02)\n  starts from: `fresh-install` -> downlink-fresh\n  fixture T1: date at `fresh-install` -> downlink-fresh\n"));
        assert!(text.contains(
            "starts from: `export-rows` -> no scenario; `gone` -> not in Journey states"
        ));
        assert!(text.contains("  fixture C14: typed at `fresh-install` -> downlink-fresh\n"));
        assert!(text.contains("  fixture X11: stored in `export-rows` -> no scenario\n"));
        assert!(text.contains("  fixture X12: unit, named in remove.rs\n"));
        assert!(text.contains(
            "DS-DR-14. Remove (DR-17)\n  starts from: not set\n  fixtures, reach not set: S4\n"
        ));
    }

    #[test]
    fn states_and_stories_are_read_from_tables_too() {
        let spec = parse(
            "## Edge-case fixtures\n\n| Fixture | Varies | Expect | Stories | Rules | Reach |\n| --- | --- | --- | --- | --- | --- |\n\
            | `f` | odd | fine | GM-37 | R-09 | unit |\n\n\
            ## Journey states\n\n| State | What is already done |\n| --- | --- |\n| `tab-ready` | Nothing yet. |\n",
        );
        assert!(spec.states.contains("tab-ready"));
        assert_eq!(spec.fixtures[0].stories.len(), 1);
        assert_eq!(spec.fixtures[0].stories[0].to_string(), "GM-37");
    }

    #[test]
    fn only_the_chunks_stories_are_reported() {
        let spec = parse(SPEC);
        let only = [StoryId::parse("DR-17").unwrap()];
        let text = report(&spec, &scenarios(), Some(&only), &|_| Vec::new());
        assert!(text.starts_with("DS-DR-14. Remove"));
        assert!(!text.contains("DS-DR-1."));
    }

    #[test]
    fn a_fixture_id_is_named_only_as_a_word_of_its_own() {
        assert!(names("// X11: entered out of order", "X11"));
        assert!(!names("X110 and AX11", "X11"));
    }
}
