//! A Guides run: one web task per ticked service, 3 at a time, never starting
//! one whose estimate would pass the cap (GM-37, D-GM-068). Stop lets what
//! started finish; nothing is retried on its own.

use std::sync::mpsc;

use freeorbit_plugin_api::{
    JobRun, PluginContext, PluginError, WebTaskError, WebTaskFailed, WebTaskReply,
};

use super::check::{check_rows, Current};
use super::flags::{self, GuideWhich};
use super::list::{lists, FindRow};
use super::reply::{check_reply, FoundTask, Subject};
use super::request::Request;
use super::store::{self, today, FoundGuide, RunKind, RunState, ServiceState, StoredGuide};
use crate::services::catalog::{shipped, TaskId};
use crate::services::scan::load_visible;

pub const JOB_KIND: &str = "guides-run";
/// The cap's range, in cents (D-GM-120).
pub const MIN_CAP_CENTS: u32 = 10;
pub const MAX_CAP_CENTS: u32 = 10_000;
const AT_ONCE: usize = 3;
/// The most one service's task may cost, in millionths of a dollar. Each
/// running task holds its limit against the cap, so a run never passes it
/// (SEC-098).
const TASK_LIMIT_MICROS: u64 = 500_000;

/// A run started, for the shell to say yes for and queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Started {
    pub run: i64,
    /// One web task per service, for the run's one yes (D-GM-119).
    pub tasks: u32,
}

/// Start a run of Find new's ticked services within `cap_cents`. Nothing is
/// sent until the job runs.
pub fn start(ctx: &PluginContext, cap_cents: u32) -> Result<Started, PluginError> {
    begin(ctx, RunKind::Find, cap_cents)
}

/// Start a check of Check existing's ticked rows within `cap_cents` (GM-39.3).
pub fn start_check(ctx: &PluginContext, cap_cents: u32) -> Result<Started, PluginError> {
    begin(ctx, RunKind::Check, cap_cents)
}

/// Start a run of either kind: its ticked rows, each with its estimate, and
/// the ticks reset so the next list ticks afresh (GM-36.3).
fn begin(ctx: &PluginContext, kind: RunKind, cap_cents: u32) -> Result<Started, PluginError> {
    if !(MIN_CAP_CENTS..=MAX_CAP_CENTS).contains(&cap_cents) {
        return Err(PluginError::Other("The cap takes $0.10 to $100.".into()));
    }
    let services: Vec<(String, u32)> = match kind {
        RunKind::Find => lists(ctx, shipped())?
            .find_new
            .into_iter()
            .filter(|r: &FindRow| r.ticked && r.held.is_none())
            .map(|r| (r.organization, r.estimate_cents))
            .collect(),
        RunKind::Check => check_rows(ctx, shipped(), cap_cents)?
            .into_iter()
            .filter(|(row, _)| row.ticked && row.held.is_none())
            .map(|(row, _)| (row.organization, row.estimate_cents))
            .collect(),
    };
    if services.is_empty() {
        return Err(PluginError::Other(match kind {
            RunKind::Find => "Tick a service to fetch first.".into(),
            RunKind::Check => "Tick a guide to check first.".into(),
        }));
    }
    let run = ctx.with_tx(|conn| {
        store::stop_cut_runs(conn)?;
        let run = store::start_run(conn, kind, &today(ctx), cap_cents, &services)?;
        store::set_ticks(conn, kind, &Default::default())?;
        Ok(run)
    })?;
    Ok(Started {
        run,
        tasks: services.len() as u32,
    })
}

/// One service, as the run sends it.
struct Next {
    organization: String,
    request: Request,
    asked: Vec<TaskId>,
    /// Tasks the user added that are asked, as (tab id, name) (GM-36.4).
    own: Vec<(String, String)>,
    /// For a check: the guides asked about, and which each is.
    checking: Vec<(TaskId, GuideWhich)>,
    estimate_cents: u32,
}

/// How the run ends early, if it does.
enum Ending {
    Refused(String),
    Stopped(Option<String>),
}

/// Run the latest run's waiting services. A cut-off run is stopped first.
pub fn run(ctx: &PluginContext, pause: &mut dyn FnMut() -> bool) -> Result<JobRun, PluginError> {
    let Some(run) = ctx.with_db(|conn| store::run(conn, None))? else {
        return Ok(JobRun::Finished);
    };
    if run.state != RunState::Running {
        return Ok(JobRun::Finished);
    }
    let queue = match run.kind {
        RunKind::Find => queue(ctx, &run)?,
        RunKind::Check => check_queue(ctx, &run)?,
    };
    let (ending, at_cap) = send_all(ctx, &run, &queue, pause)?;
    finish(ctx, run.id, ending, at_cap)?;
    Ok(JobRun::Finished)
}

/// Mark a service left out, with its reason, before anything is sent.
fn left_out(
    ctx: &PluginContext,
    run: i64,
    organization: &str,
    why: &str,
) -> Result<(), PluginError> {
    ctx.with_db(|c| store::set_service(c, run, organization, ServiceState::LeftOut, Some(why), 0))
}

/// The waiting services as they will be sent, in order. One that has a guide
/// now, or no domains to read on, is left out with the reason (GM-37.10).
fn queue(ctx: &PluginContext, run: &store::Run) -> Result<Vec<Next>, PluginError> {
    let listed = lists(ctx, shipped())?.find_new;
    let (rows, _) = load_visible(ctx)?;
    let mut queue = Vec::new();
    for service in run
        .services
        .iter()
        .filter(|s| s.state == ServiceState::Waiting)
    {
        let row = rows.iter().find(|r| r.organization == service.organization);
        let find = listed
            .iter()
            .find(|r| r.organization == service.organization);
        match (row, find) {
            (Some(row), Some(_)) if row.added => left_out(
                ctx,
                run.id,
                &service.organization,
                "It has no domains to read help pages on.",
            )?,
            (Some(row), Some(find)) => queue.push(Next {
                organization: row.organization.clone(),
                request: Request::new(
                    &row.name,
                    std::slice::from_ref(&row.organization),
                    &row.category,
                    &find.tasks,
                )
                .with_own(find.added.iter().map(|t| t.name.clone()).collect()),
                asked: find.tasks.clone(),
                // Matched in the reply by the name as sent (STD-017).
                own: find
                    .added
                    .iter()
                    .map(|t| (t.id.clone(), super::request::sent_name(&t.name)))
                    .collect(),
                checking: Vec::new(),
                estimate_cents: service.estimate_cents,
            }),
            _ => left_out(ctx, run.id, &service.organization, "It has a guide now.")?,
        }
    }
    Ok(queue)
}

/// A check's waiting services as they will be sent. One no longer stale, or
/// with no domains, is left out with the reason.
fn check_queue(ctx: &PluginContext, run: &store::Run) -> Result<Vec<Next>, PluginError> {
    let listed = check_rows(ctx, shipped(), run.cap_cents)?;
    let (rows, _) = load_visible(ctx)?;
    let mut queue = Vec::new();
    for service in run
        .services
        .iter()
        .filter(|s| s.state == ServiceState::Waiting)
    {
        let row = rows.iter().find(|r| r.organization == service.organization);
        let check = listed
            .iter()
            .find(|(r, _)| r.organization == service.organization);
        match (row, check) {
            (Some(row), Some(_)) if row.added => left_out(
                ctx,
                run.id,
                &service.organization,
                "It has no domains to read help pages on.",
            )?,
            (Some(row), Some((_, current))) => queue.push(Next {
                organization: row.organization.clone(),
                request: Request::check(
                    &row.name,
                    std::slice::from_ref(&row.organization),
                    &row.category,
                    current,
                ),
                asked: current.iter().map(|c| c.task).collect(),
                own: Vec::new(),
                checking: current
                    .iter()
                    .map(|c: &Current| (c.task, c.which))
                    .collect(),
                estimate_cents: service.estimate_cents,
            }),
            _ => left_out(ctx, run.id, &service.organization, "It is not stale now.")?,
        }
    }
    Ok(queue)
}

/// Send the queue 3 at a time, never starting a service whose estimate would
/// take the spend past the cap (GM-37.5). A failed task's cost counts too
/// (SEC-097). Returns how the run ended early, if it did, and whether the cap
/// stopped it.
fn send_all(
    ctx: &PluginContext,
    run: &store::Run,
    queue: &[Next],
    pause: &mut dyn FnMut() -> bool,
) -> Result<(Option<Ending>, bool), PluginError> {
    let total = run.services.len() as u64;
    let cap_micros = u64::from(run.cap_cents) * 10_000;
    let mut spent = run.spent_micros;
    let mut ending: Option<Ending> = None;
    let mut at_cap = false;
    let mut done = total - queue.len() as u64;
    std::thread::scope(|scope| -> Result<(), PluginError> {
        let (send, receive) = mpsc::channel::<(usize, Result<WebTaskReply, WebTaskFailed>)>();
        let mut next = 0;
        // Each running task, with the limit it holds against the cap.
        let mut flying: Vec<(usize, u64)> = Vec::new();
        loop {
            while ending.is_none() && !at_cap && flying.len() < AT_ONCE && next < queue.len() {
                if pause() || ctx.with_db(|c| store::stop_asked(c, run.id))? {
                    ending = Some(Ending::Stopped(None));
                    break;
                }
                let held: u64 = flying.iter().map(|(_, limit)| limit).sum();
                let left = cap_micros.saturating_sub(spent + held);
                if left < u64::from(queue[next].estimate_cents) * 10_000 {
                    // Wait for a running task to give back what it did not use;
                    // with none running, the next would pass the cap (GM-37.5).
                    at_cap = flying.is_empty();
                    break;
                }
                let limit = left.min(TASK_LIMIT_MICROS);
                let item = &queue[next];
                ctx.with_db(|c| {
                    store::set_service(
                        c,
                        run.id,
                        &item.organization,
                        ServiceState::Searching,
                        None,
                        0,
                    )
                })?;
                let mut task = item.request.task();
                task.max_cost_micros = limit;
                let (send, index) = (send.clone(), next);
                scope.spawn(move || {
                    let _ = send.send((index, ctx.web_task(&task)));
                });
                flying.push((next, limit));
                next += 1;
            }
            if flying.is_empty() {
                break;
            }
            let Ok((index, answer)) = receive.recv() else {
                break;
            };
            flying.retain(|(i, _)| *i != index);
            done += 1;
            let item = &queue[index];
            let cost = match &answer {
                Ok(reply) => reply.cost_micros,
                Err(failed) => failed.cost_micros,
            };
            spent += cost;
            let (state, reason, ended) = outcome(ctx, run.id, item, answer)?;
            if ended.is_some() {
                ending = ended;
            }
            ctx.with_db(|c| {
                store::set_service(
                    c,
                    run.id,
                    &item.organization,
                    state,
                    reason.as_deref(),
                    cost,
                )
            })?;
            progress(ctx, done, total, spent, run.cap_cents);
        }
        Ok(())
    })?;
    Ok((ending, at_cap))
}

/// What one service's answer leaves: its state, its reason, and how the run
/// ends early when Claude refused the account or is unavailable (GM-37.19).
fn outcome(
    ctx: &PluginContext,
    run: i64,
    item: &Next,
    answer: Result<WebTaskReply, WebTaskFailed>,
) -> Result<(ServiceState, Option<String>, Option<Ending>), PluginError> {
    Ok(match answer {
        Ok(reply) => {
            let (state, reason) = keep(ctx, run, item, &reply)?;
            (state, reason, None)
        }
        Err(WebTaskFailed {
            error: WebTaskError::Account(words),
            ..
        }) => (
            ServiceState::Failed,
            Some(words.clone()),
            Some(Ending::Refused(words)),
        ),
        Err(WebTaskFailed {
            error: WebTaskError::Unavailable(words),
            ..
        }) => (
            ServiceState::Failed,
            Some(words.clone()),
            Some(Ending::Stopped(Some(words))),
        ),
        Err(WebTaskFailed {
            error: WebTaskError::Service(words),
            ..
        }) => (ServiceState::Failed, Some(words), None),
    })
}

/// The status bar's line: services done, and the spend against the cap.
fn progress(ctx: &PluginContext, done: u64, total: u64, spent_micros: u64, cap_cents: u32) {
    let cents = spent_micros.div_ceil(10_000);
    ctx.report(
        done,
        total,
        &format!(
            "{done} of {total} · ${}.{:02} of ${}.{:02}",
            cents / 100,
            cents % 100,
            cap_cents / 100,
            cap_cents % 100
        ),
    );
}

/// End the run. The services not reached stay ticked in Find new (GM-37.13);
/// a left-out or failed one stays there unticked (GM-37.7).
fn finish(
    ctx: &PluginContext,
    run: i64,
    ending: Option<Ending>,
    at_cap: bool,
) -> Result<(), PluginError> {
    let (state, said) = match ending {
        Some(Ending::Refused(words)) => (RunState::Refused, Some(words)),
        Some(Ending::Stopped(words)) => (RunState::Stopped, words),
        None if at_cap => (RunState::AtCap, None),
        None => (RunState::Finished, None),
    };
    ctx.with_db(|conn| {
        store::end_run(conn, run, state, said.as_deref())?;
        let ended = store::run(conn, Some(run))?;
        let kind = ended.as_ref().map_or(RunKind::Find, |r| r.kind);
        let ticks: std::collections::BTreeMap<String, bool> = ended
            .map(|r| r.services)
            .unwrap_or_default()
            .into_iter()
            .map(|s| (s.organization, s.state == ServiceState::Waiting))
            .collect();
        store::set_ticks(conn, kind, &ticks)
    })
}

/// Check one reply and keep what passed. A reply that fails keeps nothing.
fn keep(
    ctx: &PluginContext,
    run: i64,
    item: &Next,
    reply: &WebTaskReply,
) -> Result<(ServiceState, Option<String>), PluginError> {
    let domains = item.request.domains.clone();
    let checking: Vec<TaskId> = item.checking.iter().map(|(t, _)| *t).collect();
    let subject = Subject {
        domains: &domains,
        asked: &item.asked,
        fetched: &reply.fetched,
        checking: &checking,
        own: &item.own,
    };
    let found = match check_reply(&reply.reply, subject) {
        Ok(found) => found,
        Err(why) => return Ok((ServiceState::Failed, Some(format!("Not kept · {why}")))),
    };
    let today = today(ctx);
    ctx.with_tx(|conn| {
        for (tab, guide) in &found {
            let builtin = TaskId::parse(tab);
            let which = item
                .checking
                .iter()
                .find(|(t, _)| Some(*t) == builtin)
                .map(|(_, w)| *w);
            if let (Some(task), Some(_)) = (builtin, which) {
                // Either answer clears the flag (GM-39.6).
                flags::unflag(conn, &item.organization, task)?;
            }
            let label = builtin.map(|t| t.label().to_owned()).unwrap_or_else(|| {
                item.own
                    .iter()
                    .find(|(id, _)| id == tab)
                    .map_or_else(|| tab.clone(), |(_, name)| name.clone())
            });
            let guide = match guide {
                FoundTask::Covered { sections, sources } => StoredGuide::Covered {
                    sections: sections.clone(),
                    sources: sources.clone(),
                },
                FoundTask::NotCovered => StoredGuide::NotCovered,
                FoundTask::Matches { sources } => {
                    still_matches(conn, &item.organization, builtin, which, sources, &today)?;
                    continue;
                }
            };
            store::keep_found(
                conn,
                &FoundGuide {
                    organization: item.organization.clone(),
                    task: tab.clone(),
                    label,
                    guide,
                    run,
                    found: today.clone(),
                    checked: None,
                },
            )?;
        }
        Ok(())
    })?;
    Ok((ServiceState::Done, None))
}

/// A check found a guide still matches: only its date and sources change,
/// with no "updated" note (GM-39.4).
fn still_matches(
    conn: &freeorbit_plugin_api::rusqlite::Connection,
    organization: &str,
    task: Option<TaskId>,
    which: Option<GuideWhich>,
    sources: &[crate::services::catalog::GuideSource],
    today: &str,
) -> Result<(), PluginError> {
    let Some(task) = task else {
        return Ok(());
    };
    match which {
        Some(GuideWhich::Ours) => {
            flags::keep_checked_ours(conn, organization, task, sources, today)
        }
        Some(GuideWhich::Found) => {
            store::recheck_found(conn, organization, task.id(), sources, today)
        }
        None => Ok(()),
    }
}
