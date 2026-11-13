# Downlink test data: ask, choose what to ask

DR-06 has no Risk line, so it has checks and no edge-case fixtures. Data: D23.

| Check | Stories | Rules |
| --- | --- | --- |
| The four kinds show for Bright Kettle, each with one line of what it gets and one of what it does not | DR-06 | R-25 |
| Erasure's lines say the company may keep what another law requires, and may close my account | DR-06 | R-25 |
| Correction asks what is wrong and what it should say; `SYNTHETIC: DLCANARY-D23-1` lands in the letter | DR-06 | R-04, R-15 |
| Access is suggested first on a company with no request | DR-06 | |
| Access and erasure chosen together make one letter that names both | DR-06 | R-25, R-67 |
| A second access to Quillon Bank in `downlink-gb-in-flight` waits, since its access is open | DR-06 | R-36, R-71 |
| A new access to Tamarind Outfitters (closed done) or a new objection to Ostrava Lamps (given up) in `downlink-gb-closed-set` opens as its own request, with its own dates | DR-06 | R-36, R-71 |
| An erasure to Quillon Bank while its access is open is a request of its own | DR-06 | R-36 |
| The help names each kind with the article from the shipped row | DR-06 | R-27 |
| The step finishes with AI off and no model; the stub records zero calls | DR-06 | R-29 |
