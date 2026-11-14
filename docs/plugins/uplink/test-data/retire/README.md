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
| R-GM-145 | Time | craft | DS-GM-37's new mail is dated 2026-10-29 to 2026-11-12, after DS-GM-27's export stamp; one message carries a Date before the stamp | GM-21 | 2026-11-13 |
| R-GM-146 | Evidence and citations | craft | DS-GM-37's manifest says, for each new sender, whether it is proposed, joins a row, or is ignored, with the markers behind it | GM-21 | 2026-11-13 |
| R-GM-147 | State | craft | Accepted and dismissed proposals, and whether watching is on, are checked again after a restart, after new mail from the same sender, and after the journey is finished | GM-21 | 2026-11-13 |
| R-GM-148 | State | craft | A newer Takeout read in Monitor leaves the first archive's path, summary, rows, statuses, and Move records byte-equal | GM-21 | 2026-11-13 |
| R-GM-149 | Never sent or stored | safety | No run changes anything at Google: Takeout and the delete page go to the link stand-in, and the Gmail-side stand-in logs no write in any retire or finished state | GM-22, GM-23 | 2026-11-13 |
| R-GM-150 | State | craft | The backup mark, the choice, and finished are checked again after a restart | GM-22, GM-23 | 2026-11-13 |
| R-GM-151 | State | craft | The to-do count on Retire equals the checklist's to-do count in the same state, at 0, 1, 8, and 120 | GM-23 | 2026-11-13 |
| R-GM-156 | Time | craft | Watch timing runs on a controlled clock the test advances; no run waits 15 real minutes, and launch, timed reads, and Check now are told apart in DS-GM-39's log | GM-21 | 2026-11-13 |

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-101 to D-GM-103).
