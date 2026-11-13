# Downlink test data: a later hand-over

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| P1 delivered again at `downlink-handover-once` adds nothing | DR-05 | R-65 |
| P2 on 2026-05-21 adds only Fjordlys and Pellucid Notes, each marked as from Uplink on 2026-05-21. P1's services keep 2026-05-14 | DR-05 | R-65 |
| At `downlink-handover-removed`, P2 does not add Fennimore Games back | DR-05 | R-65 |
| Larkspur, already on my list from the list by its registered domain, is not added twice | DR-05 | R-65 |
| Medium's 40 services, delivered twice, give the same company count both times | DR-05 | R-24, R-65 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| ho-14 | P1 delivered twice within one second | The same count as a single delivery | DR-05 | R-65 | stored in `downlink-four-not-sent`, hand-over |
| ho-15 | Fennimore Games removed, then P2 | Not added back. Only `fennimore.test` is on the skip list, and no other trace of Fennimore Games is on disk | DR-05, DR-17 | R-35, R-65 | stored in `downlink-handover-removed`, hand-over |
| ho-16 | P2 delivered at 00:30 local on 2026-05-21, which is 2026-05-20 in UTC | The new services show as from Uplink on 2026-05-21 | DR-05 | R-60 | date at `downlink-handover-once`, hand-over |
| ho-17 | Fennimore Games removed and then added again from the list by hand, then P2 | One Fennimore Games row | DR-05 | R-65 | stored in `downlink-handover-removed`, hand-over |
| ho-18 | Remove everything (APP-08), then P2 | The skip list is empty, and Fennimore Games comes back | DR-05, DR-17 | R-35, R-65 | stored in `downlink-handover-removed`, hand-over |
| ho-19 | After the remove, P2 also holds `Fennimore Studio` on `play.fennimore.test` | Skipped by registered domain. The same name on a new domain is added, since the skip list holds its domain | DR-05 | R-65 | stored in `downlink-handover-removed`, hand-over |
| ho-20 | Larkspur, picked from the list, removed, then P2 | Not added back; only Larkspur's registered domain is on the skip list | DR-05, DR-17 | R-65, R-91 | stored in `downlink-handover-once`, hand-over |
| ho-21 | The `d31-skip-hand` company removed, then a hand-over with a service on its form's domain only | Skipped by that domain | DR-05, DR-17 | R-65, R-91 | stored in `downlink-handover-removed`, hand-over |
