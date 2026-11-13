# Guides tab: rules

The rules D22 rests on. Shared rules are in [core.md](../core.md).

## Rules

Accepted by Ken on 2026-11-13. The IDs match the [rules table](../README.md#rules-by-category). The shared Claude stub rules, R-01 to R-04, are in core.md.

- R-06, never sent: a run's request is checked like a GM-29 prompt. It holds the name, the seen domains, the task names, and, for a check, the current sections and why they may be stale, and nothing else (GM-37, GM-39; 2026-11-13).
- R-07, never sent: a flag reason holds `DLPH-FLAG-<n>`. It reaches no stub, export, or catalog file (GM-39, GM-41; 2026-11-13).
- R-09, money: estimates, spend, and the cap are asserted only by how they relate: the ticked sum, spend against the cap, and no start past the cap. No price from a price list is asserted (GM-36, GM-37; 2026-11-13).
- R-10, trust: a service's domains, for what Claude may read and for a found guide's links and sources, are its seen domains under their registrable domains, as in D16's mark rule. An unseen catalog domain is not sent (GM-37; 2026-11-13).
- R-13, time: stale means checked more than 12 months before the state's fixed today. The same calendar day 12 months back is not asserted (GM-39; 2026-11-13).
- R-14, time: each state with runs names its fixed today and each run's date. Nothing depends on the clock (GM-37, GM-38, GM-39, GM-40; 2026-11-13).
- R-15, data markers: found guides hold `DLPH-FOUND-<n>-S<k>` from 201, with link labels from `DLPH-LINK-201` and sources from `DLPH-SOURCE-201`, apart from D16's 101-up (GM-38; 2026-11-13).
- R-17, shipping: GM-41 writes only to a temporary copy of the catalog folder under `target/tmp`, never to the working repo (GM-41; 2026-11-13).
- R-18, shipping: the shipped catalog shape check also finds no `.test` service and no `DLPH-` marker, so a GM-41 test file never ships (GM-41; 2026-11-13).
