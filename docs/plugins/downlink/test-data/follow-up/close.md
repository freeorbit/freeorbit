# Downlink test data: follow up, close and check again later

DR-14 and DR-15 have no Risk line, so they have checks and no edge-case fixtures. Data: D29.

| Check | Stories | Rules |
| --- | --- | --- |
| Closing as done or given up takes an optional note; the request leaves the open counts and the late list | DR-01, DR-14 | |
| The closed filter lists Netflix, Tamarind Outfitters, and Ostrava Lamps, each with its whole history | DR-14 | |
| Reopening Ostrava Lamps returns it to sent, and it shows as late on today | DR-09, DR-14 | R-72 |
| At `downlink-gb-closed-set`, with a new Netflix erasure made Not sent, reopening the closed one waits and says why; once the new one is closed, reopening works | DR-06, DR-14 | |
| Closing Fjordlys' erasure as done offers a check date of 2026-11-14, or none | DR-15 | R-78 |
| Closing Fjordlys' erasure with today 2026-08-29, 30, and 31 gives a check date of 2027-02-28; with today 2027-08-31 it gives 2028-02-29 | DR-15 | R-46, R-78 |
| Netflix's check, due today, is listed on the overview after the late and due-soon rows, and is the next step once nothing is late (D-DR-034) | DR-01, DR-15 | R-78 |
| Moving Netflix's check to 2026-05-15 keeps it off the due list until that day | DR-15 | R-78 |
| The check offers a new access request to Netflix with my details filled in | DR-07, DR-15 | R-68 |
| A check can be moved or dropped; Tamarind Outfitters, access and erasure in one letter, has one | DR-15 | |
| Reopening Netflix keeps its check date | DR-15 | |
| The notifier stand-in records no call with the app closed | DR-15 | R-18 |
| The help says a company may keep some data by law | DR-15 | |
| Both steps finish with AI off and no model | DR-14, DR-15 | R-29 |
