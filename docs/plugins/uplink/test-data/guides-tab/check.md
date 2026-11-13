# Guides tab: Check existing

GM-39 is high risk (money, outside input). Starts from `gmail-gtab-stale`.

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| S2 reads "Ours, checked Sep 2025" and S9 is listed; S1's ours of 2026-05 is listed only by its flag; S2's own Change email is not listed | GM-39 | R-84 |
| Ours and found guides can be flagged with a reason; mine cannot be | GM-39 | |
| The flag-reason canary reaches no request | GM-39 | R-26 |
| Picking, cap, confirmation, and run behave as in GM-36 and GM-37; a check's estimate is below a find's | GM-39 | R-80 |
| The request holds the current sections and why they may be stale, and no other canary | GM-39 | R-22 |
| `check-same` keeps S2's steps, changes its date and sources, and adds no "updated" note | GM-39 | |
| `check-changed` gives S9 a found guide, not checked yet, replacing an older found one; ours and mine stay | GM-39, GM-38 | |
| Either answer clears that guide's flag | GM-39 | |
| A found guide not checked yet stays in Review; a checked one goes stale by its own date | GM-39 | R-84 |
| With AI off, each stale guide shows its date on its service | GM-39 | R-27 |
| After `check-same`, catalog v2 with an older date shows no note; with a newer date it does | GM-39 | R-70 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `stale-day-after-line` | Ours checked 2025-11-14 | Not listed | GM-39 | R-84 | date at `gmail-gtab-stale`, open the view |
| `stale-on-line` | Ours checked 2025-11-13 | Not stale | GM-39 | R-84 | date at `gmail-gtab-stale`, open the view |
| `stale-zone-line` | 2025-11-13 13:30 UTC, which is 14 Nov in Sydney | Stale: 14 Nov in Sydney is past the line | GM-39 | R-84 | date at `gmail-gtab-stale`, open the view |
| `stale-flag-unchecked` | A found guide not checked yet, flagged | Stays in Review, not in Check existing | GM-39, GM-40 | | stored in `gmail-gtab-ran`, flag on S4 |
| `stale-reason-huge` | A 100 KB reason in every script, with the canary | Kept; never sent | GM-39 | R-26, R-71 | typed at `gmail-gtab-stale`, flag |
| `stale-flag-then-mine` | A flagged found guide edited into mine | Leaves Check existing | GM-39, GM-38 | | stored in `gmail-gtab-stale`, Edit then Save |
