# Downlink test data: hand-over rules

The hand-over relies on these core and format rules: R-08, R-22, R-24, R-26, R-30, R-31, R-32, R-35, R-44, R-45, R-51, R-52, R-54, R-58, R-59, R-60, R-63, and R-91.

## Rules

| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-65 | State | Hand-over fixtures deliver a payload, the same one again, a larger one, and one after a remove, and count the companies and their from-Uplink marks after each | DR-05 | 2026-11-14 |
| R-66 | Trust | Payload fixtures hold malformed services: no name, no domain, a blank domain, a URL, an IP address, a trailing dot, and a duplicated domain | DR-05 | 2026-11-14 |
| R-87 | Input shape | A service keeps its first 20 usable domains, in payload order, after the dropped ones go and trailing dots are removed | DR-05 | 2026-11-14 |
| R-92 | State | Remove-then-hand-over fixtures remove a company from each origin.<br>• Uplink, the list, typed with domains, and typed with no domain | DR-05, DR-17 | 2026-11-14 |
| R-93 | Input shape | Hand-over input classes run against the shipped test list with my list empty (`downlink-lives-gb`).<br>• One test walks the rows, with no stored state | DR-05 | 2026-11-14 |
