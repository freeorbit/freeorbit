# Watch and retire: rules

The shared rules are in [core.md](../core.md), [formats.md](../formats.md), and [shared/rules.md](../shared/rules.md).

## Rules

| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-GM-145 | Time | DS-GM-37's new mail is dated 2026-10-29 to 2026-11-12, after DS-GM-27's export stamp; one message carries a Date before the stamp | GM-21 | 2026-11-13 |
| R-GM-146 | Evidence and citations | DS-GM-37's manifest says, for each new sender, whether it is proposed, joins a row, or is ignored, with the markers behind it | GM-21 | 2026-11-13 |
| R-GM-147 | State | Accepted and dismissed proposals, and whether watching is on, are checked again after a restart, after new mail from the same sender, and after the journey is finished | GM-21 | 2026-11-13 |
| R-GM-148 | State | A newer Takeout read in Monitor leaves the first archive's path, summary, rows, statuses, and Move records byte-equal | GM-21 | 2026-11-13 |
| R-GM-149 | Never sent or stored | No run changes anything at Google: Takeout and the delete page go to the link stand-in, and the Gmail-side stand-in logs no write in any retire or finished state | GM-22, GM-23 | 2026-11-13 |
| R-GM-150 | State | The backup mark, the choice, and finished are checked again after a restart | GM-22, GM-23 | 2026-11-13 |
| R-GM-151 | State | The to-do count on Retire equals the checklist's to-do count in the same state, at 0, 1, 8, and 120 | GM-23 | 2026-11-13 |
| R-GM-156 | Time | Watch timing runs on a controlled clock the test advances; no run waits 15 real minutes, and launch, timed reads, and Check now are told apart in DS-GM-39's log | GM-21 | 2026-11-13 |
