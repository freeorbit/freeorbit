# Watch and retire: when the watch reads

GM-21 is high risk (outside input). DS-GM-37 runs over DS-GM-39, on the controlled clock of R-GM-156. What one read proposes is in [watch.md](watch.md).

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-202 | DS-GM-39's log shows a read at launch, one every 15 minutes while the app is open, one per Check now, and none while it is closed | GM-21 | R-GM-156 | |
| C-GM-203 | In `gmail-finished-kept-dormant`, the next 15-minute read still happens and can propose | GM-21 | R-GM-147, R-GM-156 | |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `straggle-drop-mid` | `inbox-drop` on the first read, `ok` on Check now | No proposal doubled; after Check now, the full set | GM-21 | R-GM-147, R-GM-157 | stored in `gmail-watch-ready`, open Monitor then Check now |
| `straggle-repeat` | N2's second mail lands {at the next timed read, after N2 is accepted} × the read {timed, Check now, Check now during a timed read, Check now twice fast}, pairwise | At most one N2 proposal; none once N2 is accepted | GM-21 | R-GM-147, R-GM-156 | stored in `gmail-watch-proposals` or `gmail-watch-decided`, advance or Check now |
| `straggle-clock` | Clock {14:59 then 15:00 after launch; closed 2 hours, then launched} × day {plain, across Sydney's 2027-04-04 03:00 to 02:00 change} × from {`gmail-watch-ready`, `gmail-finished-kept-dormant`} | A read at launch and one per 15 elapsed minutes; none at 14:59 or while closed; none skipped or doubled at the change | GM-21 | R-GM-156 | date at `gmail-watch-ready` or `gmail-finished-kept-dormant`, launch and advance |
