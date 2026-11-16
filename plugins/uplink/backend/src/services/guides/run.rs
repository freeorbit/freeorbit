//! A Guides run: one web task per ticked service, 3 at a time, never starting
//! one whose estimate would pass the cap (GM-37, D-GM-068). Stop lets what
//! started finish; nothing is retried on its own.

use std::sync::mpsc;

use freeorbit_plugin_api::{
    JobRun, PluginContext, PluginError, WebTaskError, WebTaskFailed, WebTaskReply,
};

use super::list::{lists, FindRow};
use super::reply::{check_reply, FoundTask, Subject};
use super::request::Request;
use super::store::{self, today, FoundGuide, RunState, ServiceState, StoredGuide};
use crate::services::catalog::{shipped, TaskId};
use crate::services::scan::load_visible;

pub const JOB_KIND: &str = "guides-run";
/// The cap's range, in cents (D-GM-120).
pub const MIN_CAP_CENTS: u32 = 10;
pub const MAX_CAP_CENTS: u32 = 10_000;
const AT_ONCE: usize = 3;

/// A run started, for the shell to say yes for and queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Started {
    pub run: i64,
    /// One web task per service, for the run's one yes (D-GM-119).
    pub tasks: u32,
}

/// Start a run of the ticked services within `cap_cents`. Nothing is sent
/// until the job runs.
pub fn start(ctx: &PluginContext, cap_cents: u32) -> Result<Started, PluginError> {
    if !(MIN_CAP_CENTS..=MAX_CAP_CENTS).contains(&cap_cents) {
        return Err(PluginError::Other("The cap takes $0.10 to $100.".into()));
    }
    let ticked: Vec<FindRow> = lists(ctx, shipped())?
        .find_new
        .into_iter()
        .filter(|r| r.ticked)
        .collect();
    if ticked.is_empty() {
        return Err(PluginError::Other("Tick a service to fetch first.".into()));
    }
    let services: Vec<(String, u32)> = ticked
        .iter()
        .map(|r| (r.organization.clone(), r.estimate_cents))
        .collect();
    let run = ctx.with_db(|conn| {
        store::stop_cut_runs(conn)?;
        let run = store::start_run(conn, &today(), cap_cents, &services)?;
        store::clear_ticks(conn)?;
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
    let queue = queue(ctx, &run)?;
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
                ),
                asked: find.tasks.clone(),
                estimate_cents: service.estimate_cents,
            }),
            _ => left_out(ctx, run.id, &service.organization, "It has a guide now.")?,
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
        let mut flying: Vec<usize> = Vec::new();
        loop {
            while ending.is_none() && !at_cap && flying.len() < AT_ONCE && next < queue.len() {
                if pause() || ctx.with_db(|c| store::stop_asked(c, run.id))? {
                    ending = Some(Ending::Stopped(None));
                    break;
                }
                let in_flight: u64 = flying
                    .iter()
                    .map(|i| u64::from(queue[*i].estimate_cents) * 10_000)
                    .sum();
                if spent + in_flight + u64::from(queue[next].estimate_cents) * 10_000 > cap_micros {
                    at_cap = true;
                    break;
                }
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
                let (send, task, index) = (send.clone(), item.request.task(), next);
                scope.spawn(move || {
                    let _ = send.send((index, ctx.web_task(&task)));
                });
                flying.push(next);
                next += 1;
            }
            if flying.is_empty() {
                break;
            }
            let Ok((index, answer)) = receive.recv() else {
                break;
            };
            flying.retain(|i| *i != index);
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
        let ticks: std::collections::BTreeMap<String, bool> = store::run(conn, Some(run))?
            .map(|r| r.services)
            .unwrap_or_default()
            .into_iter()
            .map(|s| (s.organization, s.state == ServiceState::Waiting))
            .collect();
        store::set_ticks(conn, &ticks)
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
    let subject = Subject {
        domains: &domains,
        asked: &item.asked,
        fetched: &reply.fetched,
    };
    let found = match check_reply(&reply.reply, subject) {
        Ok(found) => found,
        Err(why) => return Ok((ServiceState::Failed, Some(format!("Not kept · {why}")))),
    };
    let today = today();
    ctx.with_db(|conn| {
        for (task, guide) in &found {
            let guide = match guide {
                FoundTask::Covered { sections, sources } => StoredGuide::Covered {
                    sections: sections.clone(),
                    sources: sources.clone(),
                },
                FoundTask::NotCovered => StoredGuide::NotCovered,
            };
            store::keep_found(
                conn,
                &FoundGuide {
                    organization: item.organization.clone(),
                    task: *task,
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
