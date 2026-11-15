# Uplink test data: watch and retire

Flows: Monitor stragglers; Retire Gmail
Covers: GM-21, GM-22, GM-23

The Finish block: watching the new mailbox for services the snapshot missed, the final Takeout backup, and keeping Gmail dormant or deleting it. Everything runs with AI off and no model. DS-GM-37 builds on `gmail-updates-midway` (DS-GM-23), and DS-GM-38 on DS-GM-37's decisions.

| File | Holds |
| --- | --- |
| [data.md](data.md) | DS-GM-37, mail after the snapshot; DS-GM-38, retire choices; the `gmail-watch-`, `gmail-retire-`, and `gmail-finished-` states |
| [watch.md](watch.md) | Its parts:<br>• Add services the snapshot missed, with its input classes (GM-21)<br>• A newer Takeout where the Inbox cannot be read (GM-21)<br>• When the watch reads, with its timing and repeat edge cases (GM-21) |
| [choice.md](choice.md) | Dormant or delete, with its input classes and edge cases (GM-23); the final backup (GM-22) |

## Rules

The shared rules are in [core.md](../core.md), [formats.md](../formats.md), and [shared/rules.md](../shared/rules.md).


| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-GM-148 | State | craft | A newer Takeout read in Monitor leaves the first archive's path, summary, rows, statuses, and Move records byte-equal | GM-21 | 2026-11-13 |

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-101 to D-GM-103).
