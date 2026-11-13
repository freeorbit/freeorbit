# Guides tab: rules

## Proposed rules

| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-80 | Money and limits | Spend and estimates are asserted by how they relate.<br>• Estimate to cap, spend to cap plus the service started, check below find<br>• Dollars are checked only against a fixture price table | GM-36, GM-37, GM-39 | 2026-11-13 |
| R-81 | Money and limits | Each Claude-stub script returns fixed token usage, so the same run gives the same spend | GM-37, GM-39 | 2026-11-13 |
| R-82 | Money and limits | Cap fixtures sit on the edges: a total equal to the cap, one cent over, a first service alone over, $0.00, and the largest the field takes | GM-36, GM-37 | 2026-11-13 |
| R-83 | Trust | The Claude stub serves pages on the service's domain, a subdomain, another site, and a refused page, and logs the domains each request allows | GM-29, GM-37 | 2026-11-13 |
| R-84 | Time | Checked dates sit around the 12-month line, 2025-11-13, in Sydney and in UTC, and on the same day as ours | GM-38, GM-39 | 2026-11-13 |
| R-85 | State | Stop, app close, AI off, and Claude disconnect are triggered at a fixed reply of a stub script, never by a timer | GM-37 | 2026-11-13 |
| R-86 | Shipping | GM-41 runs only in a developer build against D26's scratch copy; the everyday build is checked for the absence of its control | GM-41 | 2026-11-13 |
| R-87 | Shipping | Guides written to the scratch catalog are for real-domain D23 services with marker-free stub text, so R-42 can run on the scratch copy | GM-41 | 2026-11-13 |
| R-88 | Input shape | `typical` gives Find new about 150 rows and Review 120 found guides over three runs | GM-36, GM-40 | 2026-11-13 |
