# Downlink test data: wait, when the answer is due

DR-09 is high risk (evidence). Data: D25. The dates it counts from are the `request-date` classes in [formats.md](../formats.md#input-classes).

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-166 | In `downlink-gb-in-flight`, Moss & Pike is due 2026-05-20 with 6 days left, and the rule shows in words from the shipped row | DR-09 | R-25 | |
| C-167 | For email and form, day one is the sent day; correcting the sent day moves the due date | DR-09 | R-47 | |
| C-168 | Hollin & Daughters' post letter is due from the arrival date I entered, 2026-05-06 | DR-09 | R-25 | |
| C-169 | Larkspur Rail shows extended, the reason, and 2026-06-02 | DR-09 | R-36 | |
| C-170 | Bright Kettle, and Quillon Bank answered in part, show late on the request and the overview; refused Hollin & Daughters shows a complaint, not late | DR-01, DR-09 | R-72 | |
| C-171 | The same sent day, 2026-04-20, gives GB, `DE-BY`, and NO each the due date their shipped row gives | DR-09 | R-25, R-47 | |
| C-172 | Every `request-date` class gives the due date the shipped row picks, for email, form, and post | DR-09 | R-46 to R-48, R-60 | |
| C-173 | In `downlink-large-mix`, all 1,200 due dates and late flags match the manifest | DR-09 | R-24 | |
| C-174 | The help says what the deadline is, when it may be extended, and what to do when it passes | DR-09 | | walk |

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `extended-to` | At the law's limit | 2026-06-02, for Larkspur Rail sent 2026-03-02 | The due date moves to it; extended and the reason are shown | DR-09, DR-10 | R-36 |
| `extended-to` | Past the limit | 2026-06-03; 2026-07-30 | The due date stays 2026-06-02; the company's date is a note that the law allows less; late, days left, and the reminder follow 2026-06-02 | DR-09, DR-10 | R-36 |
| `arrival-date` | Not given, by post | Sent 2026-05-11, no arrival date | Day one is the sent day plus the shipped days, marked as a guess | DR-09 | R-25 |
| `arrival-date` | Given | 2026-05-13, for a letter sent 2026-05-11 | Day one is that day, not a guess | DR-09 | R-25 |

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `d25-late-edge` | Today 2026-05-20, 2026-05-21, then 2026-06-30, reopening the app each time; Moss & Pike untouched, refused, waiting on my ID, answered in full, or closed, pairwise | Untouched: not late on the due day, with 0 days left; late from the day after, on the request and the overview. The other four are never late | DR-01, DR-09, DR-11 | R-37, R-72 | date at `downlink-gb-in-flight`, open overview |
| `d25-post-guess` | Hollin & Daughters by post 2026-05-11, no arrival; sent corrected to 2026-05-08; arrival 2026-05-13 entered; sent corrected to 2026-05-09 | The guess uses the shipped days, is marked as a guess, and moves with the first correction. The entered 2026-05-13 stays through the second | DR-08, DR-09 | R-25 | typed at `downlink-ask-four-drafted`, mark sent |
