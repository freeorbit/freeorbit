//! The size profiles of `shared/sizes.md`: a plan of companies, requests,
//! and history events for `p-uk`, spread by status, lateness, kind, and
//! channel from the seed. The same seed gives the same plan, its manifest,
//! and the same state. At medium and up a quarter of the companies came
//! from Uplink, over two hand-over days.

use std::collections::BTreeMap;

use freeorbit_core::{Core, CoreError};
use freeorbit_downlink as downlink;
use freeorbit_plugin_api::{HandoverFields, Plugin};
use serde_json::{json, Value};

use downlink::{CloseOutcome, Date, EventKind, RightId, SentBy};

use super::{companies, day, other, Persona, DOWNLINK, P_UK, TIME_ZONE, TODAY};
use crate::Rng;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Profile {
    Empty,
    Small,
    Medium,
    Large,
}

impl Profile {
    pub const ALL: [Profile; 4] = [
        Profile::Empty,
        Profile::Small,
        Profile::Medium,
        Profile::Large,
    ];

    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.name() == name)
    }

    pub fn name(self) -> &'static str {
        match self {
            Profile::Empty => "empty",
            Profile::Small => "small",
            Profile::Medium => "medium",
            Profile::Large => "large",
        }
    }

    /// Companies, requests, history events, list entries, and the Uplink payload's services.
    pub fn counts(self) -> (usize, usize, usize, usize, usize) {
        match self {
            Profile::Empty => (0, 0, 0, 30, 0),
            Profile::Small => (12, 16, 60, 30, 0),
            Profile::Medium => (60, 90, 450, 300, 40),
            Profile::Large => (500, 1200, 10_000, 5000, 400),
        }
    }
}

/// Where a planned request ends up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Planned {
    NotSent,
    Sent,
    Acknowledged,
    WaitingOnId,
    Extended,
    AnsweredInFull,
    AnsweredInPart,
    Refused,
    ClosedDone,
    ClosedGivenUp,
}

/// The status spread of `sizes.md`, in percent.
const STATUS: [(Planned, u32); 10] = [
    (Planned::NotSent, 15),
    (Planned::Sent, 20),
    (Planned::Acknowledged, 10),
    (Planned::WaitingOnId, 5),
    (Planned::Extended, 5),
    (Planned::AnsweredInFull, 10),
    (Planned::AnsweredInPart, 10),
    (Planned::Refused, 5),
    (Planned::ClosedDone, 15),
    (Planned::ClosedGivenUp, 5),
];
const KIND: [u32; 5] = [50, 20, 15, 5, 10];
const CHANNEL: [u32; 3] = [60, 30, 10];
const KINDS: [&[RightId]; 5] = [
    &[RightId::Access],
    &[RightId::Erasure],
    &[RightId::Objection],
    &[RightId::Correction],
    &[RightId::Access, RightId::Erasure],
];
const CHANNELS: [SentBy; 3] = [SentBy::Email, SentBy::Form, SentBy::Post];
/// The two days Uplink handed companies over, at medium and up.
pub const HANDOVER_DAYS: [&str; 2] = ["2025-11-03", "2025-12-01"];

/// `n` items split by `shares`, largest remainder first, as a shuffled list of indexes.
fn spread(n: usize, shares: &[u32], rng: &mut Rng) -> Vec<usize> {
    let total: u32 = shares.iter().sum();
    let mut counts: Vec<usize> = shares
        .iter()
        .map(|s| n * *s as usize / total as usize)
        .collect();
    let mut order: Vec<usize> = (0..shares.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse((n * shares[i] as usize) % total as usize));
    let mut left = n - counts.iter().sum::<usize>();
    for i in order.into_iter().cycle() {
        if left == 0 {
            break;
        }
        counts[i] += 1;
        left -= 1;
    }
    let mut out: Vec<usize> = counts
        .iter()
        .enumerate()
        .flat_map(|(i, c)| std::iter::repeat_n(i, *c))
        .collect();
    for i in (1..out.len()).rev() {
        out.swap(i, rng.below(i as u64 + 1) as usize);
    }
    out
}

pub struct PlanCompany {
    pub name: String,
    pub host: String,
    /// The hand-over day it came from Uplink, if it did.
    pub uplink: Option<&'static str>,
}

pub struct PlanEvent {
    pub kind: EventKind,
    pub on: Date,
    pub value: Option<String>,
    /// For Answered: the ticks, or None for every item.
    pub ticks: Option<Vec<u32>>,
}

pub struct PlanRequest {
    pub company: usize,
    pub rights: &'static [RightId],
    pub by: SentBy,
    pub status: Planned,
    pub late: bool,
    pub sent: Option<Date>,
    pub events: Vec<PlanEvent>,
    pub close: Option<(CloseOutcome, Date, Option<Date>)>,
    /// A letter of this many characters in my own words, for the long ones.
    pub letter_chars: Option<usize>,
}

pub struct Plan {
    pub profile: Profile,
    pub seed: u64,
    pub companies: Vec<PlanCompany>,
    pub requests: Vec<PlanRequest>,
}

fn between(rng: &mut Rng, from: &str, to: &str) -> Date {
    let (from, to) = (day(from), day(to));
    from.add_days(rng.below(from.days_until(to) as u64 + 1) as i64)
}

fn ev(kind: EventKind, on: Date) -> PlanEvent {
    PlanEvent {
        kind,
        on: on.min(day(TODAY)),
        value: None,
        ticks: None,
    }
}

/// The sent day and history of one request, by where it ends up.
fn history(status: Planned, late: bool, rng: &mut Rng) -> (Option<Date>, Vec<PlanEvent>) {
    use EventKind::*;
    let sent = match (status, late) {
        (Planned::NotSent, _) => return (None, Vec::new()),
        (Planned::Sent | Planned::Acknowledged, true) => between(rng, "2026-01-05", "2026-03-31"),
        (Planned::Sent | Planned::Acknowledged, false) => between(rng, "2026-04-16", "2026-05-12"),
        (Planned::Extended, true) => between(rng, "2026-01-05", "2026-02-10"),
        (Planned::Extended, false) => between(rng, "2026-03-20", "2026-04-10"),
        (Planned::WaitingOnId, _) => between(rng, "2026-03-01", "2026-04-20"),
        (Planned::ClosedDone | Planned::ClosedGivenUp, _) => {
            between(rng, "2025-12-02", "2026-02-15")
        }
        _ => between(rng, "2026-02-01", "2026-04-10"),
    };
    let ack = ev(Acknowledged, sent.add_days(2));
    let mut events = match status {
        Planned::Sent => Vec::new(),
        Planned::Acknowledged => vec![ack],
        Planned::WaitingOnId => vec![ack, ev(IdAsked, sent.add_days(5))],
        Planned::Extended => {
            let value = if late {
                sent.add_months(2)
            } else {
                sent.add_months(2).add_days(20)
            };
            let mut extended = ev(Extended, sent.add_days(10));
            extended.value = Some(value.to_string());
            vec![ack, extended]
        }
        Planned::AnsweredInFull | Planned::ClosedDone => vec![ack, ev(Answered, sent.add_days(20))],
        Planned::AnsweredInPart => {
            let mut part = ev(Answered, sent.add_days(20));
            part.ticks = Some(Vec::new());
            vec![ack, part, ev(ReminderSent, sent.add_days(25))]
        }
        Planned::Refused => {
            let mut refused = ev(Refused, sent.add_days(15));
            refused.value = Some("SYNTHETIC: they say they cannot find me".into());
            vec![ack, refused]
        }
        Planned::ClosedGivenUp => vec![ack],
        Planned::NotSent => unreachable!("returned above"),
    };
    if status == Planned::Sent && late && rng.chance(0.5) {
        events.push(ev(ReminderSent, sent.add_months(1).add_days(5)));
    }
    (Some(sent), events)
}

/// The plan for a profile, from the seed.
pub fn plan(profile: Profile, seed: u64) -> Plan {
    let (n_companies, n_requests, n_events, _, _) = profile.counts();
    let mut rng = Rng::new(seed ^ 0x006d_6978);
    let names = companies::generated(n_companies, seed ^ 0x006d_6978);
    let uplink_every = if profile >= Profile::Medium { 4 } else { 0 };
    let companies: Vec<PlanCompany> = names
        .into_iter()
        .enumerate()
        .map(|(n, listed)| PlanCompany {
            host: listed.slug.trim_start_matches("t-").to_owned(),
            name: listed.name,
            uplink: (uplink_every > 0 && n % uplink_every == 0).then(|| HANDOVER_DAYS[n % 8 / 4]),
        })
        .collect();
    let statuses = spread(n_requests, &STATUS.map(|(_, s)| s), &mut rng);
    let kinds = spread(n_requests, &KIND, &mut rng);
    let channels = spread(n_requests, &CHANNEL, &mut rng);
    let mut requests = Vec::with_capacity(n_requests);
    let mut asked: Vec<Vec<RightId>> = vec![Vec::new(); n_companies];
    let mut checks = 0;
    for n in 0..n_requests {
        let status = STATUS[statuses[n]].0;
        let can_be_late = matches!(
            status,
            Planned::Sent | Planned::Acknowledged | Planned::Extended
        );
        let late = can_be_late && rng.chance(0.3);
        let (sent, events) = history(status, late, &mut rng);
        let mut close = match status {
            Planned::ClosedDone => {
                let on = sent.map_or(day(TODAY), |s| s.add_days(22));
                let erasure = KINDS[kinds[n]].contains(&RightId::Erasure);
                let check = (erasure && rng.below(4) == 0).then(|| {
                    checks += 1;
                    if checks == 1 {
                        day(TODAY)
                    } else {
                        downlink::default_check(on)
                    }
                });
                Some((CloseOutcome::Done, on, check))
            }
            Planned::ClosedGivenUp => Some((
                CloseOutcome::GivenUp,
                sent.map_or(day(TODAY), |s| s.add_days(45)),
                None,
            )),
            _ => None,
        };
        let letter_chars =
            (profile == Profile::Large && n % 100 == 7).then(|| 2000 + rng.below(18_001) as usize);
        let mut rights = KINDS[kinds[n]];
        let company = if n < n_companies {
            n
        } else {
            // One open request per kind per company (DR-06): from a random
            // start, the first company with no open request of these kinds.
            let start = rng.below(n_companies as u64) as usize;
            let free =
                |pick: usize, rights: &[RightId]| !rights.iter().any(|k| asked[pick].contains(k));
            match (0..n_companies)
                .map(|step| (start + step) % n_companies)
                .find(|&pick| free(pick, rights))
            {
                Some(pick) => pick,
                // None has these kinds free: the first company with any kind
                // free asks that kind; with none at all, it is given up.
                None => match (0..n_companies)
                    .map(|step| (start + step) % n_companies)
                    .find_map(|pick| {
                        KINDS
                            .into_iter()
                            .find(|kind| free(pick, kind))
                            .map(|kind| (pick, kind))
                    }) {
                    Some((pick, kind)) => {
                        rights = kind;
                        pick
                    }
                    None => {
                        close = Some((
                            CloseOutcome::GivenUp,
                            sent.map_or(day(TODAY), |s| s.add_days(45)),
                            None,
                        ));
                        start
                    }
                },
            }
        };
        // A closed request frees its kinds for a later one.
        if close.is_none() {
            asked[company].extend_from_slice(rights);
        }
        requests.push(PlanRequest {
            company,
            rights,
            by: CHANNELS[channels[n]],
            status,
            late,
            sent,
            events,
            close,
            letter_chars,
        });
    }
    let mut plan = Plan {
        profile,
        seed,
        companies,
        requests,
    };
    pad_events(&mut plan, n_events, &mut rng);
    plan
}

/// Stored history events: each mark and each close.
pub fn event_count(plan: &Plan) -> usize {
    plan.requests
        .iter()
        .map(|r| r.events.len() + usize::from(r.close.is_some()))
        .sum()
}

/// Add acknowledgements on their first one's day, which leave the status
/// as it is, until the plan holds the profile's count of events.
fn pad_events(plan: &mut Plan, target: usize, rng: &mut Rng) {
    let open: Vec<usize> = (0..plan.requests.len())
        .filter(|&n| {
            plan.requests[n].events.first().map(|e| e.kind) == Some(EventKind::Acknowledged)
        })
        .collect();
    let mut have = event_count(plan);
    while have < target && !open.is_empty() {
        let n = open[rng.below(open.len() as u64) as usize];
        let on = plan.requests[n].events[0].on;
        plan.requests[n]
            .events
            .insert(1, ev(EventKind::Acknowledged, on));
        have += 1;
    }
}

/// The due date and lateness the shipped UK row gives a planned request.
fn expected_due(request: &PlanRequest) -> Option<(Date, bool)> {
    let law = downlink::shipped_laws().law_for("GB")?;
    let sent = request.sent?;
    let received = match request.by {
        SentBy::Post => sent.add_days(i64::from(law.rule.post_days)),
        SentBy::Email | SentBy::Form => sent,
    };
    let cap = downlink::due_date(received, law.rule.months + law.rule.extension_months);
    let mut due = Some(downlink::due_date(received, law.rule.months));
    for event in &request.events {
        match event.kind {
            EventKind::IdAsked => due = None,
            EventKind::Extended => {
                due = event.value.as_deref().map(|v| day(v).min(cap));
            }
            _ => {}
        }
    }
    let due = due?;
    let owes = matches!(
        request.status,
        Planned::Sent | Planned::Acknowledged | Planned::Extended | Planned::AnsweredInPart
    );
    Some((due, owes && due < day(TODAY)))
}

fn status_name(status: Planned) -> &'static str {
    match status {
        Planned::NotSent => "not-sent",
        Planned::Sent => "sent",
        Planned::Acknowledged => "acknowledged",
        Planned::WaitingOnId => "waiting-on-id",
        Planned::Extended => "extended",
        Planned::AnsweredInFull => "answered-in-full",
        Planned::AnsweredInPart => "answered-in-part",
        Planned::Refused => "refused",
        Planned::ClosedDone => "closed-done",
        Planned::ClosedGivenUp => "closed-given-up",
    }
}

/// The profile's manifest: the persona, each company and request with its
/// dates, due date, and history, and the counts (R-DR-16, R-DR-24, R-DR-47).
pub fn manifest(plan: &Plan) -> Value {
    let (_, _, _, list, payload) = plan.profile.counts();
    let mut by_status = BTreeMap::new();
    for r in &plan.requests {
        *by_status.entry(status_name(r.status)).or_insert(0) += 1;
    }
    let requests: Vec<Value> = plan
        .requests
        .iter()
        .map(|r| {
            let due = expected_due(r);
            json!({
                "company": plan.companies[r.company].name,
                "rights": r.rights.iter().map(|k| k.as_str()).collect::<Vec<_>>(),
                "by": format!("{:?}", r.by).to_lowercase(),
                "status": status_name(r.status),
                "sent": r.sent.map(|d| d.to_string()),
                "due": due.map(|(d, _)| d.to_string()),
                "late": due.is_some_and(|(_, late)| late),
                "events": r.events.iter().map(|e| json!({
                    "kind": format!("{:?}", e.kind),
                    "on": e.on.to_string(),
                    "value": e.value,
                })).collect::<Vec<_>>(),
                "closed": r.close.map(|(o, on, check)| json!({
                    "outcome": format!("{o:?}"), "on": on.to_string(),
                    "check": check.map(|d| d.to_string()),
                })),
                "letter_chars": r.letter_chars,
            })
        })
        .collect();
    json!({
        "profile": plan.profile.name(),
        "seed": plan.seed,
        "today": TODAY,
        "time_zone": TIME_ZONE,
        "persona": P_UK.id,
        "counts": {
            "companies": plan.companies.len(),
            "requests": plan.requests.len(),
            "events": event_count(plan),
            "list_entries": list,
            "uplink_payload": payload,
            "by_status": by_status,
        },
        "companies": plan.companies.iter().map(|c| json!({
            "name": c.name, "email": format!("privacy@{}.test", c.host),
            "from_uplink": c.uplink,
        })).collect::<Vec<_>>(),
        "requests": requests,
    })
}

/// Put a plan's companies on my list: the Uplink ones through the hand-over,
/// then given a contact, and the rest added by hand. Returns their ids.
fn put_companies(core: &Core, plan: &Plan) -> Result<Vec<u32>, CoreError> {
    let ctx = core.context(DOWNLINK)?;
    for handover_day in HANDOVER_DAYS {
        let items: Vec<HandoverFields> = plan
            .companies
            .iter()
            .filter(|c| c.uplink == Some(handover_day))
            .map(|c| {
                BTreeMap::from([
                    ("name".to_owned(), vec![c.name.clone()]),
                    ("domains".to_owned(), vec![format!("{}.test", c.host)]),
                ])
            })
            .collect();
        if !items.is_empty() {
            downlink::Downlink::new().handover_receive(
                &ctx,
                "services",
                "uplink",
                handover_day,
                &items,
            )?;
        }
    }
    let mine = downlink::my_companies(&ctx)?;
    let mut ids = Vec::with_capacity(plan.companies.len());
    for c in &plan.companies {
        let email = format!("privacy@{}.test", c.host);
        let form = format!("https://{}.test/privacy", c.host);
        let postal = format!("{}, 1 Test Road, Leeds ZZ99 9TT", c.name);
        let id = match mine.iter().find(|m| m.name == c.name) {
            Some(found) if found.editable => {
                let own = downlink::OwnCompany {
                    name: c.name.clone(),
                    email,
                    form,
                    postal,
                };
                downlink::save_own(&ctx, Some(found.id), &own, day(TODAY))?;
                found.id
            }
            Some(found) => found.id,
            None => super::add_own(core, &c.name, &email, &form, &postal)?,
        };
        ids.push(id);
    }
    Ok(ids)
}

/// Build a plan into the app for `persona`, on the Requests list.
pub fn build(core: &Core, plan: &Plan, persona: &Persona) -> Result<(), CoreError> {
    super::live_as(core, persona)?;
    let ids = put_companies(core, plan)?;
    let ctx = core.context(DOWNLINK)?;
    let today = day(TODAY);
    for (n, r) in plan.requests.iter().enumerate() {
        let written = r.sent.unwrap_or(today);
        let id = downlink::start_request(&ctx, ids[r.company], written)?;
        let correction = if r.rights.contains(&RightId::Correction) {
            "SYNTHETIC: my postcode is wrong; it should be ZZ99 3RM"
        } else {
            ""
        };
        downlink::set_rights(&ctx, id, r.rights, correction, written)?;
        downlink::set_details(&ctx, id, &super::details(persona), written)?;
        if let Some(chars) = r.letter_chars {
            let letter = super::long_text(&format!("SYNTHETIC long letter {n}"), chars);
            downlink::set_letter(&ctx, id, Some(&letter), written)?;
        }
        let Some(sent) = r.sent else { continue };
        downlink::mark_sent(&ctx, id, sent, r.by, today)?;
        for e in &r.events {
            let ticks = match &e.ticks {
                Some(ticks) => ticks.clone(),
                None if e.kind == EventKind::Answered => (0..10).collect(),
                None => Vec::new(),
            };
            let letter = matches!(e.kind, EventKind::ReminderSent | EventKind::ComplaintSent)
                .then(|| format!("SYNTHETIC: the letter as sent on {}", e.on));
            let mark = downlink::RequestMark {
                kind: e.kind,
                on: e.on,
                note: String::new(),
                value: e.value.clone(),
                ticks,
                letter,
            };
            // An extension as of its own day, as the user entered it then (DR-10).
            let as_of = if mark.kind == EventKind::Extended {
                mark.on
            } else {
                today
            };
            downlink::mark(&ctx, id, &mark, as_of)
                .map_err(|err| other(format!("request {n}, {:?}: {err}", e.kind)))?;
        }
        if let Some((outcome, on, check)) = r.close {
            downlink::close(&ctx, id, outcome, "", check, on)?;
        }
    }
    super::on_requests(core)
}

/// A profile's state, built from the spec's seed for `p-uk`.
pub fn build_profile(core: &Core, profile: Profile) -> Result<(), CoreError> {
    build(core, &plan(profile, super::SEED), &P_UK)
}

/// The profile's Uplink payload of DS-DR-22: invented services on `.test`, half on a subdomain.
pub fn payload(profile: Profile, seed: u64) -> Value {
    let (_, _, _, _, count) = profile.counts();
    let services: Vec<Value> = companies::generated(count, seed ^ 0x0070_6179)
        .into_iter()
        .enumerate()
        .map(|(n, c)| {
            let host = c.slug.trim_start_matches("t-").to_owned();
            let domain = if n % 2 == 0 {
                format!("{host}.test")
            } else {
                format!("mail.{host}.test")
            };
            json!({ "name": [format!("{} Online", c.name)], "domains": [domain] })
        })
        .collect();
    json!({ "profile": profile.name(), "seed": seed, "kind": "services", "from": "uplink", "services": services })
}
