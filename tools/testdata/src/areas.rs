//! A plugin's test-data spec is a folder, `docs/plugins/<plugin-id>/test-data/`,
//! with one file per flow area (decided 2026-11-07). `README.md` holds the
//! `Updated:` line and the index, `core.md` the rules and spec every area
//! shares, `formats.md` the format rules, and each area file its own rules,
//! datasets, fixtures, journey states, and gaps. A story reaches the files
//! that name it, so a refresh reads `core.md` and only those.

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

pub fn folder(root: &Path, plugin: &str) -> PathBuf {
    root.join(format!("docs/plugins/{plugin}/test-data"))
}

/// The folder's Markdown files: the shared ones first, then the areas by name.
pub fn read(folder: &Path) -> Result<Vec<SpecFile>, String> {
    let entries =
        std::fs::read_dir(folder).map_err(|err| format!("{}: {err}", folder.display()))?;
    let mut names: Vec<String> = entries
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.ends_with(".md"))
        .collect();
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

/// A file without its `## Rules` section. Rules are Ken's, not the spec's,
/// so a rule change does not ask for a new generator.
pub fn without_rules(text: &str) -> String {
    let mut out = String::new();
    let mut in_rules = false;
    for line in text.lines() {
        if let Some(head) = line.strip_prefix("## ") {
            in_rules = head.trim() == "Rules";
        }
        if !in_rules {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

/// The text the generator stamp's fingerprint covers: the spec, not the rules.
pub fn spec_text(files: &[SpecFile]) -> String {
    files
        .iter()
        .map(|file| format!("{}\n{}", file.name, without_rules(&file.text)))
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
pub fn route(files: &[SpecFile], stories: &[StoryId]) -> Vec<Reached> {
    let wanted: BTreeSet<&StoryId> = stories.iter().collect();
    let mut out = Vec::new();
    // The README's index names every story, so it would reach them all.
    for file in files.iter().filter(|file| file.name != "README.md") {
        let mut reached = Reached {
            file: file.name.clone(),
            ..Reached::default()
        };
        let mut section = "";
        for line in file.text.lines() {
            if let Some(head) = line.strip_prefix("## ") {
                section = head.trim();
                continue;
            }
            if !ids_in(line).iter().any(|id| wanted.contains(id)) {
                continue;
            }
            if section == "Rules" {
                reached.rules += 1;
            } else if line.starts_with("Covers:")
                || (section == "Edge-case fixtures" && line.starts_with('|'))
            {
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

/// The stories a file covers: its `Covers:` lines and fixture rows.
pub fn covered(file: &SpecFile) -> BTreeSet<StoryId> {
    let mut out = BTreeSet::new();
    let mut section = "";
    for line in file.text.lines() {
        if let Some(head) = line.strip_prefix("## ") {
            section = head.trim();
        } else if let Some(rest) = line.strip_prefix("Covers:") {
            out.extend(ids_in(rest));
        } else if section == "Edge-case fixtures" && line.starts_with('|') {
            let cells: Vec<&str> = line.trim().trim_matches('|').split('|').collect();
            if let Some(cell) = cells.get(2) {
                out.extend(ids_in(cell));
            }
        }
    }
    out
}

/// The index table for `README.md`: each area, its flows, datasets, and stories.
pub fn index(files: &[SpecFile]) -> String {
    let mut out =
        String::from("| File | Flows | Datasets | Stories |\n| --- | --- | --- | --- |\n");
    for file in files.iter().filter(|file| file.name != "README.md") {
        let flows = file
            .text
            .lines()
            .find_map(|line| line.strip_prefix("Flows: "))
            .map(|rest| {
                rest.split(". ")
                    .next()
                    .unwrap_or(rest)
                    .trim_end_matches('.')
            })
            .unwrap_or("Every area");
        let datasets: Vec<&str> = file
            .text
            .lines()
            .filter_map(|line| line.strip_prefix("### "))
            .filter_map(|head| head.split_once(". ").map(|(id, _)| id))
            .filter(|id| {
                id.starts_with('D') && id[1..].chars().all(|c| c.is_ascii_digit()) && id.len() > 1
            })
            .collect();
        let stories: Vec<String> = covered(file).iter().map(ToString::to_string).collect();
        let dash = |list: String| {
            if list.is_empty() {
                "none".to_owned()
            } else {
                list
            }
        };
        out.push_str(&format!(
            "| [{name}]({name}) | {flows} | {} | {} |\n",
            dash(datasets.join(", ")),
            dash(stories.join(", ")),
            name = file.name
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
                "## Rules\n\n- Four tabs (GM-16; 2026-11-07).\n\n## Datasets\n\n### D20. Guides\n\nCovers: GM-16, GM-31.\n\n## Gaps\n\n- GM-16 help pages.\n",
            ),
            file("move.md", "## Datasets\n\n### D05. Labels\n\nCovers: GM-07.\n"),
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
    fn the_fingerprint_leaves_the_rules_out() {
        let before = [file(
            "a.md",
            "# A\n\n## Rules\n\n- One.\n\n## Datasets\n\nCovers: GM-01.\n",
        )];
        let after = [file(
            "a.md",
            "# A\n\n## Rules\n\n- One.\n- Two.\n\n## Datasets\n\nCovers: GM-01.\n",
        )];
        assert_eq!(spec_text(&before), spec_text(&after));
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
            file("guides.md", "# G\n\nFlows: Guided account updates. Shared rules are in core.md.\n\n## Datasets\n\n### D20. Guides\n\nCovers: GM-16.\n\n## Edge-case fixtures\n\n| Fixture | What | Covers | Reach |\n| --- | --- | --- | --- |\n| `f` | odd | GM-34 | unit |\n"),
        ];
        assert_eq!(
            index(&files),
            "| File | Flows | Datasets | Stories |\n| --- | --- | --- | --- |\n| [guides.md](guides.md) | Guided account updates | D20 | GM-16, GM-34 |\n"
        );
    }

    fn plugins() -> Vec<String> {
        let mut out: Vec<String> = std::fs::read_dir(repo_root().join("docs/plugins"))
            .unwrap()
            .filter_map(|entry| {
                let entry = entry.ok()?;
                entry
                    .path()
                    .join("test-data")
                    .is_dir()
                    .then(|| entry.file_name().into_string().ok())?
            })
            .collect();
        out.sort();
        out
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
