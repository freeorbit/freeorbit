//! A plugin's test-data spec is a folder, `docs/plugins/<plugin-id>/test-data/`,
//! with one file per flow area (decided 2026-11-07). `README.md` holds the
//! `Updated:` line and the index, `core.md` the rules and spec every area
//! shares, `formats.md` the format rules, and each area file its own rules,
//! datasets, fixtures, journey states, and gaps. A story reaches the files
//! that name it, so a refresh reads `core.md` and only those.
//!
//! An area may instead be a folder, such as `guides-tab/`, one level down,
//! with its own `README.md` and one short file per part or topic (piloted
//! 2026-11-13). Its files are named `guides-tab/rules.md` and so on, and the
//! index shows the folder as one row.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::coverage::StoryId;

/// Files every refresh reads, in this order, before the area files.
pub const SHARED: [&str; 3] = ["README.md", "core.md", "formats.md"];
/// Past this size an area file is hard to review in one go.
pub const LARGE_BYTES: usize = 40 * 1024;

const INDEX_START: &str = "<!-- areas -->";
const INDEX_END: &str = "<!-- /areas -->";

pub struct SpecFile {
    pub name: String,
    pub text: String,
}

/// An area's docs folder, from `areas` in `.workflow/config.json`, such as
/// `docs/app` for the app and `docs/plugins/uplink` for a plugin.
pub fn docs(root: &Path, area: &str) -> Option<PathBuf> {
    config_areas(root)
        .into_iter()
        .find(|(id, _)| id == area)
        .map(|(_, docs)| root.join(docs))
}

/// A dataset heading's ID: `DS-GM-27`, the area-qualified form, or an
/// old `D27`.
pub fn is_dataset_id(id: &str) -> bool {
    let digits = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
    if let Some(rest) = id.strip_prefix("DS-") {
        return rest.split_once('-').is_some_and(|(prefix, n)| {
            !prefix.is_empty() && prefix.chars().all(|c| c.is_ascii_uppercase()) && digits(n)
        });
    }
    id.strip_prefix('D').is_some_and(digits)
}

/// The ids of the config's areas that have a test-data folder, by id.
pub fn spec_areas(root: &Path) -> Vec<String> {
    let mut ids: Vec<String> = config_areas(root)
        .into_iter()
        .filter(|(_, docs)| root.join(docs).join("test-data").is_dir())
        .map(|(id, _)| id)
        .collect();
    ids.sort();
    ids
}

fn config_areas(root: &Path) -> Vec<(String, String)> {
    let Ok(text) = std::fs::read_to_string(root.join(".workflow/config.json")) else {
        return Vec::new();
    };
    let Ok(config) = serde_json::from_str::<serde_json::Value>(&text) else {
        return Vec::new();
    };
    config["areas"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|area| {
            Some((
                area["id"].as_str()?.to_owned(),
                area["docs"].as_str()?.to_owned(),
            ))
        })
        .collect()
}

/// An area's test-data folder. An area the config does not name falls back
/// to `docs/plugins/<area>`, so a scratch root in a test still works.
pub fn folder(root: &Path, area: &str) -> PathBuf {
    docs(root, area)
        .unwrap_or_else(|| root.join(format!("docs/plugins/{area}")))
        .join("test-data")
}

/// The Markdown files in a folder, by name.
fn markdown_in(folder: &Path) -> Result<Vec<String>, String> {
    let entries =
        std::fs::read_dir(folder).map_err(|err| format!("{}: {err}", folder.display()))?;
    Ok(entries
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.ends_with(".md"))
        .collect())
}

/// The folder's Markdown files: the shared ones first, then the areas by name.
/// An area folder one level down adds its files as `<folder>/<file>.md`.
pub fn read(folder: &Path) -> Result<Vec<SpecFile>, String> {
    let mut names = markdown_in(folder)?;
    let entries =
        std::fs::read_dir(folder).map_err(|err| format!("{}: {err}", folder.display()))?;
    for entry in entries.filter_map(Result::ok) {
        if !entry.path().is_dir() {
            continue;
        }
        let Ok(dir) = entry.file_name().into_string() else {
            continue;
        };
        for name in markdown_in(&entry.path())? {
            names.push(format!("{dir}/{name}"));
        }
    }
    names.sort_by_key(|name| {
        (
            SHARED
                .iter()
                .position(|s| s == name)
                .unwrap_or(SHARED.len()),
            name.clone(),
        )
    });
    names
        .into_iter()
        .map(|name| {
            let path = folder.join(&name);
            let text = std::fs::read_to_string(&path)
                .map_err(|err| format!("{}: {err}", path.display()))?;
            Ok(SpecFile { name, text })
        })
        .collect()
}

/// Every file as one text, for the journey parser. Each file starts a section.
pub fn joined(files: &[SpecFile]) -> String {
    files
        .iter()
        .map(|file| file.text.trim_end())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Every file joined, each under the section a folder file holds when it has
/// no `##` heading of its own: a flow area's `states.md` is its journey states.
pub fn joined_as_sections(files: &[SpecFile]) -> String {
    files
        .iter()
        .map(|file| {
            let text = file.text.trim_end();
            let headed = text.lines().any(|line| line.starts_with("## "));
            if file.name.ends_with("/states.md") && !headed {
                format!("## Journey states\n\n{text}")
            } else {
                text.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// A file without its `## Rules` and `## Gaps` sections. Rules are Ken's,
/// not the spec's, and a gap or a dispute row is a question for the next
/// refresh, so neither asks for a new generator.
pub fn without_rules_or_gaps(text: &str) -> String {
    let mut out = String::new();
    let mut left_out = false;
    for line in text.lines() {
        if let Some(head) = line.strip_prefix("## ") {
            left_out = matches!(head.trim(), "Rules" | "Gaps");
        }
        if !left_out {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

/// The text the generator stamp's fingerprint covers: the spec, not the rules
/// or the gaps.
pub fn spec_text(files: &[SpecFile]) -> String {
    files
        .iter()
        .map(|file| format!("{}\n{}", file.name, without_rules_or_gaps(&file.text)))
        .collect()
}

/// Each story id in a line, with a range such as `GM-03 to GM-05` filled in.
pub fn ids_in(line: &str) -> Vec<StoryId> {
    let words: Vec<&str> = line
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
        .filter(|word| !word.is_empty())
        .collect();
    let mut out = Vec::new();
    let mut at = 0;
    while at < words.len() {
        if let Some(first) = StoryId::parse(words[at]) {
            let last = (words.get(at + 1) == Some(&"to"))
                .then(|| words.get(at + 2).and_then(|word| StoryId::parse(word)))
                .flatten()
                .filter(|last| last.prefix() == first.prefix() && last.number() > first.number());
            match last {
                Some(last) => {
                    for number in first.number()..=last.number() {
                        out.push(StoryId::new(first.prefix(), number));
                    }
                    at += 3;
                    continue;
                }
                None => out.push(first),
            }
        }
        at += 1;
    }
    out
}

/// What a story touches in one file.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Reached {
    pub file: String,
    /// `Covers:` lines and fixture rows that name it.
    pub covers: usize,
    /// Rule lines that name it.
    pub rules: usize,
    /// Anything else: steps, states, gaps.
    pub other: usize,
}

/// The files any of these stories reach, with how. `core.md` and the shared
/// files are always read, so they are listed only when they name a story.
/// A table row names its stories in its `Stories` or `Covers` column, so a
/// story a rule's wording mentions in passing does not reach it.
pub fn route(files: &[SpecFile], stories: &[StoryId]) -> Vec<Reached> {
    let wanted: BTreeSet<&StoryId> = stories.iter().collect();
    let mut out = Vec::new();
    // A README's index names every story, so it would reach them all.
    for file in files.iter().filter(|file| !is_readme(&file.name)) {
        let mut reached = Reached {
            file: file.name.clone(),
            ..Reached::default()
        };
        for line in lines(&file.text) {
            if !line.ids.iter().any(|id| wanted.contains(id)) {
                continue;
            }
            if line.section == "Rules" {
                reached.rules += 1;
            } else if line.covers {
                reached.covers += 1;
            } else {
                reached.other += 1;
            }
        }
        if reached.covers + reached.rules + reached.other > 0 {
            out.push(reached);
        }
    }
    out
}

/// Whether a file is a README, at the top or in an area folder.
fn is_readme(name: &str) -> bool {
    name == "README.md" || name.ends_with("/README.md")
}

/// A table row's cells, without the outer pipes.
fn cells(line: &str) -> Vec<&str> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(str::trim)
        .collect()
}

/// The sections whose rows say what a passing run covers.
const COVERING: [&str; 2] = ["Checks", "Edge-case fixtures"];

/// One line of a spec file that names stories.
struct Line<'a> {
    section: &'a str,
    /// A `Covers:` line, or a row of a checks or fixture table.
    covers: bool,
    ids: Vec<StoryId>,
}

/// Each line of a file with the stories it names. A table row names them in
/// the column headed `Stories` or `Covers`, or, for a fixture table with
/// neither, the third column. Header and divider rows name none.
fn lines(text: &str) -> Vec<Line<'_>> {
    let mut out = Vec::new();
    let mut section = "";
    let mut column: Option<Option<usize>> = None;
    for line in text.lines() {
        if let Some(head) = line.strip_prefix("## ") {
            section = head.trim();
            column = None;
            continue;
        }
        if !line.trim_start().starts_with('|') {
            column = None;
            let covers = line.starts_with("Covers:");
            out.push(Line {
                section,
                covers,
                ids: ids_in(line),
            });
            continue;
        }
        let row = cells(line);
        let Some(found) = column else {
            let found = row
                .iter()
                .position(|cell| *cell == "Stories" || *cell == "Covers")
                .or((section == "Edge-case fixtures").then_some(2));
            column = Some(found);
            continue;
        };
        if row
            .iter()
            .all(|cell| cell.chars().all(|c| c == '-' || c == ':'))
        {
            continue;
        }
        let ids = match found {
            Some(index) => row.get(index).map(|cell| ids_in(cell)).unwrap_or_default(),
            None => ids_in(line),
        };
        out.push(Line {
            section,
            covers: COVERING.contains(&section),
            ids,
        });
    }
    out
}

/// The stories a file covers: its `Covers:` lines and the rows of its checks
/// and fixture tables.
pub fn covered(file: &SpecFile) -> BTreeSet<StoryId> {
    lines(&file.text)
        .into_iter()
        .filter(|line| line.covers)
        .flat_map(|line| line.ids)
        .collect()
}

/// The index table for `README.md`: each area, its flows, datasets, and stories.
/// An area folder is one row, linked to its own README.
pub fn index(files: &[SpecFile]) -> String {
    let mut out =
        String::from("| File | Flows | Datasets | Stories |\n| --- | --- | --- | --- |\n");
    let mut areas: Vec<(String, String, Vec<&SpecFile>)> = Vec::new();
    for file in files.iter().filter(|file| file.name != "README.md") {
        let (label, link) = match file.name.split_once('/') {
            Some((dir, _)) => (format!("{dir}/"), format!("{dir}/README.md")),
            None => (file.name.clone(), file.name.clone()),
        };
        match areas.iter_mut().find(|(have, _, _)| *have == label) {
            Some((_, _, group)) => group.push(file),
            None => areas.push((label, link, vec![file])),
        }
    }
    for (label, link, group) in areas {
        let flows = group
            .iter()
            .flat_map(|file| file.text.lines())
            .find_map(|line| line.strip_prefix("Flows: "))
            .map(|rest| {
                rest.split(". ")
                    .next()
                    .unwrap_or(rest)
                    .trim_end_matches('.')
            })
            .unwrap_or("Every area");
        let datasets: Vec<&str> = group
            .iter()
            .flat_map(|file| file.text.lines())
            .filter_map(|line| line.strip_prefix("### "))
            .filter_map(|head| head.split_once(". ").map(|(id, _)| id))
            .filter(|id| is_dataset_id(id))
            .collect();
        let stories: BTreeSet<StoryId> = group.iter().flat_map(|file| covered(file)).collect();
        let stories: Vec<String> = stories.iter().map(ToString::to_string).collect();
        let dash = |list: String| {
            if list.is_empty() {
                "none".to_owned()
            } else {
                list
            }
        };
        out.push_str(&format!(
            "| [{label}]({link}) | {flows} | {} | {} |\n",
            dash(datasets.join(", ")),
            dash(stories.join(", ")),
        ));
    }
    out
}

/// `README.md` with its index replaced. None when the markers are missing.
pub fn with_index(readme: &str, table: &str) -> Option<String> {
    let start = readme.find(INDEX_START)? + INDEX_START.len();
    let end = readme[start..].find(INDEX_END)? + start;
    Some(format!("{}\n{}{}", &readme[..start], table, &readme[end..]))
}

/// Area files past the review size.
pub fn large(files: &[SpecFile]) -> Vec<(&str, usize)> {
    files
        .iter()
        .filter(|file| !SHARED.contains(&file.name.as_str()) && file.text.len() > LARGE_BYTES)
        .map(|file| (file.name.as_str(), file.text.len()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coverage::{acceptance, repo_root, stories_path};

    fn file(name: &str, text: &str) -> SpecFile {
        SpecFile {
            name: name.to_owned(),
            text: text.to_owned(),
        }
    }

    fn id(text: &str) -> StoryId {
        StoryId::parse(text).unwrap()
    }

    #[test]
    fn a_range_names_every_story_in_it() {
        let ids: Vec<String> = ids_in("after GM-03 to GM-05 and GM-24 were revised")
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(ids, ["GM-03", "GM-04", "GM-05", "GM-24"]);
    }

    #[test]
    fn a_story_reaches_only_the_files_that_name_it() {
        let files = [
            file("core.md", "## Rules\n\n- Seeds are fixed (2026-10-28).\n"),
            file(
                "guides.md",
                "## Rules\n\n- Four tabs (GM-16; 2026-11-07).\n\n## Datasets\n\n### DS-GM-20. Guides\n\nCovers: GM-16, GM-31.\n\n## Gaps\n\n- GM-16 help pages.\n",
            ),
            file("move.md", "## Datasets\n\n### DS-GM-05. Labels\n\nCovers: GM-07.\n"),
        ];
        let reached = route(&files, &[id("GM-16")]);
        assert_eq!(
            reached,
            [Reached {
                file: "guides.md".to_owned(),
                covers: 1,
                rules: 1,
                other: 1
            }]
        );
    }

    #[test]
    fn the_fingerprint_leaves_the_rules_and_gaps_out() {
        let before = [file(
            "a.md",
            "# A\n\n## Rules\n\n- One.\n\n## Datasets\n\nCovers: GM-01.\n",
        )];
        let after = [file(
            "a.md",
            "# A\n\n## Rules\n\n- One.\n- Two.\n\n## Datasets\n\nCovers: GM-01.\n",
        )];
        assert_eq!(spec_text(&before), spec_text(&after));
        let open = [file(
            "a.md",
            "# A\n\n## Datasets\n\nCovers: GM-01.\n\n## Gaps\n\nNo open gaps.\n",
        )];
        let disputed = [file(
            "a.md",
            "# A\n\n## Datasets\n\nCovers: GM-01.\n\n## Gaps\n\n| G-GM-01 | dispute |\n",
        )];
        assert_eq!(spec_text(&open), spec_text(&disputed));
        let changed = [file(
            "a.md",
            "# A\n\n## Rules\n\n- One.\n\n## Datasets\n\nCovers: GM-02.\n",
        )];
        assert_ne!(spec_text(&before), spec_text(&changed));
    }

    #[test]
    fn the_index_lists_each_file_with_its_datasets_and_stories() {
        let files = [
            file("README.md", "x"),
            file("guides.md", "# G\n\nFlows: Guided account updates. Shared rules are in core.md.\n\n## Datasets\n\n### DS-GM-20. Guides\n\nCovers: GM-16.\n\n## Edge-case fixtures\n\n| Fixture | What | Covers | Reach |\n| --- | --- | --- | --- |\n| `f` | odd | GM-34 | unit |\n"),
        ];
        assert_eq!(
            index(&files),
            "| File | Flows | Datasets | Stories |\n| --- | --- | --- | --- |\n| [guides.md](guides.md) | Guided account updates | DS-GM-20 | GM-16, GM-34 |\n"
        );
    }

    #[test]
    fn a_fixture_table_names_its_stories_in_the_stories_column() {
        let pilot = file(
            "guides-tab/sent.md",
            "## Edge-case fixtures\n\n| Fixture | Varies | Expect | Stories | Rules |\n| --- | --- | --- | --- | --- |\n| `f` | odd GM-01 | fine GM-02 | GM-37, GM-38 | R-04 |\n",
        );
        let got: Vec<String> = covered(&pilot).iter().map(ToString::to_string).collect();
        assert_eq!(got, ["GM-37", "GM-38"]);
    }

    #[test]
    fn a_rules_table_reaches_only_the_stories_in_its_stories_column() {
        let rules = file(
            "guides-tab/rules.md",
            "## Rules\n\n| ID | Category | Rule | Stories | Accepted |\n| --- | --- | --- | --- | --- |\n| R-06 | Trust | checked like a GM-29 prompt | GM-37, GM-39 | 2026-11-13 |\n",
        );
        let reached = route(std::slice::from_ref(&rules), &[id("GM-37")]);
        assert_eq!(reached.len(), 1);
        assert_eq!((reached[0].rules, reached[0].covers), (1, 0));
        assert!(route(std::slice::from_ref(&rules), &[id("GM-29")]).is_empty());
        assert!(covered(&rules).is_empty());
    }

    #[test]
    fn a_folder_states_file_reads_as_journey_states() {
        let files = [
            file(
                "updates/states.md",
                "# States\n\n| State | What |\n| --- | --- |\n| `s-one` | x |\n",
            ),
            file(
                "updates/data.md",
                "# Data\n\n### D23. Mail\n\nStarts from: `s-one`\n",
            ),
        ];
        let spec = crate::journeys::parse(&joined_as_sections(&files));
        assert!(spec.states.contains("s-one"));
        assert_eq!(spec.journeys[0].starts, Some(vec!["s-one".to_owned()]));
    }

    #[test]
    fn a_checks_table_covers_its_stories() {
        let checks = file(
            "guides-tab/run.md",
            "## Checks\n\n| Check | Stories | Rules |\n| --- | --- | --- |\n| Spend shows beside the cap | GM-37 | R-09 |\n",
        );
        let got: Vec<String> = covered(&checks).iter().map(ToString::to_string).collect();
        assert_eq!(got, ["GM-37"]);
    }

    #[test]
    fn an_area_folder_is_one_index_row_and_its_readme_reaches_nothing() {
        let files = [
            file("README.md", "x"),
            file("guides-tab/README.md", "# T\n\nFlows: Find guides in bulk. Shared rules are in core.md.\n\nCovers GM-35.\n"),
            file("guides-tab/data.md", "## Datasets\n\n### DS-GM-22. Bulk\n\nCovers: GM-35, GM-36.\n"),
            file("guides-tab/run.md", "## Edge-case fixtures\n\n| Fixture | Varies | Expect | Stories | Rules |\n| --- | --- | --- | --- | --- |\n| `f` | odd | fine | GM-37 | R-09 |\n"),
        ];
        assert_eq!(
            index(&files),
            "| File | Flows | Datasets | Stories |\n| --- | --- | --- | --- |\n| [guides-tab/](guides-tab/README.md) | Find guides in bulk | DS-GM-22 | GM-35, GM-36, GM-37 |\n"
        );
        let reached = route(&files, &[id("GM-35")]);
        assert_eq!(reached.len(), 1);
        assert_eq!(reached[0].file, "guides-tab/data.md");
    }

    #[test]
    fn read_finds_files_one_folder_down() {
        let dir = std::env::temp_dir().join(format!("areas-read-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("guides-tab")).unwrap();
        std::fs::write(dir.join("core.md"), "c").unwrap();
        std::fs::write(dir.join("README.md"), "r").unwrap();
        std::fs::write(dir.join("guides-tab/rules.md"), "g").unwrap();
        std::fs::write(dir.join("guides-tab/notes.txt"), "n").unwrap();
        let names: Vec<String> = read(&dir).unwrap().into_iter().map(|f| f.name).collect();
        assert_eq!(names, ["README.md", "core.md", "guides-tab/rules.md"]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    fn plugins() -> Vec<String> {
        spec_areas(&repo_root())
    }

    #[test]
    fn every_readme_index_is_current() {
        for plugin in plugins() {
            let files = read(&folder(&repo_root(), &plugin)).unwrap();
            let readme = &files
                .iter()
                .find(|file| file.name == "README.md")
                .unwrap()
                .text;
            let want =
                with_index(readme, &index(&files)).expect("README.md needs the areas markers");
            assert!(
                *readme == want,
                "{plugin}: the area index is out of date. Run `cargo run -p freeorbit-testdata -- index {plugin} --write`."
            );
        }
    }

    #[test]
    fn every_story_is_covered_by_an_area_file() {
        for plugin in plugins() {
            let files = read(&folder(&repo_root(), &plugin)).unwrap();
            let mut seen = BTreeSet::new();
            for file in &files {
                seen.extend(covered(file));
                // Just in time: a later chunk's stories wait on a `Waits:` line
                // until their chunk starts and a refresh covers them.
                for line in file.text.lines().filter(|line| line.starts_with("Waits:")) {
                    seen.extend(ids_in(line));
                }
            }
            let stories = std::fs::read_to_string(stories_path(&plugin)).unwrap();
            let missing: Vec<String> = acceptance(&stories)
                .into_iter()
                .filter(|(id, text)| text.is_some() && !seen.contains(id))
                .map(|(id, _)| id.to_string())
                .collect();
            assert!(
                missing.is_empty(),
                "{plugin}: no Covers line names {}",
                missing.join(", ")
            );
        }
    }
}
