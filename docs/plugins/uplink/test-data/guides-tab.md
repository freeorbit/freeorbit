# Uplink test data: Guides tab

Flows: Find guides in bulk
Covers: GM-35, GM-36, GM-37, GM-38, GM-39, GM-40, GM-41

Parked until 37b starts (D-APP-048); redrawn just in time then. The checks, input classes, fixtures, `gmail-gtab-` states, and the DS-GM-25 and DS-GM-26 datasets drawn on 2026-11-13 are in git history only. The accepted rules stay. G-GM-01, the cap field's largest value, is now Q-113 under 37b.

## Rules

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-GM-83 | Trust | craft | The Claude stub serves pages on the service's domain, a subdomain, another site, and a refused page, and logs the domains each request allows | GM-29, GM-37 | 2026-11-13 |
| R-GM-86 | Shipping | craft | GM-41 runs only in a developer build against DS-GM-26's scratch copy; the everyday build is checked for the absence of its control | GM-41 | 2026-11-13 |
