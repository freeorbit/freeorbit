# Downlink test data: what arrives

Relies on the `uplink-payload`, `uplink-service-name`, and `uplink-domains` classes in [formats.md](../formats.md#input-classes).

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| Only each service's name and domains are stored. No mail, status, guide, or address lands | DR-05 | R-31 |
| After receipt, the R-08 scan finds none of D22's canaries in stored data, logs, or temp files | DR-05 | R-08, R-31 |
| No Downlink control starts a hand-over. At `downlink-handover-no-uplink`, nothing about Uplink is offered | DR-05 | R-30 |
| When the hand-over is not approved in Uplink, the stand-in delivers nothing and Downlink does not change | DR-05 | R-30 |
| No Downlink dataset or store holds Uplink data | DR-05 | R-30 |
| Every service arrives as Not sent, counted in Ask, marked as from Uplink on 2026-05-14 | DR-05, DR-03 | R-60 |
| With AI off and no model, the hand-over finishes and the assistant stub records zero calls | DR-05 | R-29 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| ho-06 | The app quits while receiving the 400: after the first service, and before the last | After a restart nothing from it has landed. Delivered again, all 400 land once | DR-05 | R-22 | stored in `downlink-large-mix`, hand-over |
