//! Which stories the test-data spec still covers. Each story's Acceptance
//! block is hashed, and `docs/plugins/<plugin-id>/test-data/coverage.toml`
//! keeps the hash the spec last covered. A story whose hash differs, or that
//! has no entry, is stale. Stale stories wait for the next chunk start, where
//! one designer refresh covers them. See `docs/workflow/test-data-process.md`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// A story id sorts by its prefix, then its number, so GM-2 comes before GM-10.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct StoryId {
    prefix: String,
    number: u32,
}

impl StoryId {
    /// A story id from its prefix and number, such as `GM` and 16.
    pub fn new(prefix: &str, number: u32) -> Self {
        Self {
            prefix: prefix.to_owned(),
            number,
        }
    }

    pub fn prefix(&self) -> &str {
        &self.prefix
    }

    pub fn number(&self) -> u32 {
        self.number
    }

    /// A story id such as `GM-16`: an uppercase prefix, a dash, and a
    /// number. Anything else is None.
    pub fn parse(text: &str) -> Option<Self> {
        let (prefix, number) = text.trim().split_once('-')?;
        if prefix.is_empty() || !prefix.chars().all(|c| c.is_ascii_uppercase()) {
            return None;
        }
        Some(Self {
            prefix: prefix.to_owned(),
            number: number.parse().ok()?,
        })
    }
}

impl std::fmt::Display for StoryId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}-{:02}", self.prefix, self.number)
    }
}

/// Each story's normalized Acceptance text. A removed story has none.
pub fn acceptance(stories: &str) -> BTreeMap<StoryId, Option<String>> {
    let mut out = BTreeMap::new();
    let mut current: Option<(StoryId, Vec<String>, bool)> = None;
    let finish = |story: Option<(StoryId, Vec<String>, bool)>,
                  out: &mut BTreeMap<StoryId, Option<String>>| {
        if let Some((id, lines, seen)) = story {
            out.insert(id, seen.then(|| lines.join("\n")));
        }
    };
    for line in stories.lines() {
        if let Some(head) = line.strip_prefix("### ") {
            finish(current.take(), &mut out);
            let id = head.split('.').next().and_then(StoryId::parse);
            current = id.map(|id| (id, Vec::new(), false));
            continue;
        }
        if line.starts_with("## ") {
            finish(current.take(), &mut out);
            continue;
        }
        let Some((_, lines, seen)) = current.as_mut() else {
            continue;
        };
        if line.trim() == "Acceptance:" {
            *seen = true;
        } else if *seen && !line.trim().is_empty() {
            lines.push(normalize(line));
        }
    }
    finish(current.take(), &mut out);
    out
}

/// Runs of whitespace become one space, and a trailing period is dropped.
fn normalize(line: &str) -> String {
    let joined = line.split_whitespace().collect::<Vec<_>>().join(" ");
    joined.strip_suffix('.').unwrap_or(&joined).to_owned()
}

/// The same FNV-1a hash the spec stamp uses.
pub fn hash(text: &str) -> String {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

/// The story ids listed for these chunks in the Stories column of the build
/// order table. A chunk id is its number with any letter, such as `14b`, or
/// that with a `CH-` prefix, such as `CH-89`; either form matches the other.
/// The Stories column is found from each table's header row, since the newer
/// tables have a Title column between the chunk and its stories.
pub fn chunk_stories(build_order: &str, chunks: &[String]) -> Vec<StoryId> {
    let wanted: Vec<&str> = chunks.iter().map(|chunk| chunk_number(chunk)).collect();
    let mut stories_col = 2;
    let mut out = Vec::new();
    for line in build_order.lines() {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        if cells.len() < 4 {
            continue;
        }
        if let Some(col) = cells.iter().position(|cell| *cell == "Stories") {
            stories_col = col;
            continue;
        }
        let Some(id) = cells[1].split('.').next().map(chunk_number) else {
            continue;
        };
        if !id.starts_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        if wanted.iter().any(|chunk| chunk.eq_ignore_ascii_case(id)) {
            for item in cells.get(stories_col).unwrap_or(&"").split(',') {
                out.extend(story_range(item));
            }
        }
    }
    out
}

/// A chunk id without its `CH-` prefix, if it has one.
fn chunk_number(chunk: &str) -> &str {
    let chunk = chunk.trim();
    match chunk.get(..3) {
        Some(prefix) if prefix.eq_ignore_ascii_case("CH-") => &chunk[3..],
        _ => chunk,
    }
}

/// One story, or a range such as `APP-01 to APP-44`, as its ids.
fn story_range(item: &str) -> Vec<StoryId> {
    let Some((first, last)) = item.split_once(" to ") else {
        return StoryId::parse(item).into_iter().collect();
    };
    match (StoryId::parse(first), StoryId::parse(last)) {
        (Some(first), Some(last)) if first.prefix == last.prefix => (first.number..=last.number)
            .map(|number| StoryId::new(&first.prefix, number))
            .collect(),
        _ => Vec::new(),
    }
}

/// The hashes the spec last covered, from the coverage file.
pub fn read_covered(text: &str) -> Result<BTreeMap<StoryId, String>, String> {
    let table: toml::Table = toml::from_str(text).map_err(|err| err.to_string())?;
    let Some(stories) = table.get("stories").and_then(|v| v.as_table()) else {
        return Ok(BTreeMap::new());
    };
    stories
        .iter()
        .map(|(id, value)| {
            let id = StoryId::parse(id).ok_or_else(|| format!("`{id}` is not a story id"))?;
            let value = value.as_str().ok_or_else(|| format!("{id} has no hash"))?;
            Ok((id, value.to_owned()))
        })
        .collect()
}

/// The coverage file's text: each story's acceptance hash when the spec
/// last covered it, under a header that says what the file is.
pub fn write_covered(plugin: &str, covered: &BTreeMap<StoryId, String>) -> String {
    let mut out = format!(
        "# The acceptance hash of each story when the test-data spec last covered it.\n\
         # A story whose hash differs is stale until the next chunk start.\n\
         # Written by `cargo run -p freeorbit-testdata -- covered {plugin} <ids>`.\n\
         # Do not edit by hand. See docs/workflow/test-data-process.md.\n\n[stories]\n"
    );
    for (id, hash) in covered {
        out.push_str(&format!("{id} = \"{hash}\"\n"));
    }
    out
}

/// Stories whose acceptance is not what the spec last covered. With
/// `only`, just those stories are checked.
pub fn stale(
    stories: &str,
    covered: &BTreeMap<StoryId, String>,
    only: Option<&[StoryId]>,
) -> Vec<StoryId> {
    acceptance(stories)
        .into_iter()
        .filter(|(id, _)| only.is_none_or(|ids| ids.contains(id)))
        .filter_map(|(id, text)| {
            let text = text?;
            (covered.get(&id) != Some(&hash(&text))).then_some(id)
        })
        .collect()
}

/// Record the current hashes for these stories. Removed stories leave the file.
pub fn mark(
    stories: &str,
    covered: &mut BTreeMap<StoryId, String>,
    ids: &[StoryId],
) -> Result<(), String> {
    let all = acceptance(stories);
    for id in ids {
        match all.get(id) {
            Some(Some(text)) => {
                covered.insert(id.clone(), hash(text));
            }
            Some(None) => {
                covered.remove(id);
            }
            None => return Err(format!("{id} is not in the stories")),
        }
    }
    covered.retain(|id, _| matches!(all.get(id), Some(Some(_))));
    Ok(())
}

/// The repository's root, from this crate's folder.
pub fn repo_root() -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    root.canonicalize().unwrap_or(root)
}

/// An area's user stories: its docs folder from the config, else
/// `docs/plugins/<area>`.
pub fn stories_path(area: &str) -> PathBuf {
    let root = repo_root();
    crate::areas::docs(&root, area)
        .unwrap_or_else(|| root.join(format!("docs/plugins/{area}")))
        .join("user-stories.md")
}

/// An area's `coverage.toml`, in its test-data folder.
pub fn coverage_path(area: &str) -> PathBuf {
    crate::areas::folder(&repo_root(), area).join("coverage.toml")
}

pub fn build_order_path() -> PathBuf {
    repo_root().join("docs/log/build-order.md")
}

#[cfg(test)]
mod tests {
    use super::*;

    const STORIES: &str = "# Stories\n\n## Part\n\n\
        ### GM-02. Two\n\nAs a user.\n\nAcceptance:\n\n- First line.\n- Second  line.\n\n\
        ### GM-10. Ten\n\nAcceptance:\n\n- Only line.\n\n\
        ### GM-25. Gone\n\nRemoved 2026-10-28. Merged into GM-02.\n\n## Next\n";

    fn id(text: &str) -> StoryId {
        StoryId::parse(text).unwrap()
    }

    #[test]
    fn ids_sort_by_number_and_print_padded() {
        let mut ids = [id("GM-10"), id("GM-2"), id("APP-3")];
        ids.sort();
        let shown: Vec<String> = ids.iter().map(ToString::to_string).collect();
        assert_eq!(shown, ["APP-03", "GM-02", "GM-10"]);
    }

    #[test]
    fn acceptance_reads_each_block_and_marks_removed_stories() {
        let all = acceptance(STORIES);
        assert_eq!(
            all[&id("GM-02")].as_deref(),
            Some("- First line\n- Second line")
        );
        assert_eq!(all[&id("GM-10")].as_deref(), Some("- Only line"));
        assert_eq!(all[&id("GM-25")], None);
    }

    #[test]
    fn spacing_and_a_final_period_do_not_make_a_story_stale() {
        let mut covered = BTreeMap::new();
        mark(STORIES, &mut covered, &[id("GM-02"), id("GM-10")]).unwrap();
        let respaced = STORIES.replace("- First line.", "-  First line");
        assert!(stale(&respaced, &covered, None).is_empty());
    }

    #[test]
    fn a_changed_word_or_a_new_story_is_stale() {
        let mut covered = BTreeMap::new();
        mark(STORIES, &mut covered, &[id("GM-02")]).unwrap();
        let changed = STORIES.replace("First line", "First rule");
        assert_eq!(stale(&changed, &covered, None), [id("GM-02"), id("GM-10")]);
        assert_eq!(
            stale(&changed, &covered, Some(&[id("GM-10")])),
            [id("GM-10")]
        );
    }

    #[test]
    fn marking_a_removed_story_drops_it() {
        let mut covered = BTreeMap::from([(id("GM-25"), "old".to_owned())]);
        mark(STORIES, &mut covered, &[id("GM-25")]).unwrap();
        assert!(!covered.contains_key(&id("GM-25")));
        assert!(mark(STORIES, &mut covered, &[id("GM-99")]).is_err());
    }

    #[test]
    fn chunks_read_the_stories_column() {
        let order = "| Chunk | Stories | Pieces | Libraries |\n| --- | --- | --- | --- |\n\
            | 1. Skeleton | none | x | None |\n\
            | 13. Gmail: setup | GM-06, GM-24 | x | None |\n\
            | 14b. Gmail: copy | GM-07, GM-10 | x | y |\n\
            | 38g. Test data | APP-01 to APP-03, GM-09 | x | None |\n";
        let ids = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(
            chunk_stories(order, &ids(&["13"])),
            [id("GM-06"), id("GM-24")]
        );
        assert_eq!(
            chunk_stories(order, &ids(&["14B"])),
            [id("GM-07"), id("GM-10")]
        );
        assert_eq!(chunk_stories(order, &ids(&["1"])), Vec::<StoryId>::new());
        assert_eq!(chunk_stories(order, &ids(&["14"])), Vec::<StoryId>::new());
        assert_eq!(
            chunk_stories(order, &ids(&["38g"])),
            [id("APP-01"), id("APP-02"), id("APP-03"), id("GM-09")]
        );
    }

    #[test]
    fn chunks_read_ch_ids_and_a_title_column() {
        let order = "| Chunk | Title | Stories | Area |\n| --- | --- | --- | --- |\n\
            | CH-89 | Legal fixes | DR-07, DR-11 | Downlink |\n\
            | CH-82 | Launch posts | none | App |\n";
        let ids = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let want = [id("DR-07"), id("DR-11")];
        assert_eq!(chunk_stories(order, &ids(&["CH-89"])), want);
        assert_eq!(chunk_stories(order, &ids(&["ch-89", "CH-82"])), want);
        assert_eq!(chunk_stories(order, &ids(&["89"])), want);
        assert_eq!(chunk_stories(order, &ids(&["CH-8"])), Vec::<StoryId>::new());
    }

    #[test]
    fn the_coverage_file_round_trips() {
        let covered = BTreeMap::from([(id("GM-06"), "abc".to_owned())]);
        let text = write_covered(freeorbit_uplink::ID, &covered);
        assert_eq!(read_covered(&text).unwrap(), covered);
    }

    #[test]
    fn every_committed_coverage_file_parses_and_names_real_stories() {
        for area in crate::areas::spec_areas(&repo_root()) {
            let Ok(text) = std::fs::read_to_string(coverage_path(&area)) else {
                continue;
            };
            let stories = std::fs::read_to_string(stories_path(&area)).unwrap();
            let all = acceptance(&stories);
            for id in read_covered(&text).unwrap().keys() {
                assert!(
                    matches!(all.get(id), Some(Some(_))),
                    "{area}: {id} is not a live story"
                );
            }
        }
    }
}
