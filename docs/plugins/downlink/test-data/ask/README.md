# Downlink test data: ask

Flows: Ask
Covers: DR-06, DR-07, DR-08

DR-07 (privacy) and DR-08 (irreversible) are high risk, so they have edge-case fixtures. DR-06 has no Risk line: checks and rules only. Every dataset here runs with AI off and no model, and the assistant stub records zero calls (R-DR-29).

| File | Holds |
| --- | --- |
| [data.md](data.md) | DS-DR-23 and DS-DR-24; ask's own journey states |
| [checks.md](checks.md) | Choosing what to ask: checks; the letter and my details: checks, `my-details` input classes, and edge cases; sending and marking sent: checks and edge cases |

The format classes Ask relies on are in [formats.md](../formats.md).

## Rules

The core rules apply, chiefly R-DR-04, R-DR-06, R-DR-18, R-DR-19, R-DR-34, R-DR-36, R-DR-41, R-DR-50, and R-DR-60. Ask's own rules are below.


| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-DR-67 | Evidence and citations | Letter checks compare against the shipped template for the law and kinds:<br>• only the company, today, the due date, and my details are filled in<br>• no test asserts wording of its own | DR-06, DR-07 | 2026-11-14 |
| R-DR-68 | State | Details given to one company are offered to another as a choice, never filled in; that letter's fields stay blank until I pick | DR-07 | 2026-11-14 |
| R-DR-69 | Input shape | The 1,800-character draft limit is measured on the whole encoded `mailto:` URI; fixtures sit at 1,800 and 1,801, also with non-ASCII text, so encoded and typed lengths differ | DR-08 | 2026-11-14 |
| R-DR-70 | Stand-ins | The clipboard is a fake that records its text; an over-long draft asserts the whole letter is on it before the draft opens | DR-08 | 2026-11-14 |
| R-DR-71 | State | Kind-limit fixtures make a second request of a kind while the first is open, closed done, and closed given up; only the open one blocks | DR-06 | 2026-11-14 |
| R-DR-128 | Input shape | A detail I give for a letter is blank when it holds only white space.<br>• As DR-04 defines blank: the no-break space and other Unicode white space<br>• Zero-width marks are not blank | DR-07 | 2026-11-14 |

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-104 or D-DR-051 to D-DR-054).
