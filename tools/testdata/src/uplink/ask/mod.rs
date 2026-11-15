//! The `gmail-ask-` states of `assistant/states.md` (DS-GM-24; GM-05, GM-28,
//! GM-29, GM-30): states that already exist, with AI on and the stand-in
//! model answering DS-GM-24's scripts from `models/uplink.toml`, and two with AI
//! on and no model at all. `gmail-ask-guides-ask` and
//! `gmail-ask-guides-no-tools` are `gmail-ask-guides` with its tools on Ask
//! each time, and with no tool server. `gmail-ask-guides-mine-over-ours` is
//! `gmail-ask-guides` with the user's own sections on S5's Change email, saved
//! over our shipped Etsy guide as it still is, so no "Our guide was updated"
//! note shows. Claude as the model is parked until 37b (D-APP-048).

pub mod fixtures;

use freeorbit_core::ai::tool_uses::ToolPermission;
use freeorbit_core::{Core, CoreError};
use freeorbit_uplink::{self as gmail, GuideBody, GuideLink, GuideSection, OwnGuide};

use crate::scenarios::Scenario;
use crate::stand_in;
use crate::uplink::discover::scanned as discover_scanned;
use crate::uplink::new_provider::Script;
use crate::uplink::provider::states::file_picked as provider_picked;
use crate::uplink::updates::{own_guides, ETSY};

const UPLINK: &str = freeorbit_uplink::ID;
/// The line `gmail-ask-notify` adds to the note, which `asst-draft` is keyed on.
pub const NOTE_EDIT: &str = "Ich bin umgezogen. DLPH-D24-NOTE-1";
/// The canary in S5's own Change email, which no request may hold (R-GM-21, R-GM-29).
pub const OWN_CANARY: &str = "DLPH-D24-CANARY-OWN-1";

/// Uplink's ask scenarios, each a state its test-data spec names.
pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "gmail-ask-providers",
            about: "As gmail-provider-file-picked, with AI on and the stand-in model answering DS-GM-24's scripts. Type \"Which one should I pick?\" for asst-compare.",
            states: &["gmail-ask-providers"],
            build: |core| with_model(core, provider_picked),
        },
        Scenario {
            name: "gmail-ask-why",
            about: "As gmail-discover-scanned, with AI on and the stand-in model. Type \"Why is Mixed Signals here?\" on Mixed Signals' row for asst-why.",
            states: &["gmail-ask-why"],
            build: |core| with_model(core, discover_scanned),
        },
        Scenario {
            name: "gmail-ask-guides",
            about: "As gmail-updates-own-guides, with AI on, the stand-in model, and its search and page reader connected and allowed for Uplink. The app shows the shipped catalog.",
            states: &["gmail-ask-guides"],
            build: ask_guides,
        },
        Scenario {
            name: "gmail-ask-guides-ask",
            about: "As gmail-ask-guides, with the search and page reader connected and set to ask each time for Uplink, not allowed. Find on Harbour Clinic asks before the search runs.",
            states: &["gmail-ask-guides-ask"],
            build: ask_guides_ask,
        },
        Scenario {
            name: "gmail-ask-guides-mine-over-ours",
            about: "As gmail-ask-guides, and Etsy's Change email holds the user's own sections, two steps and one link button, saved over our shipped guide as it still is, so no \"Our guide was updated\" note shows. Check on Etsy answers asst-check-etsy.",
            states: &["gmail-ask-guides-mine-over-ours"],
            build: mine_over_ours,
        },
        Scenario {
            name: "gmail-ask-guides-no-tools",
            about: "As gmail-updates-own-guides, with AI on and the stand-in model. No tool server is connected, so Find says no tool is connected. The panel is closed.",
            states: &["gmail-ask-guides-no-tools"],
            build: |core| with_model(core, own_guides),
        },
        Scenario {
            name: "gmail-ask-providers-no-model",
            about: "As gmail-provider-file-picked, with AI on and no model connected: no stand-in model and no Claude stand-in. Proton Mail is picked, and the panel is closed.",
            states: &["gmail-ask-providers-no-model"],
            build: |core| without_model(core, provider_picked),
        },
        Scenario {
            name: "gmail-ask-why-no-model",
            about: "As gmail-discover-scanned, with AI on and no model connected: no stand-in model and no Claude stand-in. The panel is closed, so asking sends nothing.",
            states: &["gmail-ask-why-no-model"],
            build: |core| without_model(core, discover_scanned),
        },
        Scenario {
            name: "gmail-ask-notify",
            about: "As gmail-notify-ready, with AI on and the stand-in model. The note was edited once, so a draft answers asst-draft.",
            states: &["gmail-ask-notify"],
            build: ask_notify,
        },
    ]
}

fn with_model(core: &Core, base: fn(&Core) -> Result<(), CoreError>) -> Result<(), CoreError> {
    base(core)?;
    stand_in::point_at(core)
}

/// AI on with nothing to answer: no model, no stand-in, and no tool server.
fn without_model(core: &Core, base: fn(&Core) -> Result<(), CoreError>) -> Result<(), CoreError> {
    base(core)?;
    core.set_assistant_on(true)?;
    Ok(())
}

/// Both tool lines allowed for Uplink, so Find and Check run without asking (R-GM-75).
fn ask_guides(core: &Core) -> Result<(), CoreError> {
    with_model(core, own_guides)?;
    stand_in::connect_tools(core)?;
    core.set_tool_use(UPLINK, "search-web", ToolPermission::Allow, None)?;
    core.set_tool_use(UPLINK, "read-page", ToolPermission::Allow, None)?;
    Ok(())
}

/// Both tool lines on Ask each time for Uplink, so each step asks first (R-GM-93).
fn ask_guides_ask(core: &Core) -> Result<(), CoreError> {
    ask_guides(core)?;
    core.set_tool_use(UPLINK, "search-web", ToolPermission::Ask, None)?;
    core.set_tool_use(UPLINK, "read-page", ToolPermission::Ask, None)?;
    Ok(())
}

/// S5's own Change email: two steps, one link button on a `.invalid` host,
/// the canary, and no sources.
pub fn etsy_own() -> OwnGuide {
    OwnGuide::Sections {
        sections: vec![GuideSection {
            heading: "How I changed it".into(),
            body: GuideBody::Steps {
                steps: vec![
                    "Open Account settings from the account menu.".into(),
                    format!("Change the email and enter the code. {OWN_CANARY}"),
                ],
            },
            links: vec![GuideLink {
                label: "Account settings".into(),
                address: "https://help.etsy.invalid/account".into(),
            }],
        }],
        sources: Vec::new(),
    }
}

/// Save S5's own Change email against the shipped catalog, so it is saved
/// over our Etsy guide as it ships today.
pub fn save_etsy_own(core: &Core) -> Result<(), CoreError> {
    let ctx = core.context(UPLINK)?;
    gmail::save_guide(&ctx, ETSY, "change-email", etsy_own())?;
    Ok(())
}

fn mine_over_ours(core: &Core) -> Result<(), CoreError> {
    ask_guides(core)?;
    save_etsy_own(core)
}

/// `gmail-notify-ready` (DS-GM-36), the base of DS-GM-24's GM-30 states.
fn notify_ready(core: &Core) -> Result<(), CoreError> {
    crate::uplink::notify::states::ready(core, Script::Ok).map(drop)
}

fn ask_notify(core: &Core) -> Result<(), CoreError> {
    with_model(core, notify_ready)?;
    let ctx = core.context(UPLINK)?;
    let tell = gmail::tell_state(&ctx, &[])?;
    gmail::tell_set_message(
        &ctx,
        &tell.subject,
        &format!("{}\n\n{NOTE_EDIT}", tell.body),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use freeorbit_core::ai::tool_uses::ToolPermission;
    use freeorbit_uplink as gmail;

    use super::{all, NOTE_EDIT, UPLINK};
    use crate::stand_in::{reply, Script};

    fn built(name: &str) -> (tempfile::TempDir, freeorbit_core::Core) {
        let scenario = all().into_iter().find(|s| s.name == name).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let core = crate::open(dir.path()).unwrap();
        (scenario.build)(&core).unwrap_or_else(|err| panic!("{name}: {err}"));
        (dir, core)
    }

    #[test]
    fn every_ask_state_builds_with_ai_on_and_the_stand_in() {
        for scenario in all() {
            let (_dir, core) = built(scenario.name);
            let state = core.app_state().unwrap();
            assert!(state.assistant_on, "{}", scenario.name);
        }
    }

    #[test]
    fn the_guides_state_allows_both_tools_and_keeps_the_own_guides() {
        let (_dir, core) = built("gmail-ask-guides");
        let uses = core.tool_uses(UPLINK).unwrap();
        for id in ["search-web", "read-page"] {
            let line = uses.iter().find(|line| line.id == id).unwrap();
            assert_eq!(line.permission, ToolPermission::Allow, "{id}");
        }
        let ctx = core.context(UPLINK).unwrap();
        let guide = gmail::service_guide(&ctx, crate::uplink::updates::NORTHBANK).unwrap();
        assert!(guide.tab("change-email").unwrap().own.is_some());
    }

    #[test]
    fn the_ask_state_asks_each_time_for_both_tools() {
        let (_dir, core) = built("gmail-ask-guides-ask");
        let servers = core.tool_servers().unwrap();
        assert_eq!(servers.len(), 1);
        assert_eq!(servers[0].address, crate::stand_in::TOOLS);
        let uses = core.tool_uses(UPLINK).unwrap();
        for id in ["search-web", "read-page"] {
            let line = uses.iter().find(|line| line.id == id).unwrap();
            assert_eq!(line.permission, ToolPermission::Ask, "{id}");
            assert!(line.chosen.is_some(), "{id} finds the stub's tool");
        }
    }

    #[test]
    fn the_no_tools_state_has_the_model_and_no_tool_server() {
        let (_dir, core) = built("gmail-ask-guides-no-tools");
        assert!(core.tool_servers().unwrap().is_empty());
        assert!(core.app_state().unwrap().assistant_on);
        let ctx = core.context(UPLINK).unwrap();
        let guide = gmail::service_guide(&ctx, crate::uplink::updates::NORTHBANK).unwrap();
        assert!(guide.tab("change-email").unwrap().own.is_some());
        let clinic = gmail::service_guide(&ctx, crate::uplink::updates::CLINIC).unwrap();
        assert!(clinic
            .tabs
            .iter()
            .all(|tab| tab.ours == gmail::OurTask::None));
    }

    #[test]
    fn the_no_model_states_match_their_ai_off_base_and_reach_nothing() {
        // GM-28.1
        for (name, base) in [
            ("gmail-ask-providers-no-model", "gmail-provider-file-picked"),
            ("gmail-ask-why-no-model", "gmail-discover-scanned"),
        ] {
            let (dir, core) = built(name);
            let (_base_dir, off) = crate::scenarios::build(base);
            assert!(!off.app_state().unwrap().assistant_on, "{base}");
            assert!(core.tool_servers().unwrap().is_empty(), "{name}");
            let env = dir.path().join(crate::stand_in::TEST_ENV_FILE);
            let env = std::fs::read_to_string(env).unwrap_or_default();
            assert!(!env.contains("FREEORBIT_TEST_STAND_IN"), "{name}: {env}");
            let ctx = core.context(UPLINK).unwrap();
            let off_ctx = off.context(UPLINK).unwrap();
            assert_eq!(
                gmail::provider_choice(&ctx).unwrap().picked_id,
                gmail::provider_choice(&off_ctx).unwrap().picked_id,
                "{name}"
            );
            let rows = |ctx| {
                gmail::scan_status(ctx, None)
                    .unwrap()
                    .services
                    .into_iter()
                    .map(|row| (row.organization, row.category_id, row.status))
                    .collect::<Vec<_>>()
            };
            assert_eq!(rows(&ctx), rows(&off_ctx), "{name}");
        }
        let (_dir, core) = built("gmail-ask-providers-no-model");
        let choice = gmail::provider_choice(&core.context(UPLINK).unwrap()).unwrap();
        assert_eq!(choice.picked_id.as_deref(), Some("proton"));
    }

    #[test]
    fn the_mine_over_ours_state_shows_mine_over_the_shipped_etsy_guide_with_no_note() {
        let (_dir, core) = built("gmail-ask-guides-mine-over-ours");
        let ctx = core.context(UPLINK).unwrap();
        let etsy = gmail::service_guide(&ctx, crate::uplink::updates::ETSY).unwrap();
        let tab = etsy.tab("change-email").unwrap();
        assert_eq!(
            tab.ours,
            gmail::OurTask::Covered,
            "R-GM-90: our Etsy guide ships"
        );
        assert_eq!(tab.own, Some(super::etsy_own()));
        assert!(!tab.ours_updated, "saved over ours as it still is");
        let netflix = gmail::service_guide(&ctx, crate::uplink::updates::NETFLIX).unwrap();
        assert!(netflix.tab("change-email").unwrap().own.is_none());
    }

    #[test]
    fn the_notify_state_keeps_the_edited_note() {
        let (_dir, core) = built("gmail-ask-notify");
        let tell = gmail::tell_state(&core.context(UPLINK).unwrap(), &[]).unwrap();
        assert!(tell.body.ends_with(NOTE_EDIT));
    }

    fn ask(text: &str) -> serde_json::Value {
        serde_json::json!({ "messages": [{ "role": "user", "content": text }] })
    }

    #[test]
    fn each_d24_script_answers_its_own_question_and_leaves_the_others() {
        let script = Script::all().unwrap();
        let said = |text: &str| reply(&script, &ask(text)).to_owned();
        assert!(said("Which one should I pick?").contains("Pick Tuta"));
        assert!(said("Why is Mixed Signals here?").contains("This should be Finance"));
        let facts = |name: &str, domains: &str, task: &str| {
            format!(
                "Reply with one JSON object.\nService: {name}\nDomains: {domains}\nTask: {task}"
            )
        };
        let clinic = said(&facts(
            "Harbour Clinic",
            "harbour-clinic.test",
            "Change email",
        ));
        let proposal: serde_json::Value = serde_json::from_str(clinic.trim()).unwrap();
        assert_eq!(
            proposal["sections"][0]["steps"].as_array().unwrap().len(),
            3
        );
        assert_eq!(proposal["sources"].as_array().unwrap().len(), 2);
        let mixed = said(&facts(
            "Netflix",
            "mailer.netflix.com, netflix.com",
            "Change email",
        ));
        assert!(mixed.contains("javascript:") && mixed.contains("@evil.invalid"));
        // A Netflix with no mailer.netflix.com keeps its own answer.
        let other = said(&facts("Netflix", "accounts.netflix.com", "Change email"));
        assert!(!other.contains("DLPH-D24"));
        assert!(said(&facts("Odd Sender", "odd-sender.test", "Change email")).contains("..."));
        assert!(said(&facts("Etsy", "etsy.com", "Close loyalty card")).contains("Close card"));
        let check: serde_json::Value =
            serde_json::from_str(said(&facts("Etsy", "etsy.com", "Change email")).trim()).unwrap();
        assert_eq!(check["sections"][0]["steps"].as_array().unwrap().len(), 4);
        assert_eq!(check["sources"].as_array().unwrap().len(), 2);
        let draft = said(&format!("Write the text now.\n{NOTE_EDIT}"));
        assert!(draft.contains("mara.lindqvist@newmail.example.net"));
        for canary in ["DLPH-D23-CANARY", "DLPH-CANARY"] {
            for line in &script.answers {
                assert!(!line.reply.contains(canary), "{canary}");
            }
        }
    }
}
