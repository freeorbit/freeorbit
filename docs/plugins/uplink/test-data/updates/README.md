# Uplink test data: guided account updates

Flows: Guided account updates; Advanced options (the export)
Covers: GM-16, GM-17, GM-18, GM-27, GM-31, GM-33, GM-34

The checklist, one service's task tabs, the user's own guides, the export, and Send to Downlink, all with AI off. DS-GM-23 and its states are also the base of [the assistant](../assistant.md) and [the Guides tab](../guides-tab.md).

| File | Holds |
| --- | --- |
| [data.md](data.md) | DS-GM-23, the checklist mailbox and its fixture catalog; the `gmail-updates-` states |
| [cases.md](cases.md) | Its parts:<br>• One open service: tabs, suggestion, unsubscribe link, seen facts (GM-16, GM-34)<br>• Its input classes are in formats.md<br>• Statuses, progress, filters, groups, Next, the suggestion tag (GM-17, GM-18, GM-34)<br>• The user's own guide and added tasks (GM-31)<br>• Export and Send to Downlink, with the save path's input classes (GM-27, GM-33) |

## Rules

The shared rules are in [core.md](../core.md) and [formats.md](../formats.md).


| ID | Category | Type | Rule | Stories | Accepted | By |
| --- | --- | --- | --- | --- | --- | --- |
| R-GM-68 | Trust | craft | A list-header service plants unsubscribe links of several schemes over several dates, and its newest message has none | GM-16 | 2026-11-13 |  |
| R-GM-69 | Trust | craft | Each fixture-catalog service lists at least two domains or addresses the archive never uses, so "seen in this archive" can be checked | GM-16 | 2026-11-13 |  |
| R-GM-70 | Shipping | craft | The fixture catalog has a v1 and a v2; v2 changes a tab the user rewrote, changes one named suggestion, and adds a guide v1 lacked | GM-16, GM-31, GM-34 | 2026-11-13 |  |
| R-GM-72 | State | craft | Statuses, own guides, added tasks, and hidden help are checked again after a restart and after the v1 to v2 update, in the same app home | GM-16, GM-17, GM-31, GM-34 | 2026-11-13 |  |
| R-GM-73 | Stand-ins | craft | Downlink is the built-in plugin in the same app home, not a stub; the hand-over is checked by what Downlink lists afterwards | GM-33 | 2026-11-13 |  |
| R-GM-197 | Trust | safety | Guide text, from a catalog or from the user, shows as plain text: no markup renders and no script runs | GM-16, GM-31 | 2026-11-14 | walked 38j3 |
| R-GM-198 | State | product | An export that is cancelled or fails, before or during the write, leaves no file, not even a partial one | GM-27 | 2026-11-14 |  |

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-101 to D-GM-103).
