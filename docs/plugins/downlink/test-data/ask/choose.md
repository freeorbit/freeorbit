# Downlink test data: ask, choose what to ask

DR-06 has no Risk line, so it has checks and no edge-case fixtures. Data: DS-DR-23.

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-DR-01 | The four kinds show for Bright Kettle, each with one line of what it gets and one of what it does not | DR-06 | R-DR-25 | |
| C-DR-02 | Erasure's lines say the company may keep what another law requires, and may close my account | DR-06 | R-DR-25 | |
| C-DR-03 | Correction asks what is wrong and what it should say; `SYNTHETIC: DLCANARY-D23-1` lands in the letter | DR-06 | R-DR-04, R-DR-15 | |
| C-DR-04 | Access is suggested first on a company with no request | DR-06 | | |
| C-DR-05 | Access and erasure chosen together make one letter that names both | DR-06 | R-DR-25, R-DR-67 | |
| C-DR-06 | A second access to Quillon Bank in `downlink-gb-in-flight` waits, since its access is open | DR-06 | R-DR-36, R-DR-71 | |
| C-DR-07 | A new access to Tamarind Outfitters (closed done) or a new objection to Ostrava Lamps (given up) in `downlink-gb-closed-set` opens as its own request, with its own dates | DR-06 | R-DR-36, R-DR-71 | |
| C-DR-08 | An erasure to Quillon Bank while its access is open is a request of its own | DR-06 | R-DR-36 | |
| C-DR-09 | The help names each kind with the article from the shipped row | DR-06 | R-DR-27 | |
