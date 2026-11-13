# Guides tab: rules

The rules D22 rests on, accepted by Ken. The shared Claude stub rules R-01 to R-04 are retired; core.md now holds R-19 to R-42 (chunk 38b); R-05 and R-16 in [guides.md](../guides.md), and R-08, R-11, and R-12 in [assistant.md](../assistant.md).

## Rules

| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-06 | Never sent or stored | A run's request is checked like a GM-29 prompt: the name, the seen domains, the task names, and, for a check, the current sections and why they may be stale, and nothing else | GM-37, GM-39 | 2026-11-13 |
| R-07 | Never sent or stored | A flag reason holds `DLPH-FLAG-<n>` and reaches no stub, export, or catalog file | GM-39, GM-41 | 2026-11-13 |
| R-09 | Money and limits | Estimates, spend, and the cap are asserted only by how they relate: the ticked sum, spend against the cap, and no start past the cap. No price from a price list is asserted | GM-36, GM-37 | 2026-11-13 |
| R-10 | Trust | A service's domains, for what Claude may read and for a found guide's links and sources, are its seen domains under their registrable domains, as in D16's mark rule. An unseen catalog domain is not sent | GM-37 | 2026-11-13 |
| R-13 | Time | Stale is checked more than 12 months before the state's fixed today. The same calendar day 12 months back is not asserted | GM-39 | 2026-11-13 |
| R-14 | Time | Each state with runs names its fixed today and each run's date. Nothing depends on the clock | GM-37, GM-38, GM-39, GM-40 | 2026-11-13 |
| R-15 | Data markers | Found guides hold `DLPH-FOUND-<n>-S<k>` from 201, with link labels from `DLPH-LINK-201` and sources from `DLPH-SOURCE-201`, apart from D16's 101-up | GM-38 | 2026-11-13 |
| R-17 | Shipping | Add to shipped catalog writes only to a temporary copy of the catalog folder under `target/tmp`, never to the working repo | GM-41 | 2026-11-13 |
| R-18 | Shipping | The shipped catalog shape check also finds no `.test` service and no `DLPH-` marker, so a GM-41 test file never ships | GM-41 | 2026-11-13 |
