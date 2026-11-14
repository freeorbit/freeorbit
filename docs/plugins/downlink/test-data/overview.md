# Downlink test data: overview

Flows: Overview
Covers: DR-01

DR-01 has no Risk line, so it is low. It gets checks and rules, and no edge-case fixtures.

The overview relies on these core rules: R-DR-16, R-DR-20, R-DR-21, R-DR-22, R-DR-24, R-DR-29, R-DR-37, and R-DR-60.

## Rules

| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-DR-61 | Time | Seven-day fixtures put due dates at today minus one, today, today plus seven, and today plus eight, each on a weekday, so no weekend shift moves them | DR-01 | 2026-11-14 |
| R-DR-62 | State | Next-step fixtures hold every kind of candidate at once, and remove the winner one at a time through the user's own actions | DR-01 | 2026-11-14 |

## Datasets

### DS-DR-17. First open

Covers: DR-01, DR-02
Starts from: `downlink-fresh`

| | |
| --- | --- |
| Seed and size | `4417`, empty |
| Data | List v1. During the run `p-uk` sets GB, then picks Bright Kettle |
| Checked in | [Checks](#checks), and [prepare](prepare/checks.md) |

It shows that the plugin explains itself before any company is picked, and moves its suggestion on as the user sets where they live and picks a company.

### DS-DR-18. Overview mix

Covers: DR-01
Starts from: `downlink-overview-window`, `downlink-overview-ladder`, `downlink-overview-ties`, `downlink-overview-went-late`, `downlink-ch-hand-kept`, `downlink-small-mix`, `downlink-medium-mix`, `downlink-large-mix`

These are the window requests, all `p-uk`, all access requests by email unless the row says otherwise.

| Key | Company | Status | Sent | Due |
| --- | --- | --- | --- | --- |
| W1 | Larkspur Rail (form) | Sent | 2026-04-13 | 2026-05-13 |
| W2 | Quillon Bank | Sent | 2026-04-14 | 2026-05-14 |
| W3 | Fjordlys | Acknowledged | 2026-04-21 | 2026-05-21 |
| W4 | Bücherstube | Sent | 2026-04-22 | 2026-05-22 |
| W5 | Tamarind Outfitters | Refused | 2026-04-01 | 2026-05-01 |
| W6 | Bright Kettle | Answered in full, not closed | 2026-04-01 | 2026-05-01 |
| W7 | Netflix | Closed done | 2026-04-01 | 2026-05-01 |
| W8 | Ostrava Lamps | Waiting on ID since 2026-04-25 | 2026-04-06 | 2026-05-06 before the pause |
| W9 | Moss & Pike | Not sent | | |

| | |
| --- | --- |
| Seed | `4417` |
| Today | `2026-05-14`; `2026-05-21` for the second open of `downlink-overview-went-late` |
| Stand-ins | The assistant stub, expecting zero calls |
| Checked in | [Checks](#checks) |

## Journey states

Each state is for `p-uk` on today `2026-05-14`, `Europe/Berlin`.

| State | What is already done |
| --- | --- |
| `downlink-overview-window` | Requests W1 to W9 in DS-DR-18 |
| `downlink-overview-ladder` | Four candidates:<br>• Larkspur Rail access sent 2026-04-08, due 2026-05-08, late<br>• a Quillon Bank erasure closed done 2025-11-14, its check due 2026-05-14<br>• a Bright Kettle access sent 2026-04-20, due 2026-05-20<br>• Hollin & Daughters Not sent |
| `downlink-overview-ties` | Three late requests: Larkspur Rail and Fjordlys both due 2026-05-08, and Quillon Bank due 2026-05-11 |
| `downlink-overview-went-late` | One Bright Kettle access request sent 2026-04-20, due 2026-05-20, nothing since. Opened on 2026-05-14, closed, then opened on 2026-05-21 |

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-DR-109 | At `downlink-overview-went-late`, the second open shows the request as late, with nothing else changed | DR-01 | R-DR-37 | |
| C-DR-114 | The overview's help says what each block holds, that the plugin never sends anything, and that the data stays on this machine | DR-01 | | walk |
| C-DR-116 | After GB is set, with no companies, a reopen opens on Pick companies | DR-01 | | |
| C-DR-117 | After Bright Kettle is picked, the suggestion is to finish its Not sent request | DR-01, DR-03 | | |
| C-DR-122 | After Hollin & Daughters is marked sent today, the suggestion is to pick another company | DR-01 | R-DR-62 | |

## Gaps

| ID | Kind | Category | Question | Stories |
| --- | --- | --- | --- | --- |
| G-DR-01 | dispute | Suggestion | Should C-DR-122 expect "Open Hollin & Daughters"?<br>• DR-01 puts the earliest due before picking a company<br>• Once sent, Hollin & Daughters waits with a due date<br>• The suggestion test gives Hollin & Daughters | DR-01 |
