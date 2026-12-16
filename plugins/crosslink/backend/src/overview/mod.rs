//! The overview (PW-01): each block's state, the sources with the step each
//! waits on, the Strengthen counts, and one suggested next step, worked out
//! afresh on each read.

use freeorbit_plugin_api::{PluginContext, PluginError};
use serde::Serialize;
use specta::Type;

use crate::choice::{self, Choice};
use crate::sources::{self, Source, SourceKind, Step};

/// A block's or a step's state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "kebab-case")]
#[serde(rename = "CrosslinkState")]
pub enum State {
    NotStarted,
    InProgress,
    Done,
}

/// The four blocks, in the overview's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "kebab-case")]
#[serde(rename = "CrosslinkBlock")]
pub enum Block {
    Prepare,
    Move,
    CleanUp,
    Strengthen,
}

/// Prepare's steps, in order. Codes is shown only when a source holds codes
/// (D-PW-009).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "kebab-case")]
#[serde(rename = "CrosslinkPrepareStep")]
pub enum PrepareStep {
    Sources,
    Manager,
    Setup,
    Codes,
}

/// Where Prepare stands, step by step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "CrosslinkPrepare")]
pub struct Prepare {
    pub state: State,
    pub choice: Choice,
    /// The picked manager's name, shipped or typed.
    pub manager_name: Option<String>,
    /// A ticked source holds two-factor codes, so Where codes go shows.
    pub needs_codes: bool,
    /// The codes' authenticator's name, or the manager's when codes go there.
    pub codes_name: Option<String>,
    /// The manager can hold codes, so Where codes go offers its own (PW-11.1).
    pub manager_holds_codes: bool,
    /// The first step not done, or None when Prepare is done.
    pub next: Option<PrepareStep>,
}

/// Which part of the journey a source is in, and the step it waits on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "kebab-case")]
#[serde(rename = "CrosslinkPhase")]
pub enum Phase {
    Move,
    CleanUp,
    Done,
}

/// A source as the overview lists it (PW-01.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "CrosslinkSourceLine")]
pub struct SourceLine {
    pub id: u32,
    pub kind: SourceKind,
    pub product: String,
    pub name: String,
    pub phase: Phase,
    /// The step it waits on, or None when done.
    pub waits_on: Option<Step>,
    /// Move steps reached, to find the source furthest along (PW-01.3).
    pub move_steps_done: u32,
}

/// The suggested next step (PW-01.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "CrosslinkNext")]
pub struct Next {
    pub block: Block,
    pub prepare_step: Option<PrepareStep>,
    pub source_id: Option<u32>,
}

/// What the overview shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "CrosslinkOverview")]
pub struct Overview {
    pub prepare: Prepare,
    pub move_state: State,
    pub clean_up_state: State,
    pub strengthen_state: State,
    pub sources: Vec<SourceLine>,
    /// Sites still to do in Strengthen, and how many are important or starred (PW-01.5).
    pub sites_to_do: u32,
    pub sites_important: u32,
    pub next: Next,
}

/// The steps of each kind's Move and Clean up, in order (architecture, Sources).
fn steps_for(kind: SourceKind) -> (&'static [Step], &'static [Step]) {
    use Step::*;
    match kind {
        SourceKind::Browser => (
            &[Exported, Imported, Checked, Passkeys, ExportDeleted],
            &[Removed],
        ),
        SourceKind::Phone => (&[Exported], &[Removed]),
        SourceKind::Authenticator => (&[Codes], &[Ended]),
    }
}

fn line(source: &Source) -> SourceLine {
    let (moving, cleaning) = steps_for(source.kind);
    let reached = |step: &&Step| source.steps.iter().any(|s| s.step == **step);
    let move_steps_done = moving.iter().filter(|s| reached(s)).count() as u32;
    let waits_on = moving.iter().chain(cleaning).find(|s| !reached(s)).copied();
    let phase = match &waits_on {
        Some(step) if moving.contains(step) => Phase::Move,
        Some(_) => Phase::CleanUp,
        None => Phase::Done,
    };
    SourceLine {
        id: source.id,
        kind: source.kind,
        product: source.product.clone(),
        name: source.name.clone(),
        phase,
        waits_on,
        move_steps_done,
    }
}

fn prepare(sources: &[Source], choice: Choice) -> Prepare {
    let needs_codes = sources
        .iter()
        .any(|s| sources::find_product(&s.product).is_some_and(|p| p.holds_codes));
    let next = if sources.is_empty() {
        Some(PrepareStep::Sources)
    } else if choice.manager_id.is_none() {
        Some(PrepareStep::Manager)
    } else if choice.set_up_on.is_none() {
        Some(PrepareStep::Setup)
    } else if needs_codes && choice.codes_to.is_none() {
        Some(PrepareStep::Codes)
    } else {
        None
    };
    let started = !sources.is_empty() || choice.manager_id.is_some() || choice.codes_to.is_some();
    let state = match (started, next) {
        (_, None) => State::Done,
        (false, _) => State::NotStarted,
        (true, _) => State::InProgress,
    };
    let manager_name = choice.manager_name();
    let codes_name = match choice.codes_to.as_deref() {
        Some(choice::MANAGER_CODES) => manager_name.clone(),
        Some(id) => crate::shipped::authenticators()
            .iter()
            .find(|a| a.id == id)
            .map(|a| a.name.clone()),
        None => None,
    };
    let manager_holds_codes = choice.manager_holds_codes();
    Prepare {
        state,
        choice,
        manager_name,
        needs_codes,
        codes_name,
        manager_holds_codes,
        next,
    }
}

fn state_of(
    lines: &[SourceLine],
    started: impl Fn(&SourceLine) -> bool,
    done: impl Fn(&SourceLine) -> bool,
) -> State {
    if lines.is_empty() || !lines.iter().any(&started) {
        State::NotStarted
    } else if lines.iter().all(done) {
        State::Done
    } else {
        State::InProgress
    }
}

/// What the overview shows, read afresh on each open (PW-01).
pub fn overview(ctx: &PluginContext) -> Result<Overview, PluginError> {
    let (sources, choice) =
        ctx.with_db(|conn| Ok((sources::read_all(conn)?, choice::read(conn)?)))?;
    let prepare = prepare(&sources, choice);
    let lines: Vec<SourceLine> = sources.iter().map(line).collect();
    let move_state = state_of(
        &lines,
        |l| l.move_steps_done > 0,
        |l| l.phase != Phase::Move,
    );
    // A source's clean-up is one step, so Clean up has started once one source is done.
    let clean_up_state = state_of(
        &lines,
        |l| l.phase == Phase::Done,
        |l| l.phase == Phase::Done,
    );
    let next = if let Some(step) = prepare.next {
        Next {
            block: Block::Prepare,
            prepare_step: Some(step),
            source_id: None,
        }
    } else if let Some(furthest) = lines
        .iter()
        .filter(|l| l.phase == Phase::Move)
        .max_by_key(|l| (l.move_steps_done, std::cmp::Reverse(l.id)))
    {
        Next {
            block: Block::Move,
            prepare_step: None,
            source_id: Some(furthest.id),
        }
    } else if let Some(first) = lines.iter().find(|l| l.phase == Phase::CleanUp) {
        Next {
            block: Block::CleanUp,
            prepare_step: None,
            source_id: Some(first.id),
        }
    } else {
        Next {
            block: Block::Strengthen,
            prepare_step: None,
            source_id: None,
        }
    };
    Ok(Overview {
        prepare,
        move_state,
        clean_up_state,
        // UI-063: Strengthen's sites come with CH-98's bring-in, and its
        // state and order with CH-102; until then nothing is to do.
        strengthen_state: State::NotStarted,
        sources: lines,
        sites_to_do: 0,
        sites_important: 0,
        next,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::choice::{mark_set_up, pick_codes, pick_manager};
    use crate::installed;
    use crate::sources::{add, Step};

    const DAY: &str = "2026-12-16";

    #[test]
    fn before_a_source_prepare_is_suggested_on_where_your_sign_ins_are() {
        // PW-01.1, PW-01.4
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        let view = overview(&ctx).unwrap();
        assert_eq!(view.prepare.state, State::NotStarted);
        assert_eq!(
            [view.move_state, view.clean_up_state, view.strengthen_state],
            [State::NotStarted; 3]
        );
        assert_eq!(
            view.next,
            Next {
                block: Block::Prepare,
                prepare_step: Some(PrepareStep::Sources),
                source_id: None
            }
        );
        assert!(view.sources.is_empty());
    }

    #[test]
    fn prepare_walks_its_steps_and_asks_for_codes_only_when_a_source_holds_them() {
        // PW-01.3, D-PW-009
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        let chrome = add(&ctx, "chrome", None, DAY).unwrap();
        let next = |ctx| overview(ctx).unwrap().prepare.next;
        assert_eq!(next(&ctx), Some(PrepareStep::Manager));
        pick_manager(&ctx, "bitwarden", None).unwrap();
        assert_eq!(next(&ctx), Some(PrepareStep::Setup));
        mark_set_up(&ctx, Some(DAY)).unwrap();
        let view = overview(&ctx).unwrap();
        assert_eq!(
            (view.prepare.state, view.prepare.needs_codes),
            (State::Done, false)
        );
        assert_eq!(
            view.next,
            Next {
                block: Block::Move,
                prepare_step: None,
                source_id: Some(chrome.id)
            }
        );
        assert_eq!(view.sources[0].phase, Phase::Move);
        assert_eq!(view.sources[0].waits_on, Some(Step::Exported));
        add(&ctx, "authy", None, DAY).unwrap();
        let view = overview(&ctx).unwrap();
        assert_eq!(
            (view.prepare.state, view.prepare.next),
            (State::InProgress, Some(PrepareStep::Codes))
        );
        pick_codes(&ctx, "ente-auth").unwrap();
        let view = overview(&ctx).unwrap();
        assert_eq!(
            (view.prepare.state, view.prepare.codes_name.as_deref()),
            (State::Done, Some("Ente Auth"))
        );
    }

    #[test]
    fn the_source_furthest_along_in_move_is_suggested() {
        // PW-01.3
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        let chrome = add(&ctx, "chrome", None, DAY).unwrap();
        let edge = add(&ctx, "edge", None, DAY).unwrap();
        pick_manager(&ctx, "keepassxc", None).unwrap();
        mark_set_up(&ctx, Some(DAY)).unwrap();
        ctx.with_db(|c| {
            for step in ["exported", "imported"] {
                c.execute("INSERT INTO source_step (source_id, step, status, on_day) VALUES (?1, ?2, 'done', ?3)", freeorbit_plugin_api::rusqlite::params![edge.id, step, DAY])?;
            }
            Ok(())
        })
        .unwrap();
        let view = overview(&ctx).unwrap();
        assert_eq!(view.next.source_id, Some(edge.id));
        assert_eq!(view.move_state, State::InProgress);
        assert_ne!(view.next.source_id, Some(chrome.id));
    }
}
