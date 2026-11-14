# Downlink test data: matching services to the list

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-60 | Matching follows the `domain`, `uplink-service-name`, and `uplink-service` classes in [formats.md](../formats.md#input-classes) | DR-05 | R-44, R-45, R-54, R-93 | |
| C-61 | A matched service keeps its Uplink name, with the list company's contact and check date (`quillon bank` stays lower case) | DR-05 | R-59 | |
| C-62 | An unmatched service arrives with no contact. No letter can be made until a contact is given, through DR-04 | DR-05, DR-04 | | |
| C-63 | A name match counts only when no domain matches | DR-05 | R-54 | |
| C-64 | A real service name matches the test list's invented contact, never a real one | DR-05 | R-07, R-26 | |
| C-65 | `mail.brightkettle.test`, `BrightKettle.TEST` and `brightkettle.test.` match Bright Kettle | DR-05 | R-44 | |
| C-66 | Every form of `bücher.test` matches Bücherwurm | DR-05 | R-44, R-53 | |
| C-67 | `a.github.io`, beside Birch Pages on `b.github.io`, and a bare `github.io` or `co.uk` match nothing on the list | DR-05 | R-51, R-52 | |
| C-68 | `news.bbc.co.uk` matches BBC, with its invented contact | DR-05 | R-07, R-45, R-52 | |
