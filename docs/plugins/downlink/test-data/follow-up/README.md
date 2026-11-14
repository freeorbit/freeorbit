# Downlink test data: follow up

Flows: Follow up
Covers: DR-12, DR-13, DR-14, DR-15

DR-13 is high risk (evidence) and has input classes and edge-case fixtures. DR-12, DR-14, and DR-15 have no Risk line: datasets and rules only. Data starts from `downlink-gb-in-flight` and `downlink-gb-closed-set` in [shared/states.md](../shared/states.md). Every dataset runs with AI off and no model (R-DR-29).

| File | Holds |
| --- | --- |
| [data.md](data.md) | DS-DR-28 and DS-DR-29; follow up's own journey states |
| [checks.md](checks.md) | Reminders: checks; complaints to the regulator: checks, input classes, and edge cases; close, reopen, and check again later: checks |

## Rules

The core rules apply, chiefly R-DR-06, R-DR-14, R-DR-18, R-DR-19, R-DR-25, R-DR-27, R-DR-34, and R-DR-36. R-DR-76 to R-DR-78 and R-DR-146 to R-DR-148 are accepted.


| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-DR-76 | Evidence and citations | Reminder and complaint checks assert each date and missing item by value from the request's history, never from the template | DR-12, DR-13 | 2026-11-14 |
| R-DR-77 | Evidence and citations | Complaint fixtures cover each mix of letters the plugin holds (request, reminders) and items I keep (reply), and assert which list each lands on | DR-13 | 2026-11-14 |
| R-DR-78 | Time | Check-date fixtures close an erasure on 2026-05-14 and expect 2026-11-14 by default; one check falls on today and one on tomorrow, and only today's is due | DR-15 | 2026-11-14 |
| R-DR-146 | Shipping | A `regulator-row` class test loads a test copy of a law row in place of the shipped rows, and never writes it into them | DR-13 | 2026-11-14 |
| R-DR-147 | Input shape | The regulator reference and reply notes have no length limit; they are tested at 500 characters and expected whole | DR-13 | 2026-11-14 |
| R-DR-148 | State | Move fixtures change where I live before a complaint starts.<br>• And after it is marked sent<br>• To a covered place, and to an uncovered country | DR-02, DR-13 | 2026-11-14 |

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-104 or D-DR-051 to D-DR-054).
