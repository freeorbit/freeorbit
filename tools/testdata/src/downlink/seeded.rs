//! Downlink journey states that hold many requests at once, for D8, D9,
//! D12 to D15: the spec's T, R, O, X, and D14 rows, seeded through plugin
//! calls with their dates, so a tester can open them instead of clicking
//! each one into being.

use downlink::{EventKind, RightId, SentBy};
use freeorbit_core::{Core, CoreError};
use freeorbit_downlink as downlink;

use super::scenarios::{fixed, live_in, own_company, DOWNLINK};
use crate::scenarios::Scenario;

pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "downlink-deadlines",
            about: "Deadline rows T1, T2, T6, T8, T15, and T18 from D8, under GDPR (Bavaria) and, for T8, UK GDPR. Rows dated after today wait for their own today (deadline-fixtures-loaded).",
            states: &["deadline-fixtures-loaded"],
            build: deadlines,
        },
        Scenario {
            name: "downlink-history-paths",
            about: "The UK, R1 to R9 from D9: acknowledged, ID asked, proof sent, extended within and past the law, answered in part and in full, refused, and the too-far reply (history-paths-loaded).",
            states: &[
                "history-paths-loaded",
                "waiting-on-id",
                "extended-beyond-law",
                "answered-in-part",
                "refused",
                "id-reply-sent",
            ],
            build: history_paths,
        },
        Scenario {
            name: "downlink-mixed-overview",
            about: "The UK, O1 to O12 from D12: three late, two due within seven days, the boundary, two not sent, one waiting on ID, two closed (due-within-seven-days).",
            states: &["due-within-seven-days"],
            build: mixed_overview,
        },
        Scenario {
            name: "downlink-export-ready",
            about: "The UK, export rows X1 to X13 from D13: quotes, commas, formula prefixes, scripts and emoji, 20,000-character letters, out-of-order events, and a request with three letters (export-ready).",
            states: &["export-ready"],
            build: export_ready,
        },
        Scenario {
            name: "downlink-remove-ready",
            about: "The UK, Bright Kettle with three requests (not sent, sent, closed) and canaries DLCANARY-D14-1 to -6, and Lumen Grocer with one (remove-ready).",
            states: &["remove-ready"],
            build: remove_ready,
        },
    ]
}

/// What the company did, or the user did in reply, as the spec lists it.
struct Mark<'a> {
    kind: EventKind,
    on: &'a str,
    note: &'a str,
    value: Option<&'a str>,
    ticks: &'a [u32],
    letter: Option<String>,
}

fn mark<'a>(kind: EventKind, on: &'a str) -> Mark<'a> {
    Mark {
        kind,
        on,
        note: "",
        value: None,
        ticks: &[],
        letter: None,
    }
}

/// One request, as far as the spec takes it. None leaves it not sent.
struct Request<'a> {
    rights: &'a [RightId],
    correction: &'a str,
    letter: Option<String>,
    sent: Option<(&'a str, SentBy)>,
    received: Option<&'a str>,
    marks: Vec<Mark<'a>>,
}

fn request<'a>(sent: &'a str) -> Request<'a> {
    Request {
        rights: &[RightId::Access],
        correction: "",
        letter: None,
        sent: Some((sent, SentBy::Email)),
        received: None,
        marks: Vec::new(),
    }
}

fn unsent<'a>() -> Request<'a> {
    Request {
        sent: None,
        ..request("")
    }
}

const TODAY: &str = super::scenarios::TODAY;

/// Add a company by hand with these details, and its requests. Returns the request ids.
fn company(
    core: &Core,
    name: &str,
    reference: &str,
    requests: Vec<Request<'_>>,
) -> Result<Vec<u32>, CoreError> {
    let slug: String = name
        .to_lowercase()
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect();
    let company = own_company(core, name, &format!("privacy@{slug}.test"))?;
    let ctx = core.context(DOWNLINK)?;
    let today = fixed(TODAY);
    let mut ids = Vec::new();
    for spec in requests {
        let start = spec.sent.map(|(on, _)| fixed(on)).unwrap_or(today);
        let id = downlink::start_request(&ctx, company, start)?;
        downlink::set_rights(&ctx, id, spec.rights, spec.correction, start)?;
        let details = downlink::Details {
            name: "Rhea Marlow".into(),
            account: "rhea.marlow@example.com".into(),
            reference: reference.into(),
        };
        downlink::set_details(&ctx, id, &details, start)?;
        if let Some(letter) = &spec.letter {
            downlink::set_letter(&ctx, id, Some(letter), start)?;
        }
        if let Some((on, by)) = spec.sent {
            downlink::mark_sent(&ctx, id, fixed(on), by, fixed(on))?;
            if let Some(received) = spec.received {
                downlink::set_dates(&ctx, id, fixed(on), Some(fixed(received)), today)?;
            }
        }
        for one in spec.marks {
            let letter = one.letter.or_else(|| {
                matches!(one.kind, EventKind::ReminderSent | EventKind::ComplaintSent)
                    .then(|| format!("SYNTHETIC: the letter as sent on {}", one.on))
            });
            let request_mark = downlink::RequestMark {
                kind: one.kind,
                on: fixed(one.on),
                note: one.note.into(),
                value: one.value.map(str::to_owned),
                ticks: one.ticks.to_vec(),
                letter,
            };
            downlink::mark(&ctx, id, &request_mark, today)?;
        }
        ids.push(id);
    }
    Ok(ids)
}

fn on_requests(core: &Core) -> Result<(), CoreError> {
    core.set_journey_place(DOWNLINK, "requests", "")?;
    Ok(())
}

/// D8. T8 is made under UK GDPR first, then the persona moves to Bavaria,
/// as `p-eu`, for the rest. A request keeps the law it was made under.
fn deadlines(core: &Core) -> Result<(), CoreError> {
    use EventKind::*;
    live_in(core, "GB", None)?;
    company(core, "Tern Outfitters", "", vec![request("2026-04-25")])?;
    let ctx = core.context(DOWNLINK)?;
    downlink::set_residence(&ctx, "DE", Some("DE-BY"))?;
    company(core, "Alder Books", "", vec![request("2026-04-08")])?;
    company(core, "Birch Telecom", "", vec![request("2026-01-31")])?;
    company(core, "Cedar Travel", "", vec![request("2026-03-29")])?;
    let mut extended = request("2026-01-31");
    extended.marks.push(Mark {
        value: Some("2026-04-30"),
        ..mark(Extended, "2026-02-20")
    });
    company(core, "Dune Insurance", "", vec![extended])?;
    let mut form = request("2026-04-08");
    form.sent = Some(("2026-04-08", SentBy::Form));
    form.received = Some("2026-04-10");
    company(core, "Elm Streaming", "", vec![form])?;
    on_requests(core)
}

/// D9, R1 to R9 under UK GDPR. Ticks count from 0 in the law's answer list.
fn history_paths(core: &Core) -> Result<(), CoreError> {
    use EventKind::*;
    live_in(core, "GB", None)?;
    let with = |sent: &'static str, marks: Vec<Mark<'static>>| Request {
        marks,
        ..request(sent)
    };
    company(
        core,
        "Halcyon Gym",
        "",
        vec![with(
            "2026-04-08",
            vec![Mark {
                note: "DLCANARY-D9-1",
                ..mark(Acknowledged, "2026-04-09")
            }],
        )],
    )?;
    company(
        core,
        "Lumen Ferry",
        "",
        vec![with("2026-03-02", vec![mark(IdAsked, "2026-03-09")])],
    )?;
    company(
        core,
        "Northwind Air",
        "",
        vec![with(
            "2026-03-02",
            vec![mark(IdAsked, "2026-03-09"), mark(ProofSent, "2026-03-20")],
        )],
    )?;
    company(
        core,
        "Parcelwise",
        "",
        vec![with(
            "2026-03-16",
            vec![Mark {
                value: Some("2026-06-12"),
                ..mark(Extended, "2026-04-01")
            }],
        )],
    )?;
    company(
        core,
        "Quay Freight",
        "",
        vec![with(
            "2026-03-16",
            vec![Mark {
                value: Some("2026-07-31"),
                ..mark(Extended, "2026-04-01")
            }],
        )],
    )?;
    company(
        core,
        "Kestrel Bank",
        "TEST-REF-88123",
        vec![with(
            "2026-04-01",
            vec![Mark {
                ticks: &[0, 1],
                ..mark(Answered, "2026-04-30")
            }],
        )],
    )?;
    company(
        core,
        "Rowan Health",
        "",
        vec![with(
            "2026-04-02",
            vec![Mark {
                ticks: &[0, 1, 2, 3, 4, 5],
                ..mark(Answered, "2026-05-02")
            }],
        )],
    )?;
    company(
        core,
        "Quillfeed",
        "",
        vec![with(
            "2026-04-01",
            vec![Mark {
                value: Some("SYNTHETIC: cannot identify you DLCANARY-D9-2"),
                ..mark(Refused, "2026-04-22")
            }],
        )],
    )?;
    company(
        core,
        "Sable Market",
        "",
        vec![with(
            "2026-03-02",
            vec![
                Mark {
                    note: "They asked for a passport scan. DLCANARY-D9-3",
                    ..mark(IdAsked, "2026-03-09")
                },
                mark(IdReplySent, "2026-03-12"),
            ],
        )],
    )?;
    on_requests(core)
}

/// D12, O1 to O12 under UK GDPR, on today `2026-05-14`.
fn mixed_overview(core: &Core) -> Result<(), CoreError> {
    use downlink::CloseOutcome;
    use EventKind::*;
    live_in(core, "GB", None)?;
    let with = |sent: &'static str, marks: Vec<Mark<'static>>| Request {
        marks,
        ..request(sent)
    };
    company(core, "Brightcart", "", vec![request("2026-03-30")])?;
    company(core, "Tallow & Co", "", vec![request("2026-04-08")])?;
    company(
        core,
        "Kestrel Bank",
        "",
        vec![with(
            "2026-04-01",
            vec![Mark {
                ticks: &[0, 1],
                ..mark(Answered, "2026-04-20")
            }],
        )],
    )?;
    company(core, "Northwind Air", "", vec![request("2026-04-20")])?;
    company(core, "Halcyon Gym", "", vec![request("2026-04-14")])?;
    company(core, "Parcelwise", "", vec![request("2026-04-21")])?;
    company(core, "Quillfeed", "", vec![request("2026-05-04")])?;
    company(core, "Hearthome Insurance", "", vec![unsent()])?;
    company(core, "Riverside Climbing", "", vec![unsent()])?;
    company(
        core,
        "Lumen Ferry",
        "",
        vec![with("2026-04-28", vec![mark(IdAsked, "2026-05-02")])],
    )?;
    let ctx = core.context(DOWNLINK)?;
    let done = company(
        core,
        "Fernway Hotels",
        "",
        vec![with(
            "2026-03-10",
            vec![Mark {
                ticks: &[0, 1, 2, 3, 4, 5],
                ..mark(Answered, "2026-04-02")
            }],
        )],
    )?;
    downlink::close(
        &ctx,
        done[0],
        CloseOutcome::Done,
        "",
        None,
        fixed("2026-04-03"),
    )?;
    let gave_up = company(core, "Quiet Pages", "", vec![request("2026-03-01")])?;
    downlink::close(
        &ctx,
        gave_up[0],
        CloseOutcome::GivenUp,
        "",
        None,
        fixed("2026-04-15"),
    )?;
    on_requests(core)
}

/// A letter of about `chars` characters, starting with `head`.
fn long_letter(head: &str, chars: usize) -> String {
    let mut text = format!("{head}\n");
    while text.chars().count() < chars {
        text.push_str("SYNTHETIC filler line for a long letter. ");
    }
    text
}

/// D13, X1 to X13 under UK GDPR. Every canary is DLCANARY-D13-<n>.
fn export_ready(core: &Core) -> Result<(), CoreError> {
    use downlink::CloseOutcome;
    use EventKind::*;
    live_in(core, "GB", None)?;
    let lettered = |sent: &'static str, letter: String| Request {
        letter: Some(letter),
        ..request(sent)
    };
    // X1, a multi-line letter with Greek, Arabic, emoji, combining marks, and mixed line ends.
    company(core, "Alder Books", "", vec![lettered("2026-04-01", "Dear team,\r\nΚαλημέρα. مرحبا. 🚀 Cafe\u{301}.\nPlease send a copy of my data.\r\nDLCANARY-D13-1".into())])?;
    // X2 and X3, a double quote and a comma in the name and the letter.
    company(
        core,
        "The \"Quoted\" Shop",
        "",
        vec![lettered(
            "2026-04-02",
            "I ask for \"a copy\", please. DLCANARY-D13-2".into(),
        )],
    )?;
    company(core, "Fern, Moss & Co", "", vec![request("2026-04-03")])?;
    // X4 to X7, each formula prefix: in a name, a correction, a reference, and a note.
    company(core, "=SUM(A1)", "", vec![request("2026-04-04")])?;
    company(
        core,
        "Plus Corner",
        "+44 TEST-REF",
        vec![request("2026-04-05")],
    )?;
    company(
        core,
        "Minus Labs",
        "",
        vec![Request {
            rights: &[RightId::Correction],
            correction: "-1 is my flat number. DLCANARY-D13-3",
            ..request("2026-04-06")
        }],
    )?;
    company(
        core,
        "At Home Goods",
        "",
        vec![Request {
            marks: vec![Mark {
                note: "@ they called me. DLCANARY-D13-4",
                ..mark(Acknowledged, "2026-04-08")
            }],
            ..request("2026-04-07")
        }],
    )?;
    // X8, a 20,000-character letter. X9, an event with an empty note.
    company(
        core,
        "Long Letter Ltd",
        "",
        vec![lettered(
            "2026-04-08",
            long_letter("DLCANARY-D13-5", 20_000),
        )],
    )?;
    company(
        core,
        "Quiet Note",
        "",
        vec![Request {
            marks: vec![mark(Acknowledged, "2026-04-10")],
            ..request("2026-04-09")
        }],
    )?;
    // X10, a closed request.
    let ctx = core.context(DOWNLINK)?;
    let closed = company(
        core,
        "Closed Case",
        "",
        vec![Request {
            marks: vec![Mark {
                ticks: &[0, 1, 2, 3, 4, 5],
                ..mark(Answered, "2026-04-20")
            }],
            ..request("2026-04-10")
        }],
    )?;
    downlink::close(
        &ctx,
        closed[0],
        CloseOutcome::Done,
        "DLCANARY-D13-6",
        None,
        fixed("2026-04-21"),
    )?;
    // X11, answered entered before acknowledged, and the sent date corrected last.
    let x11 = company(
        core,
        "Order Matters",
        "",
        vec![Request {
            marks: vec![
                Mark {
                    ticks: &[0, 1],
                    ..mark(Answered, "2026-04-25")
                },
                mark(Acknowledged, "2026-04-15"),
            ],
            ..request("2026-04-12")
        }],
    )?;
    downlink::set_dates(&ctx, x11[0], fixed("2026-04-11"), None, fixed(TODAY))?;
    // X12, two events on one day.
    company(
        core,
        "Same Day",
        "",
        vec![Request {
            marks: vec![
                mark(Acknowledged, "2026-04-20"),
                Mark {
                    ticks: &[0, 1],
                    ..mark(Answered, "2026-04-20")
                },
            ],
            ..request("2026-04-13")
        }],
    )?;
    // X13, a request letter, a reminder, and a complaint, each 20,000 characters.
    company(
        core,
        "Three Letters",
        "",
        vec![Request {
            letter: Some(long_letter("The request. DLCANARY-D13-7", 20_000)),
            marks: vec![
                Mark {
                    ticks: &[0, 1],
                    ..mark(Answered, "2026-04-10")
                },
                Mark {
                    letter: Some(long_letter("The reminder. DLCANARY-D13-8", 20_000)),
                    ..mark(ReminderSent, "2026-04-17")
                },
                Mark {
                    letter: Some(long_letter("The complaint. DLCANARY-D13-9", 20_000)),
                    value: Some("TEST-REG-30551"),
                    ..mark(ComplaintSent, "2026-05-01")
                },
            ],
            ..request("2026-03-30")
        }],
    )?;
    on_requests(core)
}

/// D14. Canaries 1 to 6 sit in a correction, letters, a note, the reference, and a closing note.
fn remove_ready(core: &Core) -> Result<(), CoreError> {
    use downlink::CloseOutcome;
    use EventKind::*;
    live_in(core, "GB", None)?;
    let ctx = core.context(DOWNLINK)?;
    let kettle = company(
        core,
        "Bright Kettle",
        "DLCANARY-D14-3",
        vec![
            Request {
                rights: &[RightId::Correction],
                correction: "My address is wrong. DLCANARY-D14-1",
                ..unsent()
            },
            Request {
                letter: Some("Please send a copy of my data. DLCANARY-D14-2".into()),
                marks: vec![Mark {
                    note: "They wrote back. DLCANARY-D14-4",
                    ..mark(Acknowledged, "2026-04-22")
                }],
                ..request("2026-04-20")
            },
            Request {
                letter: Some("Please send a copy of my data. DLCANARY-D14-5".into()),
                marks: vec![Mark {
                    ticks: &[0, 1, 2, 3, 4, 5],
                    ..mark(Answered, "2026-04-10")
                }],
                ..request("2026-03-20")
            },
        ],
    )?;
    downlink::close(
        &ctx,
        kettle[2],
        CloseOutcome::Done,
        "DLCANARY-D14-6",
        None,
        fixed("2026-04-11"),
    )?;
    company(core, "Lumen Grocer", "", vec![request("2026-04-25")])?;
    on_requests(core)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(name: &str) -> Vec<downlink::RequestRow> {
        let dir = tempfile::tempdir().unwrap();
        let core = crate::open(dir.path()).unwrap();
        let scenario = all().into_iter().find(|s| s.name == name).unwrap();
        (scenario.build)(&core).unwrap();
        downlink::requests(&core.context(DOWNLINK).unwrap(), fixed(TODAY)).unwrap()
    }

    #[test]
    fn each_seeded_state_holds_its_rows() {
        assert_eq!(rows("downlink-deadlines").len(), 6);
        let history = rows("downlink-history-paths");
        assert_eq!(history.len(), 9);
        assert!(history
            .iter()
            .any(|row| row.status == downlink::Status::WaitingOnId));
        let overview = rows("downlink-mixed-overview");
        assert_eq!(overview.len(), 12);
        // O3, answered in part past its due date, is what D12 checks in the app.
        assert!(overview
            .iter()
            .any(|row| row.status == downlink::Status::AnsweredInPart));
        assert_eq!(rows("downlink-export-ready").len(), 13);
        let remove = rows("downlink-remove-ready");
        assert_eq!(
            remove
                .iter()
                .filter(|row| row.company.name == "Bright Kettle")
                .count(),
            3
        );
        assert_eq!(remove.len(), 4);
    }

    #[test]
    fn the_export_rows_keep_their_canaries_and_formula_cells() {
        let dir = tempfile::tempdir().unwrap();
        let core = crate::open(dir.path()).unwrap();
        export_ready(&core).unwrap();
        let csv = downlink::export(&core.context(DOWNLINK).unwrap(), None, fixed(TODAY)).unwrap();
        for n in 1..=9 {
            assert!(csv.contains(&format!("DLCANARY-D13-{n}")), "canary {n}");
        }
        assert!(csv.contains("'=SUM(A1)"));
    }
}
