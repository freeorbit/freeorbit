# Downlink test data: wait, when the answer is due

DR-09 is high risk (evidence). Data: D25.

| Check | Stories | Rules |
| --- | --- | --- |
| In `downlink-gb-in-flight`, Moss & Pike is due 2026-05-20 with 6 days left, and the rule shows in words from the shipped row | DR-09 | R-25 |
| For email and form, day one is the sent day; correcting the sent day moves the due date | DR-09 | R-47 |
| Hollin & Daughters' post letter is due from the arrival date I entered, 2026-05-06 | DR-09 | R-25 |
| Larkspur Rail shows extended, the reason, and 2026-06-02 | DR-09 | R-36 |
| Bright Kettle, and Quillon Bank answered in part, show late on the request and the overview; refused Hollin & Daughters shows a complaint, not late | DR-01, DR-09 | R-72 |
| The same sent day, 2026-04-20, gives GB, `DE-BY`, and NO each the due date their shipped row gives | DR-09 | R-25, R-47 |
| The help says what the deadline is, when it may be extended, and what to do when it passes | DR-09 | |
| The step finishes with AI off and no model | DR-09 | R-29 |

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `d25-month-ends` | Sent 2026-01-31, 2026-08-31, 2025-12-31, and 2028-02-29 with today 2028-03-01 | Due as the shipped row picks; the manifest holds both readings | DR-09 | R-46, R-47 | date at `downlink-ask-four-drafted`, mark sent |
| `d25-holiday` | Sent 2026-04-25, due on the bank holiday 2026-05-25; sent 2026-04-30, due on a Saturday | As the shipped row picks, with the next working day also recorded | DR-09 | R-47, R-48 | date at `downlink-ask-four-drafted`, mark sent |
| `d25-dst` | Sent 2026-03-29 and 2026-10-25, at 00:30 and 23:30 local | Day one is the local day; the hour change moves nothing | DR-09 | R-46, R-60 | date at `downlink-ask-four-drafted`, mark sent |
| `d25-late-edge` | Today 2026-05-20, then 2026-05-21; Moss & Pike untouched | Due day: not late, 0 days left. Day after: late, on the request and the overview | DR-01, DR-09 | R-37, R-72 | date at `downlink-gb-in-flight`, open overview |
| `d25-ext-limit` | Extended on 2026-03-20 to 2026-06-02, 2026-06-03, and 2026-07-30 | At the limit it moves; past it the due date stays 2026-06-02, the company's date is a note, and late, days left, and the reminder follow 2026-06-02 | DR-09, DR-10 | R-36 | typed at `downlink-wait-larkspur-sent`, record extended |
| `d25-post-guess` | Hollin & Daughters by post 2026-05-11, no arrival; sent corrected to 2026-05-08; arrival 2026-05-13 entered; sent corrected to 2026-05-09 | The guess uses the shipped days, is marked as a guess, and moves with the first correction. The entered 2026-05-13 stays through the second | DR-08, DR-09 | R-25 | typed at `downlink-ask-four-drafted`, mark sent |
| `d25-large` | 1,200 requests | Every due date and late flag matches the manifest | DR-09 | R-24 | stored in `downlink-large-mix`, open overview |
