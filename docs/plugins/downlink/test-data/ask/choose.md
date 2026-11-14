# Downlink test data: ask, choose what to ask

DR-06 has no Risk line, so it has checks and no edge-case fixtures. Data: D23.

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-01 | The four kinds show for Bright Kettle, each with one line of what it gets and one of what it does not | DR-06 | R-25 | |
| C-02 | Erasure's lines say the company may keep what another law requires, and may close my account | DR-06 | R-25 | |
| C-03 | Correction asks what is wrong and what it should say; `SYNTHETIC: DLCANARY-D23-1` lands in the letter | DR-06 | R-04, R-15 | |
| C-04 | Access is suggested first on a company with no request | DR-06 | | |
| C-05 | Access and erasure chosen together make one letter that names both | DR-06 | R-25, R-67 | |
| C-06 | A second access to Quillon Bank in `downlink-gb-in-flight` waits, since its access is open | DR-06 | R-36, R-71 | |
| C-07 | A new access to Tamarind Outfitters (closed done) or a new objection to Ostrava Lamps (given up) in `downlink-gb-closed-set` opens as its own request, with its own dates | DR-06 | R-36, R-71 | |
| C-08 | An erasure to Quillon Bank while its access is open is a request of its own | DR-06 | R-36 | |
| C-09 | The help names each kind with the article from the shipped row | DR-06 | R-27 | |
