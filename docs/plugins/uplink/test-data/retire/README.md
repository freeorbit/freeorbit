# Uplink test data: watch and retire

Flows: Monitor stragglers; Retire Gmail
Covers: GM-21, GM-22, GM-23

The Finish block: watching the new mailbox for services the snapshot missed, the final Takeout backup, and keeping Gmail dormant or deleting it. Everything runs with AI off and no model. D37 builds on `gmail-updates-midway` (D23), and D38 on D37's decisions.

| File | Holds |
| --- | --- |
| [rules.md](rules.md) | Rules R-145 to R-151, R-156 |
| [watch-faults.md](watch-faults.md) | Watch edge cases (GM-21) |
| [data.md](data.md) | D37, mail after the snapshot; D38, retire choices |
| [states.md](states.md) | The `gmail-watch-`, `gmail-retire-`, and `gmail-finished-` states |
| [watch.md](watch.md) | Add services the snapshot missed (GM-21) |
| [backup.md](backup.md) | The final backup (GM-22) |
| [choice.md](choice.md) | Dormant or delete, with its edge cases (GM-23) |
| [gaps.md](gaps.md) | Open questions and a proposed risk tag |
