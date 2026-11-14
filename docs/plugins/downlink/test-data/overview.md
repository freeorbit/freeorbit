# Downlink test data: overview

Flows: Overview
Covers: DR-01

DR-01 has no Risk line, so it is low. It gets checks and rules, and no edge-case fixtures.

The overview relies on these core rules: R-16, R-20, R-21, R-22, R-24, R-29, R-37, and R-60.

## Rules

| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-61 | Time | Seven-day fixtures put due dates at today minus one, today, today plus seven, and today plus eight, each on a weekday, so no weekend shift moves them | DR-01 | 2026-11-14 |
| R-62 | State | Next-step fixtures hold every kind of candidate at once, and remove the winner one at a time through the user's own actions | DR-01 | 2026-11-14 |

## Datasets

### D17. First open

Covers: DR-01, DR-02
Starts from: `downlink-fresh`


It shows that the plugin explains itself before any company is picked, and moves its suggestion on as the user sets where they live and picks a company.

### D18. Overview mix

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

| | |
| --- | --- |
| Seed and size | `4417`, empty |
| Data | List v1. During the run `p-uk` sets GB, then picks Bright Kettle |
| Checked in | next-step.md, [../prepare/where.md](prepare/where.md) |

## Journey states

Each state is for `p-uk` on today `2026-05-14`, `Europe/Berlin`.

| State | What is already done |
| --- | --- |
| `downlink-overview-window` | Requests W1 to W9 in data.md |
| `downlink-overview-ladder` | Four candidates:<br>• Larkspur Rail access sent 2026-04-08, due 2026-05-08, late<br>• a Quillon Bank erasure closed done 2025-11-14, its check due 2026-05-14<br>• a Bright Kettle access sent 2026-04-20, due 2026-05-20<br>• Hollin & Daughters Not sent |
| `downlink-overview-ties` | Three late requests: Larkspur Rail and Fjordlys both due 2026-05-08, and Quillon Bank due 2026-05-11 |
| `downlink-overview-went-late` | One Bright Kettle access request sent 2026-04-20, due 2026-05-20, nothing since. Opened on 2026-05-14, closed, then opened on 2026-05-21 |

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-105 | Each block shows a count, with W1 to W9:<br>• Follow up 3 (W1, W5, W6)<br>• Wait 4 (W2, W3, W4, W8)<br>• Ask counts W9 as unsent, and W7 is in no block<br>• Prepare shows Done; Ask counts companies with no request and unsent ones | DR-01, DR-03 | R-22 | |
| C-106 | The due list holds W2 (today) and W3 (today plus 7), each with company, kind, and due date. W4 (today plus 8) is not in it | DR-01 | R-61 | |
| C-107 | The late list holds W1, with company, kind, and due date. W6 and W7 are not late. W5 (refused) and W8 (waiting on ID) are never late | DR-01 | R-21, R-61 | |
| C-108 | Counts by status match the manifest, with Late shown, never chosen, at small, medium, and large | DR-01 | R-16, R-24 | |
| C-109 | At `downlink-overview-went-late`, the second open shows the request as late, with nothing else changed | DR-01 | R-37 | |
| C-110 | At `downlink-overview-ties` the late list reads Fjordlys, Larkspur Rail, Quillon Bank: most days late first, ties by name | DR-01 | R-61 | |
| C-111 | At `downlink-overview-ladder` the erasure check is listed after the late and due-soon rows | DR-01, DR-15 | | |
| C-112 | W1 opened at 23:30 local on 2026-05-13 is due today, not late. Opened at 00:30 local on 2026-05-14 it is late | DR-01 | R-60 | |
| C-113 | At `downlink-ch-hand-kept`, the hand-kept request is in no due list and no late list | DR-01, DR-02 | R-55 | |
| C-114 | The overview's help says what each block holds, that the plugin never sends anything, and that the data stays on this machine | DR-01 | | walk |
| C-115 | At `downlink-fresh`, the overview says what the plugin does and opens on Where you live | DR-01 | R-22 | |
| C-116 | After GB is set, with no companies, a reopen opens on Pick companies | DR-01 | | |
| C-117 | After Bright Kettle is picked, the suggestion is to finish its Not sent request | DR-01, DR-03 | | |
| C-118 | At `downlink-overview-ladder` the suggestion is Larkspur Rail | DR-01 | R-62 | |
| C-119 | After Larkspur Rail is closed as done, the suggestion is Quillon Bank's erasure check, due today (D-DR-034) | DR-01, DR-15 | R-62 | |
| C-120 | After the check is dropped, the suggestion is Bright Kettle, the earliest due | DR-01, DR-15 | R-62 | |
| C-121 | After Bright Kettle is recorded answered in full, the suggestion is Hollin & Daughters, Not sent | DR-01 | R-62 | |
| C-122 | After Hollin & Daughters is marked sent today, the suggestion is to pick another company | DR-01 | R-62 | |
| C-123 | At `downlink-overview-ties`, the suggestion is Fjordlys: the same days late, and first by name. Quillon Bank is never the suggestion | DR-01 | | |
| C-124 | Whatever the suggestion, every request on the overview opens in one click | DR-01 | | |

## Gaps

No open gaps: the 2026-11-14 draft's and refresh's questions are answered in the stories (38f, D-DR-042 to D-DR-047).
