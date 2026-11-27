//! What each plugin may use of the user's tool servers (APP-33). A plugin says
//! what it can use in plain words. The app finds a tool that fits, and the
//! user chooses Ask each time, Allow, or Off for each plugin.

use freeorbit_plugin_api::{ToolKind, ToolUse};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::ai::tool_server::ToolCall;
use crate::storage::plugins;
use crate::{Core, CoreError};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ToolPermission {
    #[default]
    Ask,
    Allow,
    Off,
}

impl ToolPermission {
    fn id(self) -> &'static str {
        match self {
            Self::Ask => "ask",
            Self::Allow => "allow",
            Self::Off => "off",
        }
    }

    fn parse(id: &str) -> Self {
        match id {
            "allow" => Self::Allow,
            "off" => Self::Off,
            _ => Self::Ask,
        }
    }
}

/// One tool on one server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ToolChoice {
    pub server: String,
    pub tool: String,
}

/// One line of "Tools it can use".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ToolUseState {
    pub id: String,
    pub label: String,
    pub sends: String,
    pub permission: ToolPermission,
    /// The tool it uses. None when none fits, or the user has to pick.
    pub chosen: Option<ToolChoice>,
    /// What the user can pick from.
    pub options: Vec<ToolChoice>,
    pub reach: ToolReach,
}

/// Why a line's tools are what they are, so a line says what really holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ToolReach {
    /// At least one server answered.
    Listed,
    /// No server was asked, as the assistant is off.
    AssistantOff,
    NoServers,
    /// Servers are saved, and none answered.
    NotAnswering,
}

/// Why a proposal called no tool, or read no page.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ToolGap {
    /// Nothing stood in the way.
    #[default]
    None,
    NotConnected,
    /// Servers are saved, and none answered.
    NotAnswering,
    NotAllowed,
    /// The search line is on, and more than one tool, or none by name, could
    /// be its tool, so the user picks one on the plugin's Catalog page.
    PickSearch,
    /// Reading is allowed, and searching is not, so there is nothing to read.
    NeedsSearch,
}

/// A step a proposal may run.
#[derive(Debug, Clone)]
pub(crate) struct PlannedTool {
    pub(crate) call: ToolCall,
    pub(crate) label: String,
    /// The user is asked first.
    pub(crate) ask: bool,
}

/// What a proposal will call.
#[derive(Debug, Clone, Default)]
pub(crate) struct ToolPlan {
    pub(crate) search: Option<PlannedTool>,
    pub(crate) read: Option<PlannedTool>,
    pub(crate) gap: ToolGap,
}

/// Words in a search tool's name that say it helps a search and does not
/// run one, as in `search_suggestions`.
const SEARCH_HELPERS: &[&str] = &["suggest", "autocomplete"];

/// True when a tool's name says it does this kind of work.
fn fits(kind: ToolKind, tool: &str) -> bool {
    let name = tool.to_lowercase();
    if kind == ToolKind::Search && SEARCH_HELPERS.iter().any(|word| name.contains(word)) {
        return false;
    }
    let words: &[&str] = match kind {
        ToolKind::Search => &["search"],
        ToolKind::ReadPage => &["fetch", "read", "scrape", "extract", "get_page"],
        // Claude's web tools run at Anthropic, never on a tool server.
        ToolKind::ClaudeWeb => &[],
    };
    words.iter().any(|word| name.contains(word))
}

/// The tools a line can use, and the one it uses. A name that fits comes
/// first. With none, or more than one, the user picks.
fn resolve(
    kind: ToolKind,
    saved: Option<ToolChoice>,
    listed: &[ToolChoice],
) -> (Option<ToolChoice>, Vec<ToolChoice>) {
    let fitting: Vec<ToolChoice> = listed
        .iter()
        .filter(|choice| fits(kind, &choice.tool))
        .cloned()
        .collect();
    let chosen =
        saved
            .filter(|choice| listed.contains(choice))
            .or_else(|| match fitting.as_slice() {
                [only] => Some(only.clone()),
                _ => None,
            });
    let options = if fitting.is_empty() {
        listed.to_vec()
    } else {
        fitting
    };
    (chosen, options)
}

/// The saved permission and choice for one plugin's tool line.
pub(crate) fn saved_use(
    db: &Connection,
    plugin_id: &str,
    use_id: &str,
) -> Result<(ToolPermission, Option<ToolChoice>), CoreError> {
    let Some((permission, server, tool)) = plugins::tool_use(db, plugin_id, use_id)? else {
        return Ok((ToolPermission::default(), None));
    };
    let choice = server
        .zip(tool)
        .map(|(server, tool)| ToolChoice { server, tool });
    Ok((ToolPermission::parse(&permission), choice))
}

/// Keep a line's choice. A declined line at install starts Off.
pub(crate) fn save_use(
    db: &Connection,
    plugin_id: &str,
    use_id: &str,
    permission: ToolPermission,
    choice: Option<&ToolChoice>,
) -> Result<(), CoreError> {
    plugins::save_tool_use(
        db,
        plugin_id,
        use_id,
        permission.id(),
        choice.map(|choice| (choice.server.as_str(), choice.tool.as_str())),
    )
}

/// The first line of this kind, as a step, when it may run.
/// A tool the user did not pick for this line asks first, even on Allow.
fn planned(uses: &[UseRow], kind: ToolKind) -> Option<PlannedTool> {
    let (line, state, saved) = uses.iter().find(|(line, ..)| line.kind == kind)?;
    if state.permission == ToolPermission::Off {
        return None;
    }
    let chosen = state.chosen.as_ref()?;
    Some(PlannedTool {
        call: ToolCall {
            address: chosen.server.clone(),
            tool: chosen.tool.clone(),
        },
        label: line.label.clone(),
        ask: state.permission == ToolPermission::Ask || saved.as_ref() != Some(chosen),
    })
}

/// The search line may run, and has tools to pick from, and none is picked.
fn search_unpicked(uses: &[UseRow]) -> bool {
    uses.iter()
        .find(|(line, ..)| line.kind == ToolKind::Search)
        .is_some_and(|(_, state, _)| {
            state.permission != ToolPermission::Off
                && state.chosen.is_none()
                && !state.options.is_empty()
        })
}

/// A line, what it shows, and the pick the user saved.
type UseRow = (ToolUse, ToolUseState, Option<ToolChoice>);

impl Core {
    fn uses_with_state(&self, plugin_id: &str) -> Result<Vec<UseRow>, CoreError> {
        let lines = self.plugin(plugin_id)?.manifest().tool_uses.clone();
        if lines.is_empty() {
            return Ok(Vec::new());
        }
        let servers = self.tool_servers()?;
        let reach = if !self.assistant_settings()?.on {
            ToolReach::AssistantOff
        } else if servers.is_empty() {
            ToolReach::NoServers
        } else if servers.iter().any(|server| server.answering) {
            ToolReach::Listed
        } else {
            ToolReach::NotAnswering
        };
        let listed: Vec<ToolChoice> = servers
            .into_iter()
            .flat_map(|server| {
                let address = server.address;
                server.tools.into_iter().map(move |tool| ToolChoice {
                    server: address.clone(),
                    tool,
                })
            })
            .collect();
        let db = self.app_db()?;
        lines
            .into_iter()
            .map(|line| {
                let (permission, saved) = saved_use(&db, plugin_id, &line.id)?;
                let (chosen, options) = resolve(line.kind, saved.clone(), &listed);
                let state = ToolUseState {
                    id: line.id.clone(),
                    label: line.label.clone(),
                    sends: line.sends.clone(),
                    permission,
                    chosen,
                    options,
                    reach,
                };
                Ok((line, state, saved))
            })
            .collect()
    }

    /// A plugin's lines, each with what it uses now (APP-33).
    pub fn tool_uses(&self, plugin_id: &str) -> Result<Vec<ToolUseState>, CoreError> {
        Ok(self
            .uses_with_state(plugin_id)?
            .into_iter()
            .map(|(_, state, _)| state)
            .collect())
    }

    /// Change one line. Each plugin has its own. With no choice given, it
    /// keeps the saved pick, or takes the tool the line uses now.
    pub fn set_tool_use(
        &self,
        plugin_id: &str,
        use_id: &str,
        permission: ToolPermission,
        choice: Option<ToolChoice>,
    ) -> Result<Vec<ToolUseState>, CoreError> {
        let uses = self.uses_with_state(plugin_id)?;
        let Some((_, state, saved)) = uses.iter().find(|(line, ..)| line.id == use_id) else {
            return Err(CoreError::Refused("This plugin has no such line.".into()));
        };
        let kept = choice
            .or_else(|| saved.clone())
            .or_else(|| state.chosen.clone());
        save_use(
            &*self.app_db()?,
            plugin_id,
            use_id,
            permission,
            kept.as_ref(),
        )?;
        self.tool_uses(plugin_id)
    }

    /// What a proposal for this plugin may call now.
    pub(crate) fn tool_plan(&self, plugin_id: &str) -> Result<ToolPlan, CoreError> {
        let uses = self.uses_with_state(plugin_id)?;
        let search = planned(&uses, ToolKind::Search);
        let read = planned(&uses, ToolKind::ReadPage);
        let gap = if search.is_some() {
            ToolGap::None
        } else if self.saved_tool_servers()?.is_empty() {
            ToolGap::NotConnected
        } else if uses
            .iter()
            .any(|(_, state, _)| state.reach == ToolReach::NotAnswering)
        {
            ToolGap::NotAnswering
        } else if search_unpicked(&uses) {
            ToolGap::PickSearch
        } else if read.is_some() {
            ToolGap::NeedsSearch
        } else {
            ToolGap::NotAllowed
        };
        Ok(ToolPlan { search, read, gap })
    }
}

/// Words in an address's label that say it is a picture, as in `Thumbnail:`
/// or `Image source:`.
const PICTURE_LABELS: &[&str] = &["thumbnail", "image", "img", "icon", "logo"];
/// Endings of a picture or a video, which hold no steps to read.
const MEDIA_ENDINGS: &[&str] = &[
    ".png", ".jpg", ".jpeg", ".gif", ".webp", ".avif", ".svg", ".ico", ".bmp", ".mp4", ".webm",
    ".mov", ".m4v",
];
/// Video sites, whose pages hold a player and no steps.
const VIDEO_HOSTS: &[&str] = &["youtube.com", "youtu.be", "vimeo.com"];

/// The distinct https addresses in a search's text that may be pages to read,
/// in order and as written. A word stops at anything an address cannot hold. A
/// picture or a video is passed over, so it does not take a read.
pub(crate) fn page_addresses(text: &str) -> Vec<String> {
    let text = text.replace("\\/", "/");
    let mut found: Vec<String> = Vec::new();
    for line in text.lines() {
        let mut before: Vec<&str> = Vec::new();
        for word in line.split(|c: char| c.is_whitespace() || "\"'<>()[]{}`|\\".contains(c)) {
            if word.is_empty() {
                continue;
            }
            let Some(at) = word.to_ascii_lowercase().find("https://") else {
                before.push(word);
                continue;
            };
            let address = word[at..].trim_end_matches(['.', ',', ';', ':', '!', '?']);
            let picture = label_of(&before)
                .split(|c: char| !c.is_ascii_alphanumeric())
                .any(|part| PICTURE_LABELS.contains(&part));
            let usable = reqwest::Url::parse(address).is_ok_and(|url| !is_media(&url));
            if usable && !picture && !found.iter().any(|seen| seen == address) {
                found.push(address.to_owned());
            }
            before.clear();
        }
    }
    found
}

/// The label right before an address, in lower case: the words that end in
/// the last colon, back to the comma or stop before them, as `Image source:`
/// or `"img_src":`. Words with no colon after them are text, not a label.
fn label_of(before: &[&str]) -> String {
    let Some(colon) = before.iter().rposition(|word| word.ends_with(':')) else {
        return String::new();
    };
    let start = before[..colon]
        .iter()
        .rposition(|word| word.ends_with([',', '.', ';', ':']))
        .map_or(0, |at| at + 1);
    before[start..=colon].join(" ").to_lowercase()
}

/// True for an address with no host, or one that holds a picture or a video.
fn is_media(url: &reqwest::Url) -> bool {
    let Some(host) = url.host_str() else {
        return true;
    };
    let host = host.to_lowercase();
    let path = url.path().to_lowercase();
    MEDIA_ENDINGS.iter().any(|ending| path.ends_with(ending))
        || VIDEO_HOSTS
            .iter()
            .any(|video| host == *video || host.ends_with(&format!(".{video}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choice(tool: &str) -> ToolChoice {
        ToolChoice {
            server: "http://127.0.0.1:1/mcp".to_owned(),
            tool: tool.to_owned(),
        }
    }

    #[test]
    fn one_tool_that_fits_is_used_and_two_wait_for_the_user() {
        let listed = [choice("web_search"), choice("fetch_page"), choice("other")];
        let (chosen, _) = resolve(ToolKind::Search, None, &listed);
        assert_eq!(chosen, Some(choice("web_search")));
        let two = [choice("web_search"), choice("news_search")];
        let (chosen, options) = resolve(ToolKind::Search, None, &two);
        assert_eq!(chosen, None);
        assert_eq!(options.len(), 2);
    }

    #[test]
    fn a_tool_that_suggests_searches_is_not_a_search() {
        let listed = [
            choice("searxng_web_search"),
            choice("searxng_search_suggestions"),
            choice("search_autocomplete"),
            choice("web_url_read"),
        ];
        let (chosen, options) = resolve(ToolKind::Search, None, &listed);
        assert_eq!(chosen, Some(choice("searxng_web_search")));
        assert_eq!(options, [choice("searxng_web_search")]);
    }

    fn search_row(permission: ToolPermission, listed: &[ToolChoice]) -> UseRow {
        let line = ToolUse {
            id: "search".to_owned(),
            kind: ToolKind::Search,
            label: "Search the web".to_owned(),
            sends: String::new(),
        };
        let (chosen, options) = resolve(ToolKind::Search, None, listed);
        let state = ToolUseState {
            id: line.id.clone(),
            label: line.label.clone(),
            sends: line.sends.clone(),
            permission,
            chosen,
            options,
            reach: ToolReach::Listed,
        };
        (line, state, None)
    }

    #[test]
    fn a_search_line_with_tools_and_no_pick_asks_for_one_unless_off() {
        let two = [choice("web_search"), choice("news_search")];
        assert!(search_unpicked(&[search_row(ToolPermission::Ask, &two)]));
        assert!(!search_unpicked(&[search_row(ToolPermission::Off, &two)]));
        let one = &two[..1];
        assert!(!search_unpicked(&[search_row(ToolPermission::Ask, one)]));
        assert!(!search_unpicked(&[search_row(ToolPermission::Ask, &[])]));
    }

    #[test]
    fn a_pick_stays_while_its_server_offers_it() {
        let listed = [choice("web_search"), choice("news_search")];
        let (chosen, _) = resolve(ToolKind::Search, Some(choice("news_search")), &listed);
        assert_eq!(chosen, Some(choice("news_search")));
        let (chosen, _) = resolve(ToolKind::Search, Some(choice("gone")), &listed[..1]);
        assert_eq!(chosen, Some(choice("web_search")));
    }

    #[test]
    fn with_no_name_that_fits_every_tool_is_offered_and_none_used() {
        let listed = [choice("lookup")];
        let (chosen, options) = resolve(ToolKind::ReadPage, None, &listed);
        assert_eq!(chosen, None);
        assert_eq!(options, listed);
    }

    #[test]
    fn addresses_are_kept_once_and_as_written() {
        let text = "see https://a.test/x. and HTTPS://B.test/y, http://c.test mailto:a@b.test \
                    https://a.test/x {\"url\":\"https:\\/\\/d.test\\/z\"}";
        assert_eq!(
            page_addresses(text),
            ["https://a.test/x", "HTTPS://B.test/y", "https://d.test/z"]
        );
    }

    /// The mcp-search-reply input classes of Uplink's test data (GM-29):
    /// the pages a search reply offers to read, in result order. The
    /// proposal reads the first of them up to the plugin's limit, 3.
    #[test]
    fn each_search_reply_class_offers_its_pages_in_order() {
        let results = |n: usize| -> String {
            (1..=n)
                .map(|i| format!("Result {i}. https://help.clinic.test/r{i}\n"))
                .collect()
        };
        let first = |n: usize| -> Vec<String> {
            (1..=n)
                .map(|i| format!("https://help.clinic.test/r{i}"))
                .collect()
        };
        let rows = [
            ("Three or more https results", results(3), first(3)),
            ("Three or more https results", results(4), first(3)),
            ("Three or more https results", results(7), first(3)),
            (
                "Non-https results",
                "http://help.clinic.test/a ftp://help.clinic.test/b https://help.clinic.test/r1 \
                 ftp://help.clinic.test/c https://help.clinic.test/r2"
                    .to_owned(),
                first(2),
            ),
        ];
        for (class, text, read) in rows {
            let mut pages = page_addresses(&text);
            pages.truncate(3);
            assert_eq!(pages, read, "{class}");
        }
    }

    #[test]
    fn pictures_and_videos_are_not_pages_to_read() {
        // The shape mcp-searxng gives, and a JSON reply with a picture field.
        let text = "Title: Change your email\n\
                    URL: https://help.a.test/email\n\
                    Thumbnail: https://imgs.search.b.test/aHR0cHM6Ly93\n\
                    Image source: https://f.test/full\n\
                    URL: https://www.youtube.com/watch?v=x\n\
                    URL: https://m.youtube.com/watch?v=y\n\
                    URL: https://c.test/shot.PNG\n\
                    {\"img_src\": \"https://d.test/p\", \"url\": \"https://e.test/help\"}\n\
                    URL: https://notyoutube.com/help";
        assert_eq!(
            page_addresses(text),
            [
                "https://help.a.test/email",
                "https://e.test/help",
                "https://notyoutube.com/help"
            ]
        );
    }

    #[test]
    fn a_picture_word_in_a_title_does_not_hide_its_page() {
        let text = "{\"title\":\"Change profile image\",\"url\":\"https://a.test/p\"}\n\
                    Logout help: https://b.test/out\n\
                    Description: a logo and https://c.test/text";
        assert_eq!(
            page_addresses(text),
            [
                "https://a.test/p",
                "https://b.test/out",
                "https://c.test/text"
            ]
        );
    }
}
