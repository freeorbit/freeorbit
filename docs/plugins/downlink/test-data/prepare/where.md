# Downlink test data: where you live

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| Each `country` class in [../formats.md](../formats.md) gets its outcome, for every code in it, as the shipped rows give | DR-02 | R-23, R-25, R-27, R-49 |
| At `downlink-lives-ch` a request can be kept by hand, with no due date worked out | DR-02 | R-55 |
| At `downlink-de-by-sent`, a change to `DE-BE` leaves the Bücherwurm request's law and due date unchanged. A complaint goes to the `DE-BE` regulator row | DR-02, DR-13 | R-64 |
| The help says the law depends on where I live, and that whether it reaches a company outside Europe is for the company to answer | DR-02 | |
| With AI off and no model, the step finishes and the assistant stub records zero calls | DR-02 | R-29 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| pr-15 | Move: GB to `DE-BY`, to NO, to CH, and to `DE-BY` then back to GB. Start: `downlink-where-mixed-letters`, and `downlink-medium-mix` with its unsent letters part edited. Pairwise | After each move:<br>• each sent request keeps its law, regulator, and due date, and says so<br>• Bright Kettle stays UK GDPR, the ICO, 2026-05-20<br>• each letter as sent is the same, byte for byte<br>• at medium, every sent request matches its manifest row from before<br>• unedited unsent letters are redrafted under the new law<br>• in CH they become kept by hand, with no due date<br>• edited ones keep my text and canary, with a note to check it<br>• back in GB, "Use the template" gives the GB template | DR-02, DR-07 | R-24, R-34, R-64, R-88 | stored in `downlink-where-mixed-letters` or `downlink-medium-mix`, change where I live |
| pr-17 | DE picked with no state, then quit; and Save pressed twice | Where I live stays GB, never DE without a state. One change, none applied twice | DR-02 | R-86 | typed at `downlink-where-mixed-letters`, Save |
| pr-18 | After a move to `DE-BY`, Bright Kettle's sent date corrected to 2026-04-18, at 23:30 and at 00:30 local | It stays under UK GDPR and the ICO. The due date follows the UK row from 2026-04-18, and the kept letter is unchanged | DR-02, DR-08 | R-60, R-64 | date at `downlink-where-mixed-letters`, correct sent date |
