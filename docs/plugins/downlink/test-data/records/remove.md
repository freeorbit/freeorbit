# Downlink test data: records, remove

DR-17 is high risk (irreversible). Data: D31.

| Check | Stories | Rules |
| --- | --- | --- |
| Removing one of Quillon Bank's requests asks first, and names what goes with it | DR-17 | |
| After that, its letters, dates, and notes canaries are gone; the company-details and reference canaries stay | DR-17 | R-08, R-35 |
| Removing Quillon Bank asks first, and names its requests; after that, none of its canaries is found | DR-17 | R-08, R-35 |
| Every other company's canaries are still there | DR-17 | R-81 |
| What was removed leaves the counts, the late list, and the export | DR-01, DR-16, DR-17 | |
| The help says a letter already sent is not unsent | DR-17 | |
| The step finishes with AI off and no model | DR-17 | R-29 |

| Fixture | Varies | Expect | Stories | Rules | Reach |
| Removing Quillon Bank puts its registered domain on the skip list and nothing else of it stays; I can still pick it again from the list | DR-05, DR-17 | R-91, R-35 |
| Removing one request adds nothing to the skip list | DR-17 | R-91 |
| Removing a company typed with only a postal address puts its folded name on the skip list | DR-05, DR-17 | R-91 |
| --- | --- | --- | --- | --- | --- |
| `d31-cancel` | Cancel at the question | Nothing removed; every canary there | DR-17 | R-81 | stored in `downlink-rec-remove-canaries`, remove |
| `d31-cut-off` | The app stopped between the question and the end | After a restart, either all of it is gone and its domains are on the skip list, or nothing is removed; never half | DR-17 | R-35 | stored in `downlink-rec-remove-canaries`, remove |
| `d31-check` | Remove Netflix's closed erasure with its check due | The check leaves the overview | DR-15, DR-17 | R-35 | stored in `downlink-gb-closed-set`, remove |
| `d31-reference` | Remove the request where `TEST-REF-QB-01` was noted | `TEST-REF-QB-01` stays on Quillon Bank and is in its next letter | DR-10, DR-17 | R-35 | stored in `downlink-gb-in-flight`, remove |
| `d31-scan` | After each fixture above | No removed canary in storage, logs, temp, or a new export | DR-17 | R-08 | stored in `downlink-rec-remove-canaries`, scan |
| `d31-skip-hand` | Remove a company added by hand whose email and form are on two domains, one a subdomain | Both registered domains on the skip list, and no other trace | DR-04, DR-17 | R-91 | stored in `downlink-rec-remove-canaries`, remove |
