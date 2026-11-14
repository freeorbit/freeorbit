# Downlink test data: a later hand-over

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-75 | P1 delivered again at `downlink-handover-once` adds nothing | DR-05 | R-65 | |
| C-76 | P2 on 2026-05-21 adds only Fjordlys and Pellucid Notes, each marked as from Uplink on 2026-05-21. P1's services keep 2026-05-14 | DR-05 | R-65 | |
| C-77 | At `downlink-handover-removed`, P2 does not add Fennimore Games back | DR-05 | R-65 | |
| C-78 | Larkspur, already on my list by its registered domain, is not added twice | DR-05 | R-65 | |
| C-79 | Medium's 40 services, delivered twice, give the same company count both times | DR-05 | R-24, R-65 | |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| ho-14 | P1 again {within one second, after a restart}; then P2 at {23:30, 00:30} local on 2026-05-21 | A repeat adds nothing. P2 adds only its two new services, marked 2026-05-21 at both times | DR-05 | R-60, R-65 | date at `downlink-handover-once`, hand-over |
| ho-15 | Pairwise, the removed company's origin × the later service.<br>• Origin: Fennimore Games from Uplink, or Larkspur from the list<br>• Or one typed by hand, as `removed-company` Typed by hand, two domains<br>• Or `Hollowmere Books`, typed with a postal address only<br>• Later service: on one of its registered domains, or a subdomain<br>• Such as `play.fennimore.test`<br>• Or its name on a new domain, or its name with no domain | Skipped when its domain, a subdomain, or its folded name matches the removed company.<br>• Only the R-91 entry is on the skip list<br>• The R-35 scan finds nothing else of it | DR-05, DR-17 | R-35, R-65, R-91, R-92 | stored in `downlink-handover-once`, remove, then hand-over |
| ho-17 | Between the remove and P2: {Fennimore Games added again by hand from the list, Remove everything (APP-08)} | Added again: one Fennimore Games row. Remove everything: the skip list is empty, and P2 brings Fennimore Games back | DR-05, DR-17 | R-65, R-91 | stored in `downlink-handover-removed`, then hand-over |
