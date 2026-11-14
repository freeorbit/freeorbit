# Downlink test data: prepare

Flows: Prepare
Covers: DR-02, DR-03, DR-04

The Prepare flow's branch from Uplink, with its matching and needs-a-contact path, is drawn in [../hand-over/](../hand-over.md). DR-02 (evidence) and DR-04 (outside input) are high risk. DR-04's typed fields have input classes, the formats' in [../formats.md](../formats.md). Both have edge-case fixtures for what only the flow shows. DR-03 is low.

| File | Holds |
| --- | --- |
| [data.md](data.md) | D19 where you live, D20 the list, D21 by hand; prepare's own journey states |
| [where.md](where.md) | Where you live: checks and edge cases |
| [list.md](list.md) | Search and pick from the list: checks |
| [by-hand.md](by-hand.md) | Adding a company by hand, and checking its fields: checks and the `company-name` input classes |
| [by-hand-match.md](by-hand-match.md) | Matching, editing, and removing a typed company: checks and edge cases |

## Rules

Prepare relies on these core and format rules: R-07, R-08, R-11, R-17, R-22, R-23, R-24, R-25, R-27, R-29, R-32, R-33, R-34, R-35, R-42, R-43, R-44, R-45, R-49, R-50, R-51, R-53, R-54, R-58, R-59, R-60, R-63, and R-110.


| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |

| R-64 | State | A where-I-live change fixture records each sent request's law, regulator, due date, and letter as sent before and after the change | DR-02 | 2026-11-14 |
| R-86 | State | Where I live is saved only when whole: DE needs a state, and a change that is cut off leaves the earlier value | DR-02 | 2026-11-14 |
| R-88 | Evidence and citations | Where-I-live fixtures hold a sent request, an unsent unedited letter, and an unsent edited letter with a canary, all at once, and assert each after every move | DR-02, DR-07 | 2026-11-14 |

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-104 or D-DR-051 to D-DR-054).
