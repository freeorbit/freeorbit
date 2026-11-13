# Downlink test data: search and pick from the list

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| `bucher`, `BUCHER`, and `Bücher` typed in NFD each find both Bücherwurm (stored NFC) and Bücherstube (stored NFD) | DR-03 | R-53 |
| Each result shows only the contact shapes its entry has, and its check date: email, form, post, or all three | DR-03 | R-59 |
| Entries for where I live come first, and all 30 stay listed:<br>• at `downlink-lives-gb`, everywhere and GB before NO and DE<br>• at `downlink-lives-de-by`, DE entries move up<br>• inside each group, by name: Bücherstube (NFD) before Bücherwurm (NFC) | DR-03 | R-59 |
| With the search empty at `downlink-four-not-sent`, the four companies on my list are listed | DR-03 | |
| Picking three new companies adds each as Not sent, counted in Ask | DR-03 | |
| Picking Bright Kettle at `downlink-four-not-sent` opens it, with a line saying it is already there | DR-03 | |
| Picking Bright Kettle, Quillon Bank, and Fjordlys adds the two new ones and opens Quillon Bank | DR-03 | |
| Tamarind Outfitters says the law may not reach it, and can still be added | DR-03 | |
| At `downlink-list-v2-arrived`, the sent Bright Kettle request keeps `privacy@brightkettle.test`. Ostrava Lamps stays on my list with `privacy@ostravalamps.test`, still Not sent | DR-03 | R-33, R-34 |
| With medium's 300 entries, search still finds every named entry | DR-03 | R-24 |
| The help says where the list comes from, that it may be out of date, and that the company's own privacy policy has the last word | DR-03 | |
| The shipped list holds no `.test`, `.invalid`, `example.`, `TEST-`, or canary value | DR-03 | R-32 |
| With AI off and no model, the step finishes and the assistant stub records zero calls | DR-03 | R-29 |
