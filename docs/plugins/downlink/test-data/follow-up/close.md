# Downlink test data: follow up, close and check again later

DR-14 and DR-15 have no Risk line, so they have checks and no edge-case fixtures. Data: DS-DR-29.

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-DR-30 | Closing as done or given up takes an optional note; the request leaves the open counts and the late list | DR-01, DR-14 | | |
| C-DR-31 | The closed filter lists Netflix, Tamarind Outfitters, and Ostrava Lamps, each with its whole history | DR-14 | | |
| C-DR-32 | Reopening Ostrava Lamps returns it to sent, and it shows as late on today | DR-09, DR-14 | R-DR-72 | |
| C-DR-33 | At `downlink-gb-closed-set`, with a new Netflix erasure made Not sent, reopening the closed one waits and says why; once the new one is closed, reopening works | DR-06, DR-14 | | |
| C-DR-34 | Closing Fjordlys' erasure as done offers a check date of 2026-11-14, or none.<br>• With today 2026-08-29, 30, and 31 it gives 2027-02-28<br>• With today 2027-08-31 it gives 2028-02-29 | DR-15 | R-DR-46, R-DR-78 | |
| C-DR-35 | Netflix's check, due today, is listed on the overview after the late and due-soon rows, and is the next step once nothing is late (D-DR-034) | DR-01, DR-15 | R-DR-78 | |
| C-DR-36 | The check offers a new access request to Netflix with my details filled in | DR-07, DR-15 | R-DR-68 | |
| C-DR-37 | A check can be moved or dropped; Tamarind Outfitters' joint access and erasure letter, one<br>• Moving Netflix's check to 2026-05-15 keeps it off the due list until that day | DR-15 | R-DR-78 | |
| C-DR-38 | Reopening Netflix keeps its check date | DR-15 | | |
| C-DR-39 | The notifier stand-in records no call with the app closed | DR-15 | R-DR-18 | |
| C-DR-40 | The help says a company may keep some data by law | DR-15 | | walk |
