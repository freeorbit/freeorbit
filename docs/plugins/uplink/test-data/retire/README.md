# Uplink test data: watch and retire

Flows: Monitor stragglers; Retire Gmail
Covers: GM-21, GM-22, GM-23

The Finish block: watching the new mailbox for services the snapshot missed, the final Takeout backup, and keeping Gmail dormant or deleting it. Everything runs with AI off and no model. D37 builds on `gmail-updates-midway` (D23), and D38 on D37's decisions.

| File | Holds |
| --- | --- |
| [rules.md](rules.md) | Rules R-145 to R-151, R-156 |
| [data.md](data.md) | D37, mail after the snapshot; D38, retire choices |
| [states.md](states.md) | The `gmail-watch-`, `gmail-retire-`, and `gmail-finished-` states |
| [watch.md](watch.md) | Add services the snapshot missed, with its input classes (GM-21) |
| [newer-takeout.md](newer-takeout.md) | A newer Takeout where the Inbox cannot be read (GM-21) |
| [reads.md](reads.md) | When the watch reads, with its timing and repeat edge cases (GM-21) |
| [choice.md](choice.md) | Dormant or delete, with its input classes and edge cases (GM-23); the final backup (GM-22) |

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-101 to D-GM-103).
