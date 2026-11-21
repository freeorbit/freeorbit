# Uplink test data: guided account updates

Flows: Guided account updates; Advanced options (the export)
Covers: GM-16, GM-17, GM-18, GM-27, GM-31, GM-33, GM-34

The checklist, one service's task tabs, the user's own guides, the export, and Send to Downlink, all with AI off. DS-GM-23 and its states are also the base of [the assistant](../assistant.md) and [the Guides tab](../guides-tab/README.md).

| File | Holds |
| --- | --- |
| [data.md](data.md) | DS-GM-23, the checklist mailbox and its fixture catalog; the `gmail-updates-` states |
| [cases.md](cases.md) | Its parts:<br>• One open service: tabs, suggestion, unsubscribe link, seen facts (GM-16, GM-34)<br>• Its input classes are in formats.md<br>• Statuses, progress, filters, groups, Next, the suggestion tag (GM-17, GM-18, GM-34)<br>• The user's own guide and added tasks (GM-31)<br>• Export and Send to Downlink, with the save path's input classes (GM-27, GM-33) |

## Rules

The shared rules are in [core.md](../core.md) and [formats.md](../formats.md).


| ID | Category | Type | Rule | Stories | Accepted | By |
| --- | --- | --- | --- | --- | --- | --- |
| R-GM-197 | Trust | safety | Guide text, from a catalog or from the user, shows as plain text: no markup renders and no script runs | GM-16, GM-31 | 2026-11-14 | walked 38j3 |
| R-GM-198 | State | product | An export that is cancelled or fails, before or during the write, leaves no file, not even a partial one | GM-27 | 2026-11-14 |  |

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-101 to D-GM-103).
