# Guides tab: Review

GM-40 is high risk (irreversible). Starts from `gmail-gtab-two-runs`.

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| Review lists unchecked found guides, newest run first, grouped by run with date and spend | GM-40 | |
| Each row shows service, task, step and source counts, and any warning | GM-40 | |
| Opening a row shows it beside ours, with sources, and does not open the checklist | GM-40 | |
| Ticking rows, or a whole run, then Mark checked removes them from Review | GM-40 | |
| Discard asks and gives the count | GM-40 | |
| Edit opens the ticked guides one by one: Save and next, Skip, Back, and Stop editing work as named | GM-40, GM-38 | |
| A guide in Review already shows on its service | GM-40 | |
| An empty Review says there is nothing to check | GM-40 | |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `review-discard-run` | Discard all of run 1 | Asks with 11; run 2 is intact; run 1's services are back in Find new | GM-40 | | stored in `gmail-gtab-two-runs`, Discard |
| `review-discard-cancel` | Cancel the ask | Nothing removed | GM-40 | | stored in `gmail-gtab-two-runs`, Discard |
| `review-close-after-ok` | App closed just after confirming Discard | After a restart, all ticked are gone or none are | GM-40 | R-72 | stored in `gmail-gtab-two-runs`, Discard |
| `review-edit-close` | App closed after Save and next on guide 2 of 4 | Guides 1 and 2 are mine; 3 and 4 are still in Review | GM-40 | R-72 | stored in `gmail-gtab-two-runs`, Edit |
| `review-run-arrives` | A run ends while rows are ticked | Ticks stay; a new group shows on top | GM-40 | | stored in `gmail-gtab-two-runs`, Fetch then Review |
| `review-same-date` | Runs at 09:00 and 23:59 on one Sydney day | Ordered by time, each with its date | GM-40 | R-67 | date at `gmail-gtab-two-runs`, open Review |
| `review-typical` | 120 guides in 3 runs | Grouped; tick all in one run touches only that run | GM-40 | R-88 | stored in `gmail-gtab-typical`, open Review |
