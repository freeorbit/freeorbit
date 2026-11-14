# Downlink test data: prepare

Flows: Prepare
Covers: DR-02, DR-03, DR-04

The Prepare flow's branch from Uplink, with its matching and needs-a-contact path, is drawn in [../hand-over/](../hand-over.md). DR-02 (evidence) and DR-04 (outside input) are high risk. DR-04's typed fields have input classes, the formats' in [../formats.md](../formats.md). Both have edge-case fixtures for what only the flow shows. DR-03 is low.

| File | Holds |
| --- | --- |
| [data.md](data.md) | DS-DR-19 where you live, DS-DR-20 the list, DS-DR-21 by hand; prepare's own journey states |
| [where.md](where.md) | Where you live: checks and edge cases |
| [list.md](list.md) | Search and pick from the list: checks |
| [by-hand.md](by-hand.md) | Adding a company by hand, and checking its fields: checks and the `company-name` input classes |
| [by-hand-match.md](by-hand-match.md) | Matching, editing, and removing a typed company: checks and edge cases |

## Rules

Prepare relies on these core and format rules: R-DR-07, R-DR-08, R-DR-11, R-DR-17, R-DR-22, R-DR-23, R-DR-24, R-DR-25, R-DR-27, R-DR-29, R-DR-32, R-DR-33, R-DR-34, R-DR-35, R-DR-42, R-DR-43, R-DR-44, R-DR-45, R-DR-49, R-DR-50, R-DR-51, R-DR-53, R-DR-54, R-DR-58, R-DR-59, R-DR-60, R-DR-63, and R-DR-110.


| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |

| R-DR-64 | State | A where-I-live change fixture records each sent request's law, regulator, due date, and letter as sent before and after the change | DR-02 | 2026-11-14 |
| R-DR-86 | State | Where I live is saved only when whole: DE needs a state, and a change that is cut off leaves the earlier value | DR-02 | 2026-11-14 |
| R-DR-88 | Evidence and citations | Where-I-live fixtures hold a sent request, an unsent unedited letter, and an unsent edited letter with a canary, all at once, and assert each after every move | DR-02, DR-07 | 2026-11-14 |

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-104 or D-DR-051 to D-DR-054).
