# Guides tab: ticks, estimate, and cap

Part of [D22](data.md). Starts from `gmail-guides-tab-ready` unless a row says otherwise. Rule IDs are in [rules.md](rules.md).

## Checks

What a passing run shows. Wording, dates, and currency format are not asserted.

| Check | Stories | Rules |
| --- | --- | --- |
| First open: ticked rows are a prefix of the to-do rows, all of them or as many as fit the cap | GM-36 | R-09 |
| After step 4 the ticks are as the user left them | GM-36 | |
| Footer: ticked count matches, estimated total says it is an estimate, cap $5.00 the first time | GM-36 | R-09 |
| The next run's confirmation starts at $3.00 | GM-37 | |
| Spend shown never passes the cap | GM-37 | R-09 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `bulk-first-ticks-cap` | D01 `typical`, 180 services (unit) | Ticked rows are the to-do prefix within $5.00 | GM-36 | R-09 | unit |
| `bulk-run-cap` | Stub usage far above estimates, cap $1.00 | No start past spend plus next estimate; final spend at most cap plus started services | GM-37 | R-09 | stored in `gmail-guides-tab-ready`, with this stub usage, then Fetch |
| `bulk-run-stop` | Stop during a held reply | That service finishes and is kept; no new request | GM-37 | — | stored in `gmail-guides-tab-ready`, Fetch, then Stop during the held reply |
| `bulk-run-app-closed` | App closed during a held reply | Next start says stopped, keeps guides, sends nothing | GM-37 | — | stored in `gmail-guides-tab-ready`, Fetch, then close the app |
