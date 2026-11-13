# Downlink test data: ask, rules

The core rules apply, chiefly R-04, R-06, R-18, R-19, R-34, R-36, R-41, R-50, and R-60. None of Ask's own rules is accepted yet.

## Rules

| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-67 | Evidence and citations | Letter checks compare against the shipped template for the law and kinds:<br>• only the company, today, the due date, and my details are filled in<br>• no test asserts wording of its own | DR-06, DR-07 | 2026-11-14 |
| R-68 | State | Details given to one company are offered to another as a choice, never filled in; that letter's fields stay blank until I pick | DR-07 | 2026-11-14 |
| R-69 | Input shape | The 1,800-character draft limit is measured on the whole encoded `mailto:` URI; fixtures sit at 1,800 and 1,801, also with non-ASCII text, so encoded and typed lengths differ | DR-08 | 2026-11-14 |
| R-70 | Stand-ins | The clipboard is a fake that records its text; an over-long draft asserts the whole letter is on it before the draft opens | DR-08 | 2026-11-14 |
| R-71 | State | Kind-limit fixtures make a second request of a kind while the first is open, closed done, and closed given up; only the open one blocks | DR-06 | 2026-11-14 |
