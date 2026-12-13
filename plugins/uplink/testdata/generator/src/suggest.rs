//! The `gmail-suggest-` states of `suggest.md` (GM-42): DS-GM-29 `tiny`
//! scanned, AI on, and Claude connected to the stand-in, which answers as
//! DS-GM-24's `claude-suggest-mixed`.

use freeorbit_core::{Core, CoreError};
use freeorbit_plugin_api::Plugin;
use freeorbit_uplink::{self as uplink, Uplink, SUGGEST_JOB_KIND, SUGGEST_TOOL_LINE};

use crate::discover::states::{scanned, F7};
use crate::guides_tab::KEY;
use crate::stand_in;
use crate::testkit::Scenario;

const UPLINK: &str = freeorbit_uplink::ID;

/// Uplink's Suggest categories scenarios, each a state `suggest.md` names.
pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "gmail-suggest-ready",
            about: "DS-GM-29 tiny scanned, AI on, Claude connected to the stand-in; Quietco moved to Health; nothing suggested yet.",
            states: &["gmail-suggest-ready"],
            build: ready,
        },
        Scenario {
            name: "gmail-suggest-done",
            about: "gmail-suggest-ready after one Suggest categories run of claude-suggest-mixed; Show them not opened.",
            states: &["gmail-suggest-done"],
            build: done,
        },
        Scenario {
            name: "gmail-suggest-no-claude",
            about: "DS-GM-29 tiny scanned with AI on and Claude not connected.",
            states: &["gmail-suggest-no-claude"],
            build: no_claude,
        },
    ]
}

fn no_claude(core: &Core) -> Result<(), CoreError> {
    core.set_today(Some("2026-11-13"))?;
    scanned(core)?;
    core.set_assistant_on(true)?;
    Ok(())
}

/// gmail-suggest-ready: scanned with the assistant on, Claude connected to
/// its stand-in, and one service moved to Health by the user.
pub(crate) fn ready(core: &Core) -> Result<(), CoreError> {
    no_claude(core)?;
    stand_in::use_claude(core)?;
    core.connect_claude(KEY)?;
    uplink::set_category(&core.context(UPLINK)?, F7, "health")?;
    Ok(())
}

/// One Suggest categories run, through the plugin's own job, after the yes.
pub(crate) fn run(core: &Core) -> Result<(), CoreError> {
    run_for(core, |_| true)
}

/// One Suggest categories run of the services `keep` picks from those
/// offered, through the plugin's own job, after the yes.
pub(crate) fn run_for(
    core: &Core,
    keep: impl Fn(&uplink::SuggestService) -> bool,
) -> Result<(), CoreError> {
    let ctx = core.context(UPLINK)?;
    let shown: Vec<_> = uplink::suggest_preview(&ctx)?
        .services
        .into_iter()
        .filter(|s| keep(s))
        .collect();
    if shown.is_empty() {
        return Err(freeorbit_plugin_api::PluginError::Other(
            "no service offered to Suggest was picked".into(),
        )
        .into());
    }
    let requests = uplink::start_suggest(&ctx, &shown)?;
    core.allow_web_tasks(UPLINK, SUGGEST_TOOL_LINE, requests)?;
    Uplink.run_job(&ctx, SUGGEST_JOB_KIND, &mut || false)?;
    Ok(())
}

fn done(core: &Core) -> Result<(), CoreError> {
    ready(core)?;
    run(core)
}

#[cfg(test)]
mod tests {
    use freeorbit_uplink::CategorySource;

    use super::*;
    use crate::discover::mail::{NAME_CANARY_F10, NAME_CANARY_F6};
    use crate::testkit::build as build_state;

    fn marked(core: &Core) -> Vec<String> {
        uplink::scan_status(&core.context(UPLINK).unwrap(), None)
            .unwrap()
            .services
            .into_iter()
            .filter(|row| row.category_source == CategorySource::Assistant)
            .map(|row| row.organization)
            .collect()
    }

    // GM-42.3, GM-42.10, R-GM-78, R-GM-241: the confirmation lists each
    // service's scan name and domains only, never a display name's person or
    // canary; a row I moved is not listed.
    #[test]
    fn the_confirmation_lists_names_and_domains_only() {
        let (_dir, core) = build_state("gmail-suggest-ready");
        let preview = uplink::suggest_preview(&core.context(UPLINK).unwrap()).unwrap();
        let text = format!("{preview:?}");
        for canary in [
            NAME_CANARY_F6,
            NAME_CANARY_F10,
            "CANARY-NAME",
            "Ines",
            "Theo",
        ] {
            assert!(!text.contains(canary), "{canary}");
        }
        assert!(preview.services.iter().any(|s| s.name == "Welcomely"));
        assert!(!preview
            .services
            .iter()
            .any(|s| s.domains.contains(&F7.to_owned())));
        assert!(preview.services.iter().all(|s| !s.domains.is_empty()));
    }

    // GM-42.4, GM-42.6, GM-42.13: a run marks what came back valid; the row I
    // moved, the answer in no category, and the service not sent change
    // nothing; nothing is listed to send again (D-GM-209).
    #[test]
    fn a_run_marks_its_answers_and_leaves_the_rest() {
        let (_dir, core) = build_state("gmail-suggest-done");
        let ctx = core.context(UPLINK).unwrap();
        let rows = uplink::scan_status(&ctx, None).unwrap().services;
        let quietco = rows.iter().find(|row| row.organization == F7).unwrap();
        assert_eq!(
            (quietco.category_id.as_str(), quietco.category_source),
            ("health", CategorySource::You)
        );
        assert!(!marked(&core).is_empty());
        assert!(!rows.iter().any(|row| row.organization == "github.com"
            && row.category_source == CategorySource::Assistant));
        // The third service sent got a category not in the set: still waiting.
        let left = uplink::suggest_preview(&ctx).unwrap().services.len();
        assert_eq!(left, 1);
    }

    // gmail-suggest-fail-then, GM-42.7: a refused account ends the run with
    // nothing marked, and nothing is sent again on its own.
    #[test]
    fn a_refused_run_changes_nothing() {
        let (_dir, core) = build_state("gmail-suggest-ready");
        core.connect_claude(crate::guides_tab::NO_CREDIT_KEY)
            .unwrap();
        assert!(run(&core).is_err());
        assert!(marked(&core).is_empty());
    }

    // gmail-suggest-interrupt, GM-42.14: with AI off, no request goes; what
    // a run marked before stays, and its mark too (GM-42.1).
    #[test]
    fn ai_off_sends_nothing_and_keeps_the_marks() {
        let (_dir, core) = build_state("gmail-suggest-done");
        let before = marked(&core);
        core.set_assistant_on(false).unwrap();
        assert_eq!(marked(&core), before);
        let ctx = core.context(UPLINK).unwrap();
        core.allow_web_tasks(UPLINK, SUGGEST_TOOL_LINE, 1).unwrap();
        let _ = Uplink.run_job(&ctx, SUGGEST_JOB_KIND, &mut || false);
        assert_eq!(marked(&core), before);
    }
}
