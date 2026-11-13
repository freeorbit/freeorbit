# Downlink test data: matching services to the list

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| A matched service keeps its Uplink name, with the list company's contact and check date (`quillon bank` stays lower case) | DR-05 | R-59 |
| An unmatched service arrives with no contact. No letter can be made until a contact is given, through DR-04 | DR-05, DR-04 | |
| A name match counts only when no domain matches | DR-05 | R-54 |
| A real service name matches the test list's invented contact, never a real one | DR-05 | R-07, R-26 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| ho-07 | `mail.brightkettle.test`, `BrightKettle.TEST`, and `brightkettle.test.` against `c-bright`, at `downlink-lives-gb` | The trailing dot is removed, so all three match Bright Kettle as one company | DR-05 | R-44 | stored in `downlink-lives-gb`, hand-over |
| ho-08 | `bücher.test`, `XN--BCHER-KVA.TEST`, and `bücher.test` in NFD | Each matches Bücherwurm | DR-05 | R-44, R-53 | stored in `downlink-lives-gb`, hand-over |
| ho-09 | `a.github.io`, `github.io`, `co.uk`, and `news.bbc.co.uk` | The first three match nothing. `news.bbc.co.uk` matches BBC | DR-05 | R-45, R-51, R-52 | stored in `downlink-lives-gb`, hand-over |
| ho-10 | Names `quillon bank`, `QUILLON BANK` + U+00A0, and `Quillon  Bank`, none with a matching domain | The first two match Quillon Bank by name. The double space does not | DR-05 | R-54, R-63 | stored in `downlink-lives-gb`, hand-over |
| ho-11 | A service named `Netflix`, with domain `fjordlys.test` | It matches Fjordlys, not Netflix | DR-05 | | stored in `downlink-lives-gb`, hand-over |
| ho-12 | One service with domains `quillon.test` and `tamarind.test` | It matches Quillon Bank, its first domain that matches | DR-05 | | stored in `downlink-lives-gb`, hand-over |
| ho-13 | Two services, `Bright Kettle` and `BK Mail`, both on `brightkettle.test` | One company, named `Bright Kettle` (the first service) | DR-05 | | stored in `downlink-lives-gb`, hand-over |
