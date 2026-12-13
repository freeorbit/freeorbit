//! GM-29 and GM-31 on `gmail-ask-guides-mine-over-ours`: Check on S5's Change
//! email, where the user's own sections sit over our shipped Etsy guide. The
//! model and tools answer `asst-check-etsy` from `models/uplink.toml`, through
//! stubs that keep what they are sent.

use freeorbit_core::ai::tool_uses::ToolPermission;
use freeorbit_core::ai::types::ProposalState;
use freeorbit_core::Core;
use freeorbit_uplink::{self as uplink, GuideBody, GuideTab, OurTask, OwnGuide, GUIDE_ACTION};
use serde_json::json;

use super::assistant::{stub, wait_for};
use super::tool_stub::{tool_stub, Answer};
use freeorbit_testdata_base::stand_in::{reply, Line};
use freeorbit_testdata_uplink::ask::{etsy_own, save_etsy_own, OWN_CANARY};
use freeorbit_testdata_uplink::updates::{own_guides, ETSY};

const UPLINK: &str = freeorbit_uplink::ID;
/// What the search is sent for S5's Change email: the name and our words.
const QUERY: &str = "Etsy change account email address";
/// The two pages `asst-check-etsy` reads and cites.
const PAGES: [&str; 2] = ["DLPH-D24-PAGE-9/", "DLPH-D24-PAGE-90/"];

/// The scripted text of the first line whose texts are all in `text`.
fn scripted<'a>(lines: &'a [Line], text: &str) -> &'a str {
    lines
        .iter()
        .find(|line| line.contains.iter().all(|part| text.contains(part)))
        .map(|line| line.reply.as_str())
        .unwrap_or_else(|| panic!("no script line for {text}"))
}

struct Setup {
    _dir: tempfile::TempDir,
    core: Core,
    model: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
    tool: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
}

/// As `gmail-ask-guides-mine-over-ours`, with stubs that play `asst-check-etsy`.
fn setup() -> Setup {
    let script = freeorbit_testdata_uplink::testkit::script().unwrap();
    let facts = "Reply with one JSON object.\nService: Etsy\nDomains: etsy.com\nTask: Change email";
    let request = json!({ "messages": [{ "role": "user", "content": facts }] });
    let answer = reply(&script, &request).to_owned();
    let search = scripted(&script.searches, QUERY).to_owned();
    let page = scripted(&script.pages, PAGES[0]).to_owned();

    let dir = tempfile::tempdir().unwrap();
    let core = freeorbit_testdata_uplink::testkit::open(dir.path()).unwrap();
    own_guides(&core).unwrap();
    save_etsy_own(&core).unwrap();
    core.set_assistant_on(true).unwrap();
    let (address, model) = stub(answer.leak());
    core.set_ollama_address(&address).unwrap();
    core.set_default_model("stub:1b").unwrap();
    let (address, tool) = tool_stub(Answer::Pages {
        search: search.leak(),
        page: page.leak(),
    });
    core.connect_tool_server(&address).unwrap();
    for id in ["search-web", "read-page"] {
        core.set_tool_use(UPLINK, id, ToolPermission::Allow, None)
            .unwrap();
    }
    Setup {
        _dir: dir,
        core,
        model,
        tool,
    }
}

fn check(setup: &Setup) -> ProposalState {
    setup
        .core
        .start_proposal(UPLINK, GUIDE_ACTION, ETSY)
        .unwrap();
    wait_for(|| !setup.core.chat_state(UPLINK).unwrap().replying);
    setup.core.chat_state(UPLINK).unwrap().proposal.unwrap()
}

fn change_email(core: &Core) -> GuideTab {
    let ctx = core.context(UPLINK).unwrap();
    let guide = uplink::service_guide(&ctx, ETSY).unwrap();
    guide.tab("change-email").unwrap().clone()
}

fn status(core: &Core) -> uplink::ServiceStatus {
    let ctx = core.context(UPLINK).unwrap();
    uplink::scan_status(&ctx, None)
        .unwrap()
        .services
        .into_iter()
        .find(|row| row.organization == ETSY)
        .unwrap()
        .status
}

#[test]
fn check_on_s5_sends_the_name_and_our_words_and_never_the_users_canary() {
    // GM-29.3, GM-29.10
    let setup = setup();
    let ctx = setup.core.context(UPLINK).unwrap();
    let asked =
        uplink::guide_proposal_ask_with(&ctx, GUIDE_ACTION, ETSY, uplink::shipped_catalog());
    assert_eq!(asked.unwrap().unwrap().asked, "Check for newer steps");

    let proposal = check(&setup);
    let sent = setup.tool.lock().unwrap().clone();
    assert_eq!(sent[0], QUERY, "{sent:?}");
    assert_eq!(sent.len(), 3, "one search and the two pages: {sent:?}");
    let request = setup.model.lock().unwrap().join("\n");
    for text in sent.iter().chain([&request]) {
        assert!(!text.contains(OWN_CANARY), "{text}");
        assert!(!text.contains("help.etsy.invalid"), "{text}");
    }

    let view = proposal.view.unwrap();
    assert!(
        view.wording.replace.is_some(),
        "Save asks before it replaces mine"
    );
    let steps: usize = view.sections.iter().map(|s| s.steps.len()).sum();
    assert_eq!(steps, 4);
    let links: Vec<_> = view.sections.iter().flat_map(|s| s.links.iter()).collect();
    assert_eq!(links.len(), 1);
    assert!(links[0].host.ends_with("etsy.com") && !links[0].marked);
    assert_eq!(view.sources.len(), 2);
}

#[test]
fn save_asks_first_then_replaces_mine_and_use_our_guide_removes_it() {
    // GM-29.12, GM-31.10
    let setup = setup();
    let before = change_email(&setup.core);
    let was = status(&setup.core);
    check(&setup);

    // Without the user's yes, mine and ours stay as they were.
    assert!(setup.core.save_proposal(UPLINK, false).is_err());
    assert_eq!(change_email(&setup.core), before);

    setup.core.save_proposal(UPLINK, true).unwrap();
    let after = change_email(&setup.core);
    let Some(OwnGuide::Sections { sections, sources }) = &after.own else {
        panic!("mine is the proposal: {:?}", after.own);
    };
    assert!(matches!(&sections[0].body, GuideBody::Steps { steps } if steps.len() == 4));
    assert_eq!(sources.len(), 2);
    for (source, page) in sources.iter().zip(PAGES) {
        assert!(source.address.contains(page), "{}", source.address);
    }
    assert_ne!(after.own, Some(etsy_own()));
    assert!(!after.ours_updated, "no note");
    assert_eq!(
        (after.ours, &after.shipped),
        (OurTask::Covered, &before.shipped),
        "our guide stays"
    );
    assert_eq!(status(&setup.core), was);

    // Use our guide removes mine and shows the shipped Etsy sections.
    let ctx = setup.core.context(UPLINK).unwrap();
    uplink::clear_guide(&ctx, ETSY, "change-email").unwrap();
    let ours = change_email(&setup.core);
    assert!(ours.own.is_none());
    assert_eq!(ours.shipped, before.shipped);
    assert_eq!(status(&setup.core), was);
}
