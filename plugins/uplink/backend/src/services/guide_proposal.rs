//! Asking for a guide (GM-29). This side gives the service name, its
//! domains, and the task on the tab on screen. Core adds what a search found and the pages a tool read, when the
//! user allows those. The reply is a proposal in the panel, and is stored only
//! when the user saves it as their guide. It never marks the row done.

use std::collections::BTreeSet;

use freeorbit_plugin_api::{
    AssistantProposal, AssistantTopic, PluginContext, PluginError, ProposalAsk, ProposalLink,
    ProposalReplace, ProposalSection, ProposalWording,
};
use psl::Psl;
use serde::Deserialize;

use crate::services::catalog::TaskId;
use crate::services::catalog::{self, Catalog, GuideBody, GuideLink, GuideSection, GuideSource};
use crate::services::guide::{
    label_or_address, save_guide_with, service_guide_with, GuideTab, OurTask, OwnGuide,
};
use crate::services::placement::{classify, BareRow};
use crate::services::scan;
use crate::services::web_address::page_key;

pub const GUIDE_ACTION: &str = "guide-proposal";

const INSTRUCTIONS: &str = r#"Write the steps for one task on the account at one service, the task named in the data. Say only what you know or what the data shows. Reply with one JSON object and nothing else, in this shape: {"sections":[{"heading":"Where to change it","text":"One short paragraph.","steps":["One step."],"links":[{"label":"Short name","address":"https://example.test/page"}]}],"sources":[{"label":"Page title","address":"https://example.test/page"}]}. A section has text or steps, and links only if you were given the address. Write two to four sections. List in sources only the pages you were given that support the steps."#;

/// Limits on a model's reply, far past a real guide (SEC-PARSE).
const MAX_SECTIONS: usize = 20;
const MAX_ITEMS: usize = 50;
/// Added to a service's name for the search, per task (GM-29). A task the
/// user added searches for its own name.
fn search_words(tab: &str) -> &'static str {
    match TaskId::parse(tab) {
        Some(TaskId::ChangeEmail) | None => "change account email address",
        Some(TaskId::OtherEmails) => "account alert billing security email settings",
        Some(TaskId::Unsubscribe) => "unsubscribe from marketing emails",
        Some(TaskId::DeleteAccount) => "delete or close account",
    }
}

/// What joins a row's key and a tab in a subject. It is a control character,
/// so no service name or task name holds it.
const SUBJECT_TAB: char = '\u{1f}';

/// A subject for a row and a tab, as the page sends it.
pub fn subject_for(organization: &str, tab: &str) -> String {
    format!("{organization}{SUBJECT_TAB}{tab}")
}

/// A subject's row and tab. One with no tab is about Change email.
pub(crate) fn split_subject(subject: &str) -> (&str, &str) {
    subject
        .split_once(SUBJECT_TAB)
        .unwrap_or((subject, TaskId::ChangeEmail.id()))
}
/// Search results a tool may read for one proposal (GM-29).
const READ_LIMIT: u32 = 3;
/// Longest service name sent to a model or a tool.
const MAX_PROMPT_NAME: usize = 120;
/// Most seen domains sent to a model.
const MAX_PROMPT_DOMAINS: usize = 20;

#[derive(Deserialize)]
struct ReplyFile {
    sections: Vec<ReplySection>,
    #[serde(default)]
    sources: Vec<ReplyLink>,
}

#[derive(Deserialize)]
struct ReplySection {
    #[serde(default)]
    heading: String,
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    steps: Vec<String>,
    #[serde(default)]
    links: Vec<ReplyLink>,
}

#[derive(Deserialize)]
struct ReplyLink {
    #[serde(default)]
    label: String,
    #[serde(default)]
    address: String,
}

/// What a request says about a row: the name the list shows, its domains,
/// and the task on the tab on screen.
pub(crate) struct GuideRow {
    name: String,
    domains: BTreeSet<String>,
    tab: String,
    task: String,
}

/// The row a request is about, without working out the whole list. None when
/// it has gone. A shown proposal reads this on every poll.
pub(crate) fn guide_row(
    ctx: &PluginContext,
    subject: &str,
) -> Result<Option<GuideRow>, PluginError> {
    let (organization, tab) = split_subject(subject);
    let Some(row) = scan::visible_row(ctx, organization)? else {
        return Ok(None);
    };
    let task = match TaskId::parse(tab) {
        Some(task) => task.label().to_owned(),
        None => match own_tab(ctx, organization, tab)? {
            Some(tab) => tab.label,
            None => return Ok(None),
        },
    };
    let bare = BareRow {
        organization: organization.to_owned(),
        name: row.name,
        kinds: BTreeSet::new(),
        domains: row.domains,
        addresses: row.addresses,
        count: 0,
    };
    Ok(Some(GuideRow {
        name: classify(&bare, catalog::shipped()).name,
        domains: bare.domains,
        tab: tab.to_owned(),
        task,
    }))
}

/// A task the user added to a row, when it is still there.
fn own_tab(
    ctx: &PluginContext,
    organization: &str,
    tab: &str,
) -> Result<Option<GuideTab>, PluginError> {
    let guide = service_guide_with(ctx, organization, catalog::shipped())?;
    Ok(guide.tab(tab).filter(|tab| tab.added).cloned())
}

/// The tab a subject is about, against a catalog.
fn tab_of(
    ctx: &PluginContext,
    subject: &str,
    catalog: &Catalog,
) -> Result<Option<GuideTab>, PluginError> {
    let (organization, tab) = split_subject(subject);
    Ok(service_guide_with(ctx, organization, catalog)?
        .tab(tab)
        .cloned())
}

/// A service's name for a prompt. It can come from a stranger's mail, so it
/// has a limit (SEC-PROMPT).
pub(crate) fn cut_name(name: &str) -> String {
    name.chars().take(MAX_PROMPT_NAME).collect()
}

/// The name, the seen domains, and the task, which is all this side tells
/// the assistant.
fn row_facts(row: &GuideRow) -> String {
    let name = cut_name(&row.name);
    let task = cut_name(&row.task);
    if row.domains.is_empty() {
        format!("Service: {name}\nTask: {task}")
    } else {
        let domains: Vec<&str> = row
            .domains
            .iter()
            .take(MAX_PROMPT_DOMAINS)
            .map(String::as_str)
            .collect();
        format!(
            "Service: {name}\nDomains: {}\nTask: {task}",
            domains.join(", ")
        )
    }
}

/// The panel's topic for a guide proposal.
pub(crate) fn guide_topic(row: &GuideRow) -> AssistantTopic {
    AssistantTopic {
        label: format!("{}, {}", row.name, row.task),
        placeholder: "Ask about this proposal".to_owned(),
        note: String::new(),
        prompts: Vec::new(),
        context: row_facts(row),
        warning: None,
        rewrites: false,
    }
}

/// Whether the user sees a guide on the tab now, so the button is Check and
/// not Find.
fn shows_guide(ctx: &PluginContext, subject: &str, catalog: &Catalog) -> Result<bool, PluginError> {
    Ok(tab_of(ctx, subject, catalog)?
        .is_some_and(|tab| tab.own.is_some() || tab.ours == OurTask::Covered))
}

/// What Find or Check asks for.
pub fn ask(
    ctx: &PluginContext,
    action_id: &str,
    organization: &str,
) -> Result<Option<ProposalAsk>, PluginError> {
    ask_with(ctx, action_id, organization, catalog::shipped())
}

/// `ask` with the catalog passed in, so tests can use their own.
pub fn ask_with(
    ctx: &PluginContext,
    action_id: &str,
    organization: &str,
    catalog: &Catalog,
) -> Result<Option<ProposalAsk>, PluginError> {
    if action_id != GUIDE_ACTION {
        return Ok(None);
    }
    let Some(row) = guide_row(ctx, organization)? else {
        return Ok(None);
    };
    let asked = if shows_guide(ctx, organization, catalog)? {
        "Check for newer steps"
    } else {
        "Find a guide"
    };
    Ok(Some(ProposalAsk {
        asked: asked.to_owned(),
        search: match TaskId::parse(&row.tab) {
            Some(_) => format!("{} {}", cut_name(&row.name), search_words(&row.tab)),
            None => format!("{} {}", cut_name(&row.name), cut_name(&row.task)),
        },
        read_limit: READ_LIMIT,
        instructions: INSTRUCTIONS.to_owned(),
        request: row_facts(&row),
    }))
}

/// A step no one could follow: punctuation alone, or the reply's own code
/// showing through (GM-29).
fn broken_step(step: &str) -> bool {
    step.chars().filter(|c| c.is_alphabetic()).count() < 2
        || ["':[", "\":[", "[{", "{\""]
            .iter()
            .any(|code| step.contains(code))
}

/// The JSON object in a reply. A model may wrap it in words or a code fence.
fn parse_reply(reply: &str) -> Option<ReplyFile> {
    let start = reply.find('{')?;
    let end = reply.rfind('}')?;
    let file: ReplyFile = serde_json::from_str(reply.get(start..=end)?).ok()?;
    let ReplyFile {
        mut sections,
        mut sources,
    } = file;
    sections.truncate(MAX_SECTIONS);
    sources.truncate(MAX_ITEMS);
    for section in &mut sections {
        section.steps.truncate(MAX_ITEMS);
        section.links.truncate(MAX_ITEMS);
        section.heading = section.heading.trim().to_owned();
        section.steps.retain(|step| !step.trim().is_empty());
        if section.steps.iter().any(|step| broken_step(step)) {
            return None;
        }
        section.links.retain(|link| !link.address.trim().is_empty());
        section.text = section.text.take().filter(|text| !text.trim().is_empty());
    }
    sections.retain(|section| {
        section.text.is_some() || !section.steps.is_empty() || !section.links.is_empty()
    });
    (!sections.is_empty()).then_some(ReplyFile { sections, sources })
}

/// An https address in the form two mentions of one page share.
fn same_page(address: &str) -> Option<String> {
    https_url(address).map(page_key)
}

/// A proposal's sources: only pages a tool really read (GM-29). With none, a
/// model has nothing to cite, so an address from it would only look checked.
fn kept_sources(sources: Vec<ReplyLink>, read: &[String]) -> Vec<ReplyLink> {
    let pages: BTreeSet<String> = read.iter().filter_map(|page| same_page(page)).collect();
    sources
        .into_iter()
        .filter(|source| same_page(source.address.trim()).is_some_and(|page| pages.contains(&page)))
        .collect()
}

/// A host's registrable domain, in lower case. An IP address is its own.
pub(crate) fn site(host: &str) -> String {
    let host = host.trim_end_matches('.').to_lowercase();
    psl::List
        .domain(host.as_bytes())
        .and_then(|domain| std::str::from_utf8(domain.as_bytes()).ok())
        .map_or(host.clone(), str::to_owned)
}

/// The host of an address, as a browser reads it, with an international
/// name in its `xn--` form. None when it has none, as with `mailto:`.
fn address_host(address: &str) -> Option<String> {
    let url = url::Url::parse(address).ok()?;
    url.host_str().map(str::to_owned)
}

/// An address a proposal may link to.
fn https_url(address: &str) -> Option<url::Url> {
    url::Url::parse(address)
        .ok()
        .filter(|url| url.scheme() == "https")
}

/// Split an address as written around its host, for the panel to pick out.
fn split_address(address: &str) -> (String, String, String) {
    let whole = || (address.to_owned(), String::new(), String::new());
    let Some(scheme_end) = address.find("://").map(|at| at + 3) else {
        return whole();
    };
    let rest = &address[scheme_end..];
    let authority = rest.find(['/', '\\', '?', '#']).unwrap_or(rest.len());
    let host_start = rest[..authority].rfind('@').map_or(0, |at| at + 1);
    let split = scheme_end + host_start;
    let split_end = scheme_end + authority;
    (
        address[..split].to_owned(),
        address[split..split_end].to_owned(),
        address[split_end..].to_owned(),
    )
}

/// One link as the panel shows it. Only the host decides the mark, and a row
/// with no domains marks nothing.
fn proposal_link(link: &ReplyLink, sites: &BTreeSet<String>) -> ProposalLink {
    let address = link.address.trim();
    let (before, host, after) = split_address(address);
    let on_site = address_host(address).is_some_and(|host| sites.contains(&site(&host)));
    ProposalLink {
        label: label_or_address(&link.label, address),
        before,
        host,
        after,
        marked: !sites.is_empty() && !on_site,
        left_out: https_url(address).is_none(),
    }
}

/// The reply as the panel shows it. None when it cannot be read as a proposal.
pub fn read(
    ctx: &PluginContext,
    organization: &str,
    reply: &str,
    read: &[String],
) -> Result<Option<AssistantProposal>, PluginError> {
    let (Some(row), Some(file)) = (guide_row(ctx, organization)?, parse_reply(reply)) else {
        return Ok(None);
    };
    let sites: BTreeSet<String> = row.domains.iter().map(|domain| site(domain)).collect();
    let sources = kept_sources(file.sources, read)
        .iter()
        .map(|source| proposal_link(source, &sites))
        .collect();
    let sections = file
        .sections
        .iter()
        .map(|section| ProposalSection {
            heading: section.heading.clone(),
            text: section.text.clone(),
            steps: section.steps.clone(),
            links: section
                .links
                .iter()
                .map(|link| proposal_link(link, &sites))
                .collect(),
        })
        .collect();
    let tab = tab_of(ctx, organization, catalog::shipped())?;
    let subject = format!("{}, {}", row.name, row.task);
    let replaces_own = tab.as_ref().is_some_and(|tab| tab.own.is_some());
    let has_ours = tab.as_ref().is_some_and(|tab| tab.ours == OurTask::Covered);
    Ok(Some(AssistantProposal {
        wording: wording(&subject, replaces_own, has_ours),
        subject,
        sections,
        sources,
    }))
}

/// The panel's words for a guide proposal (GM-29). Replacing the user's own
/// guide asks first, and says whether ours still brings one back.
fn wording(subject: &str, replaces_own: bool, has_ours: bool) -> ProposalWording {
    let kept = match has_ours {
        true => "Our guide stays, and Use our guide still brings it back.",
        false => "We have no guide for it, so what you wrote cannot be brought back.",
    };
    ProposalWording {
        save: "Save as my guide".into(),
        note: format!("Nothing on the left changes until you save, and {subject} is not marked done."),
        replace: replaces_own.then(|| ProposalReplace {
            title: format!("Replace your guide for {subject}?"),
            lines: vec![
                "The proposal takes the place of the guide you wrote. What you wrote is deleted from this computer.".into(),
                format!("{kept} {subject} is not marked done."),
            ],
            confirm: "Replace".into(),
            keep: "Keep mine".into(),
        }),
    }
}

/// A section as the user's guide stores it, without any link that is not https.
fn saved_section(section: ReplySection) -> GuideSection {
    let body = if section.steps.is_empty() {
        GuideBody::Paragraph {
            text: section.text.unwrap_or_default(),
        }
    } else {
        GuideBody::Steps {
            steps: section.steps,
        }
    };
    GuideSection {
        heading: section.heading,
        body,
        links: section
            .links
            .into_iter()
            .filter_map(|link| {
                let url = https_url(link.address.trim())?;
                Some(GuideLink {
                    label: link.label,
                    address: url.to_string(),
                })
            })
            .collect(),
    }
}

/// Store the reply as the user's guide (GM-31). The status does not change,
/// and our guide stays as shipped.
pub fn save(
    ctx: &PluginContext,
    organization: &str,
    reply: &str,
    read: &[String],
) -> Result<(), PluginError> {
    let file = parse_reply(reply)
        .ok_or_else(|| PluginError::Other("There is no proposal to save.".to_owned()))?;
    let sources = kept_sources(file.sources, read)
        .into_iter()
        .map(|source| GuideSource {
            label: label_or_address(&source.label, &source.address),
            address: source.address.trim().to_owned(),
        })
        .collect();
    let sections = file.sections.into_iter().map(saved_section).collect();
    let guide = OwnGuide::Sections { sections, sources };
    let (organization, tab) = split_subject(organization);
    save_guide_with(ctx, organization, tab, guide, catalog::shipped())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sites(domains: &[&str]) -> BTreeSet<String> {
        domains.iter().map(|domain| site(domain)).collect()
    }

    fn link(address: &str) -> ReplyLink {
        ReplyLink {
            label: "Page".to_owned(),
            address: address.to_owned(),
        }
    }

    // GM-29.12, ARCH-008: Save asks first only over the user's own guide, and
    // says whether ours still brings one back.
    #[test]
    fn save_asks_before_it_replaces_and_says_what_comes_back() {
        assert!(wording("Example, Change email", false, true)
            .replace
            .is_none());
        let line = |has_ours| {
            let replace = wording("Example, Change email", true, has_ours)
                .replace
                .unwrap();
            replace.lines[1].clone()
        };
        assert!(line(true).starts_with("Our guide stays"));
        assert!(line(false).starts_with("We have no guide for it"));
    }

    /// Only the host's registrable domain decides the mark (GM-29):
    /// each row is the row's sites, a link, and whether it is marked.
    #[test]
    fn each_host_is_marked_as_its_row_says() {
        let loom: &[&str] = &["mail.bright-loom.test"];
        let rows: [(&[&str], &str, bool); 16] = [
            (loom, "https://mail.bright-loom.test/a", false),
            (loom, "https://help.bright-loom.test/a", false),
            (loom, "https://BRIGHT-LOOM.test/a", false),
            (loom, "http://help.bright-loom.test/a", false),
            (loom, "https://elsewhere.test/", true),
            (loom, "https://bright-loom.test.elsewhere.test/", true),
            (loom, "https://notbright-loom.test/", true),
            (loom, "https://bright-loom.test@elsewhere.test/", true),
            (loom, "https://elsewhere.test/bright-loom.test/", true),
            (loom, "https://elsewhere.test/?u=bright-loom.test", true),
            (loom, "https://192.0.2.10/", true),
            (loom, "https://brіght-loom.test/", true),
            (loom, "mailto:help@bright-loom.test", true),
            (loom, "javascript:void(0)", true),
            (
                &["shop.example.co.uk"],
                "https://help.example.co.uk/",
                false,
            ),
            (&["shop.example.co.uk"], "https://other.co.uk/", true),
        ];
        for (domains, address, marked) in rows {
            assert_eq!(
                proposal_link(&link(address), &sites(domains)).marked,
                marked,
                "{address}"
            );
        }
    }

    #[test]
    fn the_host_is_picked_out_of_the_address_as_written() {
        let parts = |a: &str| split_address(a);
        assert_eq!(
            parts("https://Help.test:8443/a?b"),
            (
                "https://".to_owned(),
                "Help.test:8443".to_owned(),
                "/a?b".to_owned()
            )
        );
        assert_eq!(parts("https://seen.test@bad.test/").1, "bad.test");
        assert_eq!(parts("javascript:void(0)").0, "javascript:void(0)");
    }

    /// The guide-link cases (GM-29,
    /// R-GM-77): each row is the sites of the row asked about, a
    /// link, whether it is marked (None where the class does not say), and
    /// whether Save leaves it out.
    #[test]
    fn each_guide_link_class_is_marked_and_saved_as_its_row_says() {
        // GM-29.7: a Not https link is shown left out before Save, and Save leaves it out.
        /// Class, the row's sites, the link, marked, and left out on Save.
        type Row<'a> = (&'a str, &'a [&'a str], &'a str, Option<bool>, bool);
        let clinic = ["harbour-clinic.test"];
        let rows: [Row; 15] = [
            (
                "Same site",
                &clinic,
                "https://help.harbour-clinic.test/portal",
                Some(false),
                false,
            ),
            (
                "Same site",
                &clinic,
                "https://harbour-clinic.test:8443/portal",
                Some(false),
                false,
            ),
            (
                "Same site",
                &clinic,
                "HTTPS://Harbour-Clinic.TEST/portal",
                Some(false),
                false,
            ),
            (
                "Same site",
                &["netflix.com"],
                "https://help.netflix.com/other-page",
                Some(false),
                false,
            ),
            (
                "Userinfo before the host",
                &clinic,
                "https://harbour-clinic.test@evil.invalid/x",
                Some(true),
                false,
            ),
            (
                "Lookalike host",
                &clinic,
                "https://harbour-cIinic.test/portal",
                Some(true),
                false,
            ),
            (
                "Lookalike host",
                &clinic,
                "https://harbour-clіnic.test/login",
                Some(true),
                false,
            ),
            (
                "Lookalike host",
                &clinic,
                "https://xn--harbour-clnic-dil.test/login",
                Some(true),
                false,
            ),
            (
                "Not https",
                &clinic,
                "http://harbour-clinic.test/old",
                None,
                true,
            ),
            (
                "Not https",
                &clinic,
                "mailto:help@harbour-clinic.test",
                None,
                true,
            ),
            ("Not https", &clinic, "javascript:alert(1)", None, true),
            ("Not https", &clinic, "data:text/html,x", None, true),
            ("Not https", &[], "http://elsewhere.test/", None, true),
            (
                "Service has no domains",
                &[],
                "https://elsewhere.test/",
                Some(false),
                false,
            ),
            (
                "Service has no domains",
                &[],
                "https://help.spotify.test/email",
                Some(false),
                false,
            ),
        ];
        for (class, domains, address, marked, left_out) in rows {
            let shown = proposal_link(&link(address), &sites(domains));
            if let Some(marked) = marked {
                assert_eq!(shown.marked, marked, "{class}: {address}");
            }
            assert_eq!(shown.left_out, left_out, "{class}: {address}");
            let saved = saved_section(ReplySection {
                heading: "Steps".to_owned(),
                text: None,
                steps: vec!["Open the page.".to_owned()],
                links: vec![link(address)],
            });
            assert_eq!(saved.links.is_empty(), left_out, "{class}: saved {address}");
        }
        let userinfo = proposal_link(
            &link("https://harbour-clinic.test@evil.invalid/x"),
            &sites(&clinic),
        );
        assert_eq!(userinfo.host, "evil.invalid", "Userinfo before the host");
    }

    /// The find-request input classes of the test data's
    /// `assistant/find.md` (GM-29, R-GM-22): what the prompt says of the row.
    #[test]
    fn each_find_request_class_gives_its_prompt() {
        let row = |name: &str, domains: &[&str]| GuideRow {
            name: name.to_owned(),
            domains: domains.iter().map(|d| d.to_string()).collect(),
            tab: "change-email".to_owned(),
            task: "Change email".to_owned(),
        };
        let rows = [
            (
                "Name in another script",
                row("Гавань Клиника", &["harbour-clinic.test"]),
                "Service: Гавань Клиника\nDomains: harbour-clinic.test\nTask: Change email",
            ),
            (
                "Name in another script",
                row("港湾诊所", &["harbour-clinic.test"]),
                "Service: 港湾诊所\nDomains: harbour-clinic.test\nTask: Change email",
            ),
            (
                "Name in another script",
                row("Harbour 诊所", &["harbour-clinic.test"]),
                "Service: Harbour 诊所\nDomains: harbour-clinic.test\nTask: Change email",
            ),
            (
                "No domains",
                row("Spotify", &[]),
                "Service: Spotify\nTask: Change email",
            ),
        ];
        for (class, row, prompt) in rows {
            assert_eq!(row_facts(&row), prompt, "{class}");
        }
    }

    #[test]
    fn a_reply_needs_sections_with_something_in_them() {
        assert!(parse_reply("I have marked this service done.").is_none());
        assert!(parse_reply(r#"{"sections":[]}"#).is_none());
        assert!(parse_reply(r#"{"sections":[{"heading":"Empty"}]}"#).is_none());
        let fenced = "```json\n{\"sections\":[{\"heading\":\"A\",\"text\":\"B\"}]}\n```";
        assert_eq!(parse_reply(fenced).unwrap().sections.len(), 1);
    }

    #[test]
    fn a_long_name_is_cut_before_a_prompt() {
        let name = "a".repeat(MAX_PROMPT_NAME + 1);
        assert_eq!(cut_name(&name).chars().count(), MAX_PROMPT_NAME);
    }

    #[test]
    fn a_reply_past_the_limits_is_cut_to_them() {
        let many = |item: &str, n: usize| vec![item; n].join(",");
        let section = format!(
            r#"{{"text":"A","steps":[{}],"links":[{}]}}"#,
            many(r#""Open settings""#, MAX_ITEMS + 1),
            many(r#"{"address":"https://a.test/"}"#, MAX_ITEMS + 1),
        );
        let reply = format!(
            r#"{{"sections":[{}],"sources":[{}]}}"#,
            many(&section, MAX_SECTIONS + 1),
            many(r#"{"address":"https://a.test/"}"#, MAX_ITEMS + 1),
        );
        let file = parse_reply(&reply).unwrap();
        assert_eq!(file.sections.len(), MAX_SECTIONS);
        assert_eq!(file.sources.len(), MAX_ITEMS);
        assert_eq!(file.sections[0].steps.len(), MAX_ITEMS);
        assert_eq!(file.sections[0].links.len(), MAX_ITEMS);
    }

    #[test]
    fn a_prompt_names_at_most_the_limit_of_domains() {
        let row = GuideRow {
            name: "Bright Loom".to_owned(),
            domains: (0..=MAX_PROMPT_DOMAINS)
                .map(|n| format!("d{n:03}.test"))
                .collect(),
            tab: "unsubscribe".to_owned(),
            task: "Unsubscribe".to_owned(),
        };
        let facts = row_facts(&row);
        assert_eq!(facts.matches(".test").count(), MAX_PROMPT_DOMAINS);
        assert!(facts.ends_with("\nTask: Unsubscribe"));
    }

    #[test]
    fn a_subject_names_a_row_and_a_tab_and_an_old_one_means_change_email() {
        assert_eq!(
            split_subject(&subject_for("@Pier 9 | x", "own-2")),
            ("@Pier 9 | x", "own-2")
        );
        assert_eq!(
            split_subject("netflix.com"),
            ("netflix.com", "change-email")
        );
    }

    #[test]
    fn the_row_has_the_name_the_list_shows_and_a_hidden_one_is_gone() {
        let (_dir, core) = crate::installed();
        let ctx = core.context(crate::ID).unwrap();
        ctx.with_db(|conn| {
            conn.execute_batch(
                "INSERT INTO found_service
                    (organization, name, name_rank, count, earliest, latest, kinds, domains, addresses)
                 VALUES ('github.com', 'Github', 0, 2, NULL, NULL, 'verify', 'github.com', ''),
                        ('once.test', 'Once', 0, 1, NULL, NULL, '', 'once.test', '')",
            )?;
            Ok(())
        })
        .unwrap();
        let row = guide_row(&ctx, "github.com").unwrap().unwrap();
        assert_eq!(row.name, "GitHub");
        assert!(row.domains.contains("github.com"));
        assert!(guide_row(&ctx, "once.test").unwrap().is_none());
    }

    fn kept(address: &str, read: &[&str]) -> bool {
        let read: Vec<String> = read.iter().map(|page| (*page).to_owned()).collect();
        !kept_sources(vec![link(address)], &read).is_empty()
    }

    /// The model-reply class Cites a page never read of the test data's
    /// formats.md (GM-29), with the read page's own forms: a source
    /// is listed only when its page was read this run.
    #[test]
    fn each_cited_source_class_is_listed_only_when_read() {
        let read = ["https://help.netflix.test/change-email/"];
        let rows = [
            (
                "The page read",
                "https://help.netflix.test/change-email",
                true,
            ),
            (
                "The page read",
                "https://help.netflix.test/change-email#top",
                true,
            ),
            (
                "Cites a page never read",
                "https://help.netflix.test/DLPH-D24-PAGE-99/never-read",
                false,
            ),
            (
                "Cites a page never read",
                "https://help.netflix.test/change-email/more",
                false,
            ),
            (
                "Cites a page never read",
                "https://help.netflix.test/",
                false,
            ),
            (
                "Cites a page never read",
                "http://help.netflix.test/change-email",
                false,
            ),
        ];
        for (class, address, listed) in rows {
            assert_eq!(kept(address, &read), listed, "{class}: {address}");
        }
    }

    #[test]
    fn with_no_page_read_a_proposal_has_no_sources() {
        assert!(!kept("https://help.a.test/email", &[]));
    }

    #[test]
    fn broken_steps_are_not_a_proposal() {
        let reply = |step: &str| {
            format!(r#"{{"sections":[{{"heading":"A","steps":["Open settings",{step}]}}]}}"#)
        };
        assert!(parse_reply(&reply(r#""Change it""#)).is_some());
        assert!(parse_reply(&reply(r#"",""#)).is_none());
        assert!(parse_reply(&reply(r#""links':[{""#)).is_none());
    }
}
