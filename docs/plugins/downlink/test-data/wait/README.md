# Downlink test data: wait

Flows: Wait
Covers: DR-09, DR-10, DR-11

All three are high risk (evidence, evidence, privacy), so each has input classes and edge-case fixtures. Dates follow `request-date` and notes follow `typed-text` in [formats.md](../formats.md#input-classes). Most data starts from `downlink-gb-in-flight` in [shared/states.md](../shared/states.md). Every dataset runs with AI off and no model (R-DR-29).

| File | Holds |
| --- | --- |
| [data.md](data.md) | DS-DR-25 to DS-DR-27; wait's own journey states |
| [due.md](due.md) | Due dates, days left, and late: checks, input classes, and edge cases |
| [events.md](events.md) | Recording what happened: checks, input classes, and edge cases |
| [proof.md](proof.md) | A request for proof of who I am: checks, input classes, and edge cases |

## Rules

The core rules apply, chiefly R-DR-03, R-DR-08, R-DR-21, R-DR-25, R-DR-36, R-DR-37, and R-DR-46 to R-DR-48. Wait's own rules are below.


| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-DR-72 | Time | Late fixtures sit on the due date and on the day after; a request is late only from the day after its due date | DR-01, DR-09 | 2026-11-14 |
| R-DR-73 | Time | Pause fixtures record in the manifest the due date after proof: a whole new period from the proof date, by the shipped row, with any earlier extension dropped | DR-11 | 2026-11-14 |
| R-DR-74 | Evidence and citations | Each event in a history fixture has its own date and a note canary numbered in date order, so order and undo are read from the canaries | DR-10 | 2026-11-14 |
| R-DR-75 | Never sent or stored | No Wait screen has a file input; after each proof fixture the canary scan finds no file and no ID-like value in plugin storage | DR-11 | 2026-11-14 |
| R-DR-89 | State | Undo goes back one change only. A second undo in a row is not offered until a new change is recorded | DR-10 | 2026-11-14 |
| R-DR-102 | State | Pause fixtures record in the manifest the status before the ID ask, and assert the request returns to it after proof | DR-11 | 2026-11-14 |

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-104 or D-DR-051 to D-DR-054).
