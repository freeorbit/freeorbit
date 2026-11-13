# Guides tab: Review

GM-40 is high risk (irreversible). Starts from `gmail-gtab-two-runs`.

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| Review lists unchecked found guides, newest run first, grouped by run with date and spend<br>• The 09:00 and 14:00 runs are one Sydney day across two UTC days<br>• Each shows that Sydney day | GM-40 | R-67 |
| Each row shows service, task, step and source counts, and any warning | GM-40 | |
| Opening a row shows it beside ours, with sources, and does not open the checklist | GM-40 | |
| Ticking rows, or a whole run, then Mark checked removes them from Review | GM-40 | |
| Discard asks and gives the count | GM-40 | |
| Edit opens the ticked guides one by one: Save and next, Skip, Back, and Stop editing work as named | GM-40, GM-38 | |
| A guide in Review already shows on its service | GM-40 | |
| In `gmail-gtab-typical`, 120 guides show in 3 runs, and tick all in one run touches only that run | GM-40 | R-88 |
| An empty Review says there is nothing to check | GM-40 | |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `review-discard` | Discard all of run 1, then OK or Cancel | OK: asks with 11, run 2 is intact, and run 1's services are back in Find new; Cancel: nothing removed | GM-40 | | stored in `gmail-gtab-two-runs`, Discard |
| `review-close` | App closed just after OK on Discard, or after Save and next on guide 2 of 4 | After a restart: all ticked are gone or none are; guides 1 and 2 are mine, and 3 and 4 are still in Review | GM-40 | R-72 | stored in `gmail-gtab-two-runs`, Discard or Edit |
| `review-run-arrives` | A run ends while rows are ticked | Ticks stay; a new group shows on top | GM-40 | | stored in `gmail-gtab-two-runs`, Fetch then Review |
