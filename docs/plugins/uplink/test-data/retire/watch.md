# Watch and retire: add services the snapshot missed

GM-21 is high risk (outside input); edge cases in [watch-faults.md](watch-faults.md).

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| `gmail-watch-proposals` proposes N2, N3, and N6, and not N1, N4, N5, N7, N8, or N9 | GM-21 | R-146 |
| N6 is proposed as Tidewater, never as SendGrid | GM-21 | R-104 |
| Nothing is added until accepted; N2 accepted becomes a to-do row | GM-21 | |
| In `gmail-retire-dormant-chosen`, N2 and N6 are listed to review and nothing is added until accepted | GM-21 | R-147 |
| Accepting uses GM-17's statuses: N6 marked done counts as done in progress | GM-21, GM-17 | |
| N3 stays dismissed after a restart and after its third mail arrives | GM-21 | R-147 |
| `gmail-watch-unreadable` says a newer Takeout can be brought in | GM-21 | R-130 |
| `gmail-watch-newer-takeout` proposes N2, N3, and N6, and the first archive's records are byte-equal | GM-21 | R-148, R-94 |
| Watching is on in `gmail-finished-kept-dormant`, and off only in `gmail-watch-stopped` | GM-21 | R-147 |
| D39 logs reads only; the Gmail-side stand-in logs nothing | GM-21 | R-133, R-33 |
| Help says what is watched, and that nothing is added until accepted | GM-21 | |
| Every state finishes with AI off and no model | GM-21 | R-27 |
| D39's log shows a read at launch, one every 15 minutes while the app is open, one per Check now, and none while it is closed | GM-21 | R-156 |
| In `gmail-finished-kept-dormant`, the next 15-minute read still happens and can propose | GM-21 | R-147, R-156 |
