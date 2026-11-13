# Guided account updates: the list

GM-17, GM-18, and GM-34 are low risk: checks only. D23 `tiny` unless a row names `typical`.

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| Each of the five statuses can be set on S1; the stand-ins log no request and no mail sent | GM-17 | R-32 |
| Statuses survive pause, restart, and the v2 update | GM-17 | R-72 |
| In `gmail-updates-midway`, progress reads 7 to do, 2 done, 1 skipped, 1 delete, 1 unsubscribe; S12 counts like any other | GM-18 | |
| Filtering by "to do", then by Shopping, shows only those rows | GM-18 | |
| Moving S3, the only Government service, to Finance removes the Government group and its filter choice | GM-18 | |
| A collapsed Newsletters group under "to do" shows its name and 1 | GM-18 | |
| Next goes from the last row to the first; Next into collapsed Newsletters opens it; under a filter, Next skips hidden rows | GM-18 | |
| While to do, S6 shows "Unsubscribe suggested", S3 and S10 show "Change email suggested", and S11 shows no tag | GM-34 | |
| Done S2 and skipped S6 show no tag | GM-34 | |
| Moving S6 to Finance changes its tag to Change email; moving S3 to Newsletters keeps Change email | GM-34 | |
| After the v2 update, S9's tag reads "Unsubscribe suggested" | GM-34 | R-70 |
| No suggestion sets a status | GM-34 | |
| The help strip says the suggestion is only a suggestion; hidden stays hidden after a restart | GM-34 | R-72 |
| In `gmail-updates-typical`, the filters, groups, and Next work over 180 rows | GM-18 | |
