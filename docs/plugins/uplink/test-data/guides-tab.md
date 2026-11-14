# Uplink test data: Guides tab

Flows: Find guides in bulk
Covers: GM-35, GM-36, GM-37, GM-38, GM-39, GM-40, GM-41

Parked until 37b starts (D-APP-048); redrawn just in time then. The checks, input classes, fixtures, `gmail-gtab-` states, and the DS-GM-25 and DS-GM-26 datasets drawn on 2026-11-13 are in git history only. The accepted rules stay. G-GM-01, the cap field's largest value, is now Q-113 under 37b.

## Rules

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-GM-80 | Money and limits | craft | Spend and estimates are asserted by how they relate.<br>• Estimate to cap, spend to cap plus the service started, check below find<br>• Dollars are checked only against a fixture price table | GM-36, GM-37, GM-39 | 2026-11-13 |
| R-GM-81 | Money and limits | craft | Each Claude-stub script returns fixed token usage, so the same run gives the same spend | GM-37, GM-39 | 2026-11-13 |
| R-GM-82 | Money and limits | craft | Cap classes sit on the edges: a total equal to the cap, one cent over, a first service alone over, $0.00, and the largest the field takes | GM-36, GM-37 | 2026-11-13 |
| R-GM-83 | Trust | craft | The Claude stub serves pages on the service's domain, a subdomain, another site, and a refused page, and logs the domains each request allows | GM-29, GM-37 | 2026-11-13 |
| R-GM-84 | Time | craft | Checked dates sit around the 12-month line, 2025-11-13, in Sydney and in UTC, and on the same day as ours | GM-38, GM-39 | 2026-11-13 |
| R-GM-85 | State | craft | Stop, app close, AI off, and Claude disconnect are triggered at a fixed reply of a stub script, never by a timer | GM-37 | 2026-11-13 |
| R-GM-86 | Shipping | craft | GM-41 runs only in a developer build against DS-GM-26's scratch copy; the everyday build is checked for the absence of its control | GM-41 | 2026-11-13 |
| R-GM-87 | Shipping | craft | Guides written to the scratch catalog are for real-domain DS-GM-23 services with marker-free stub text, so R-GM-42 can run on the scratch copy | GM-41 | 2026-11-13 |
| R-GM-88 | Input shape | craft | `typical` gives Find new about 150 rows and Review 120 found guides over three runs | GM-36, GM-40 | 2026-11-13 |
