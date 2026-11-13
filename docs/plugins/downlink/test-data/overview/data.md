# Downlink test data: overview datasets

### D17. First open

Covers: DR-01, DR-02
Starts from: `downlink-fresh`

| | |
| --- | --- |
| Seed and size | `4417`, empty |
| Data | List v1. During the run `p-uk` sets GB, then picks Bright Kettle |
| Checked in | [next-step.md](next-step.md), [../prepare/where.md](../prepare/where.md) |

It shows that the plugin explains itself before any company is picked, and moves its suggestion on as the user sets where they live and picks a company.

### D18. Overview mix

Covers: DR-01
Starts from: `downlink-overview-window`, `downlink-overview-ladder`, `downlink-overview-ties`, `downlink-overview-went-late`, `downlink-ch-hand-kept`, `downlink-small-mix`, `downlink-medium-mix`, `downlink-large-mix`

| | |
| --- | --- |
| Seed | `4417` |
| Today | `2026-05-14`; `2026-05-21` for the second open of `downlink-overview-went-late` |
| Stand-ins | The assistant stub, expecting zero calls |
| Checked in | [blocks.md](blocks.md), [next-step.md](next-step.md) |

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
