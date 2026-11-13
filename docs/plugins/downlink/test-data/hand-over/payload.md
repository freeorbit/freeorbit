# Downlink test data: what arrives

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| Only each service's name and domains are stored. No mail, status, guide, or address lands | DR-05 | R-31 |
| No Downlink control starts a hand-over. At `downlink-handover-no-uplink`, nothing about Uplink is offered | DR-05 | R-30 |
| When the hand-over is not approved in Uplink, the stand-in delivers nothing and Downlink does not change | DR-05 | R-30 |
| No Downlink dataset or store holds Uplink data | DR-05 | R-30 |
| Every service arrives as Not sent, counted in Ask, marked as from Uplink on 2026-05-14 | DR-05, DR-03 | R-60 |
| With AI off and no model, the hand-over finishes and the assistant stub records zero calls | DR-05 | R-29 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| ho-01 | Each P1 service carries extra mail-snippet, status, guide, address, and token-like fields, each holding a canary | After receipt, no canary is in stored data, logs, or temp files | DR-05 | R-08, R-31 | stored in `downlink-four-not-sent`, hand-over |
| ho-02 | A payload with zero services | Nothing is added and the journey is unchanged | DR-05 | R-66 | stored in `downlink-four-not-sent`, hand-over |
| ho-03 | Services with no name, no domains, a domain of `" "`, `https://netflix.com/account`, `192.0.2.7`, `netflix.com.`, `netflix.com` given twice, and `privacy@netflix.com` as a domain | The nameless service is skipped:<br>• the blank, URL, IP, and address-like domains are dropped<br>• `netflix.com.` becomes `netflix.com`, and the duplicate is kept once<br>• services left with no domain are added by name only | DR-05 | R-66 | stored in `downlink-four-not-sent`, hand-over |
| ho-04 | 400 services (large). One service has a 5,000-character name, and one has 50 domains with `tamarind.test` at position 21 | All arrive. The long name is kept whole, as plain text. The 50-domain service keeps 20 domains, matches no Tamarind, and arrives with no contact | DR-05 | R-24, R-50, R-87 | stored in `downlink-large-mix`, hand-over |
| ho-05 | Names in NFD, right-to-left text with U+202E, emoji, and `<img src=x>` | Each is shown as plain text, and nothing runs | DR-05 | R-58 | stored in `downlink-four-not-sent`, hand-over |
| ho-06 | The app quits halfway through receiving the 400 | After a restart nothing from it has landed. Delivered again, all 400 land | DR-05 | R-22 | stored in `downlink-large-mix`, hand-over |
