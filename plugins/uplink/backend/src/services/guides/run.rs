//! A Guides run: one web task per ticked service, 3 at a time, never starting
//! one whose estimate would pass the cap (GM-37, D-GM-068). Stop lets what
//! started finish; nothing is retried on its own.

use std::collections::BTreeMap;
use std::num::NonZeroU64;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Duration;

use freeorbit_plugin_api::{
    JobRun, PluginContext, PluginError, WebTask, WebTaskError, WebTaskFailed, WebTaskReply,
};

use super::check::{check_rows, Current};
use super::list::{lists, ticked, FindRow, Reads};
use super::reply::{check_reply, FoundTask, Subject};
use super::request::Request;
use super::store::{self, RunKind, RunState, ServiceState};
use crate::services::catalog::{shipped, TaskId};
use crate::services::guide_store::flags::{self, GuideWhich};
use crate::services::guide_store::found::{
    keep_found, recheck_found, tab_label, FoundGuide, StoredGuide,
};
use crate::services::guide_store::today;
use crate::services::scan::FoundService;

pub const JOB_KIND: &str = "guides-run";
/// The cap's range, in cents (D-GM-120).
pub const MIN_CAP_CENTS: u32 = 10;
pub const MAX_CAP_CENTS: u32 = 10_000;
const AT_ONCE: usize = 3;
/// How often a run waiting on its web tasks looks for a pause (PERF-044).
const PAUSE_POLL: Duration = Duration::from_millis(250);
/// The most one service's web task may cost, in millionths of a dollar. Each
/// running web task holds its limit against the cap, so a run never passes
/// it (SEC-098).
const WEB_TASK_LIMIT_MICROS: u64 = 500_000;

/// A run started, for the shell to say yes for and queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Started {
    pub run: i64,
    /// One web task per service, for the run's one yes (D-GM-119).
    pub web_tasks: u32,
}

/// Start a run of either kind within `cap_cents`: its ticked rows, each with
/// its estimate, and the ticks reset so the next list ticks afresh (GM-36.3,
/// GM-39.3). Nothing is sent until the job runs.
pub fn start(ctx: &PluginContext, kind: RunKind, cap_cents: u32) -> Result<Started, PluginError> {
    if !(MIN_CAP_CENTS..=MAX_CAP_CENTS).contains(&cap_cents) {
        return Err(PluginError::Other("The cap takes $0.10 to $100.".into()));
    }
    let reads = Reads::read(ctx)?;
    let services = match kind {
        RunKind::Find => ticked(&lists(ctx, shipped(), &reads)?.find_new),
        RunKind::Check => ticked(
            check_rows(ctx, shipped(), &reads)?
                .iter()
                .map(|(row, _)| row),
        ),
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
        web_tasks: services.len() as u32,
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

/// One kind's step for a waiting service and its estimate: the service as it
/// will be sent, or None when its row is gone from the list.
type Step = dyn Fn(&FoundService, u32) -> Option<Next>;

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

/// The waiting services as they will be sent, in order. One whose row is
/// gone from its list (it has a guide now, or is not stale now), or that has
/// no domains to read on, is left out with the reason (GM-37.10).
fn queue(ctx: &PluginContext, run: &store::Run) -> Result<Vec<Next>, PluginError> {
    let reads = Reads::read(ctx)?;
    let step: Box<Step> = match run.kind {
        // Each list keyed by service, so a waiting one is found at once
        // (PERF-042).
        RunKind::Find => {
            let listed: BTreeMap<String, FindRow> = lists(ctx, shipped(), &reads)?
                .find_new
                .into_iter()
                .map(|row| (row.organization.clone(), row))
                .collect();
            Box::new(move |row, estimate_cents| {
                let find = listed.get(&row.organization)?;
                Some(Next {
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
                    estimate_cents,
                })
            })
        }
        RunKind::Check => {
            let listed: BTreeMap<String, Vec<Current>> = check_rows(ctx, shipped(), &reads)?
                .into_iter()
                .map(|(row, current)| (row.organization, current))
                .collect();
            Box::new(move |row, estimate_cents| {
                let current = listed.get(&row.organization)?;
                Some(Next {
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
                    estimate_cents,
                })
            })
        }
    };
    let gone = match run.kind {
        RunKind::Find => "It has a guide now.",
        RunKind::Check => "It is not stale now.",
    };
    let mut queue = Vec::new();
    for service in run
        .services
        .iter()
        .filter(|s| s.state == ServiceState::Waiting)
    {
        let row = reads.service(&service.organization);
        let next = row.and_then(|row| step(row, service.estimate_cents).map(|next| (row, next)));
        match next {
            Some((row, _)) if row.added => left_out(
                ctx,
                run.id,
                &service.organization,
                "It has no domains to read help pages on.",
            )?,
            Some((_, next)) => queue.push(next),
            None => left_out(ctx, run.id, &service.organization, gone)?,
        }
    }
    Ok(queue)
}

/// Send the queue 3 at a time, never starting a service whose estimate would
/// take the spend past the cap (GM-37.5). A failed web task's cost counts too
/// (SEC-097). Returns how the run ended early, if it did, and whether the cap
/// stopped it.
fn send_all(
    ctx: &PluginContext,
    run: &store::Run,
    queue: &[Next],
    pause: &mut dyn FnMut() -> bool,
) -> Result<(Option<Ending>, bool), PluginError> {
    let mut sending = Sending {
        queue,
        total: run.services.len() as u64,
        cap_micros: u64::from(run.cap_cents) * 10_000,
        spent: run.spent_micros,
        ending: None,
        at_cap: false,
        done: (run.services.len() - queue.len()) as u64,
        next: 0,
        flying: Vec::new(),
    };
    // Set by a pause, so the web tasks running end at once and the job
    // stops within core's wait for it, not after their rounds (PERF-044).
    let stop = AtomicBool::new(false);
    std::thread::scope(|scope| -> Result<(), PluginError> {
        let (send, receive) = mpsc::channel::<(usize, Result<WebTaskReply, WebTaskFailed>)>();
        loop {
            while let Some((index, web_task)) = sending.start_next(ctx, run, pause)? {
                let send = send.clone();
                let stop = &stop;
                scope.spawn(move || {
                    let _ = send.send((index, ctx.web_task(&web_task, stop)));
                });
            }
            if sending.flying.is_empty() {
                break;
            }
            let (index, answer) = match receive.recv_timeout(PAUSE_POLL) {
                Ok(answered) => answered,
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    if !stop.load(Ordering::Relaxed) && pause() {
                        stop.store(true, Ordering::Relaxed);
                        sending.ending = Some(Ending::Stopped(None));
                    }
                    continue;
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            };
            sending.answered(ctx, run, index, answer)?;
        }
        Ok(())
    })?;
    Ok((sending.ending, sending.at_cap))
}

/// A run's sending, between one answer and the next.
struct Sending<'q> {
    queue: &'q [Next],
    total: u64,
    cap_micros: u64,
    spent: u64,
    ending: Option<Ending>,
    at_cap: bool,
    done: u64,
    /// The next service in the queue to start.
    next: usize,
    /// Each running web task, with the limit it holds against the cap.
    flying: Vec<(usize, u64)>,
}

impl Sending<'_> {
    /// The next service's web task, marked searching, with its share of the
    /// cap; or None when none may start now: 3 running, the queue done, a
    /// stop or pause asked, or the cap reached (GM-37.5, SEC-098).
    fn start_next(
        &mut self,
        ctx: &PluginContext,
        run: &store::Run,
        pause: &mut dyn FnMut() -> bool,
    ) -> Result<Option<(usize, WebTask)>, PluginError> {
        if self.ending.is_some()
            || self.at_cap
            || self.flying.len() >= AT_ONCE
            || self.next >= self.queue.len()
        {
            return Ok(None);
        }
        if pause() || ctx.with_db(|c| store::stop_asked(c, run.id))? {
            self.ending = Some(Ending::Stopped(None));
            return Ok(None);
        }
        let item = &self.queue[self.next];
        let held: u64 = self.flying.iter().map(|(_, limit)| limit).sum();
        let left = self.cap_micros.saturating_sub(self.spent + held);
        let share = NonZeroU64::new(left.min(WEB_TASK_LIMIT_MICROS))
            .filter(|_| left >= u64::from(item.estimate_cents) * 10_000);
        let Some(share) = share else {
            // Wait for a running web task to give back what it did not use;
            // with none running, the next would pass the cap (GM-37.5).
            self.at_cap = self.flying.is_empty();
            return Ok(None);
        };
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
        let index = self.next;
        self.flying.push((index, share.get()));
        self.next += 1;
        Ok(Some((index, item.request.web_task(share))))
    }

    /// Keep one service's answer, count its cost, and say how the run ends
    /// if the answer ends it.
    fn answered(
        &mut self,
        ctx: &PluginContext,
        run: &store::Run,
        index: usize,
        answer: Result<WebTaskReply, WebTaskFailed>,
    ) -> Result<(), PluginError> {
        self.flying.retain(|(i, _)| *i != index);
        let queue = self.queue;
        let item = &queue[index];
        if let Err(WebTaskFailed {
            error: WebTaskError::OverShare(_),
            ..
        }) = &answer
        {
            // Core sent nothing: the service waits, ticked, and the run
            // starts nothing more, as at the cap (GM-37.13, SEC-098).
            self.at_cap = true;
            return ctx.with_db(|c| {
                store::set_service(
                    c,
                    run.id,
                    &item.organization,
                    ServiceState::Waiting,
                    None,
                    0,
                )
            });
        }
        self.done += 1;
        let cost = match &answer {
            Ok(reply) => reply.cost_micros,
            Err(failed) => failed.cost_micros,
        };
        self.spent += cost;
        let (state, reason, ended) = outcome(ctx, run.id, item, answer)?;
        if ended.is_some() {
            self.ending = ended;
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
        progress(ctx, self.done, self.total, self.spent, run.cap_cents);
        Ok(())
    }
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
            error: WebTaskError::Service(words) | WebTaskError::OverShare(words),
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
            let own_name = item
                .own
                .iter()
                .find(|(id, _)| id == tab)
                .map(|(_, name)| name.clone());
            let label = tab_label(tab, own_name).unwrap_or_else(|| tab.clone());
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
            keep_found(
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
        Some(GuideWhich::Found) => recheck_found(conn, organization, task.id(), sources, today),
        None => Ok(()),
    }
}
