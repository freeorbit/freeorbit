# Uplink test data: Discover and categorize

Flows: Discover and categorize
Covers: GM-13, GM-14, GM-15, GM-32

The header scan, categories, the suggested order, and adding a service by name, all with AI off and no model. The mail is DS-GM-23 `tiny` plus DS-GM-29's planted rows.

| File | Holds |
| --- | --- |
| [data.md](data.md) | DS-GM-29, the scan-rules mailbox; the `gmail-discover-` states |
| [scan.md](scan.md) | The scan: checks, its input classes, and the quit fixture (GM-13) |
| [groups.md](groups.md) | Categories and the suggested order (GM-14, GM-15) |
| [add.md](add.md) | A service added by name (GM-32) |

## Rules

The shared rules are in [core.md](../core.md) and [formats.md](../formats.md).


| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-GM-102 | Evidence and citations | DS-GM-29's manifest gives each row's count, years, kinds, and category, with the markers of the messages behind each kind | GM-13, GM-14, GM-15 | 2026-11-13 |
| R-GM-103 | Evidence and citations | Kind words planted only in a body, beside a body canary, never yield a kind or a row | GM-13 | 2026-11-13 |
| R-GM-104 | Trust | Bulk-platform mail names the organization in From, and the platform in Return-Path, DKIM `d=`, and Received; the platforms are `sendgrid.net` and the invented `blastmail.test` | GM-13 | 2026-11-13 |
| R-GM-105 | Shipping | Fixture catalog v2 also changes the category of one DS-GM-29 service the user moved and one they did not | GM-14 | 2026-11-13 |
| R-GM-106 | State | Category moves, the user's order, added services, and hidden explanations are checked again after a restart in the same app home | GM-13, GM-14, GM-15, GM-32 | 2026-11-13 |

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-101 to D-GM-103).
