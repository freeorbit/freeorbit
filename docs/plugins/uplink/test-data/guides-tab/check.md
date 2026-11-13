# Guides tab: Check existing

GM-39 is high risk (money, outside input). Starts from `gmail-gtab-stale`.

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| S2 reads "Ours, checked Sep 2025" and S9 is listed; S1's ours of 2026-05 is listed only by its flag; S2's own Change email is not listed | GM-39 | R-84 |
| Staleness follows the `checked-date` classes | GM-39 | R-84 |
| Ours and found guides can be flagged with a reason, by the `flag-reason` classes; mine cannot be | GM-39 | R-26 |
| Picking, cap, confirmation, and run behave as in GM-36 and GM-37; a check's estimate is below a find's | GM-39 | R-80 |
| The request holds the current sections and why they may be stale, and no other canary | GM-39 | R-22 |
| `check-same` keeps S2's steps, changes its date and sources, and adds no "updated" note | GM-39 | |
| `check-changed` gives S9 a found guide, not checked yet, replacing an older found one; ours and mine stay | GM-39, GM-38 | |
| Either answer clears that guide's flag | GM-39 | |
| A found guide not checked yet, flagged or not, stays in Review and not in Check existing; a checked one goes stale by its own date | GM-39, GM-40 | R-84 |
| With AI off, each stale guide shows its date on its service | GM-39 | R-27 |
| After `check-same`, catalog v2 with an older date shows no note; with a newer date it does | GM-39 | R-70 |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `checked-date` | Inside 12 months | 2025-11-14; 2025-11-13, the same calendar day 12 months back | Not stale; not listed | GM-39 | R-84 |
| `checked-date` | Past the line | 2025-11-12 | Stale; listed with its month | GM-39 | R-84 |
| `checked-date` | Across UTC midnight | 2025-11-12 13:30 UTC (13 Nov in Sydney); found 2026-11-12 14:30 UTC (13 Nov in Sydney) against ours of 2026-11-13 | Read as the Sydney day: not stale; the same day as ours, so the switch opens on Ours | GM-38, GM-39 | R-84 |
| `flag-reason` | Empty | No reason | The flag is saved without a reason | GM-39 | |
| `flag-reason` | Huge, every script | 100 KB in every persona script, with the flag-reason canary | Kept; never sent | GM-39 | R-26, R-71 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `stale-flag-then-mine` | A flagged found guide edited into mine | Leaves Check existing | GM-39, GM-38 | | stored in `gmail-gtab-stale`, Edit then Save |
