# Downlink test data: Follow up

Flows: Follow up. Shared rules and personas are in [core.md](core.md).

## Rules

- Regulator contacts come from the shipped law rows and go only to the fake browser or mail app. A test never opens one. (2026-11-04)
- The no-notification check for DR-15 asserts only that nothing is scheduled outside the app. It never waits on the real clock. (DR-15; 2026-11-04)

## Datasets

### D10. Reminder and complaint
Covers: DR-12, DR-13, all lines.
Starts from: `late-no-reply`, `reminder-sent-two-weeks`.

`p-eu` and `p-uk` each have four requests. Today is `2026-05-14`.
- F1. Late, no reply. Sent `2026-03-30`, due `2026-04-30`.
- F2. Answered in part, with a reminder sent `2026-04-27`. That is 17 days ago, so a complaint is suggested.
- F3. Answered in part, with a reminder sent `2026-05-07`. That is 7 days ago, so a complaint is not suggested yet but can be opened.
- F4. Refused.

A passing run shows the following:
- A reminder is offered on F1 and on answered in part. It names the first request's date, its due date, and, for the part answer, the unticked items.
- Marking the reminder sent leaves the due date unchanged and says the deadline has passed.
- A complaint is offered on F1, F2, and F4. It is addressed to the persona's regulator from the shipped row, and holds every history date. It lists the letters the plugin has copies of, separately from what the user keeps.
- Regulator reference `TEST-REG-20417` is kept.
- No attachment is made.

### D11. Close, reopen, check later
Covers: DR-14, DR-15, all lines.
Starts from: `closed-erasure-check-due`.
- K1. Access, closed done `2026-05-01`.
- K2. Late, closed given up `2026-05-10`, with note `DLCANARY-D11-1`.
- K3. Erasure, closed done `2025-11-12`, check at the default six months, `2026-05-12`. Due on today.
- K4. Erasure, closed done `2026-02-27`, check `2026-08-27`. Not due.
- K5. Erasure, closed done `2026-03-31`. The six-month default lands on `2026-09-30`, the month-end case.
- K6. Erasure, closed done, check set to none.
- K7. Answered in part, closed, then reopened. It returns to answered in part.

A passing run shows the following:
- K1 and K2 leave the open counts.
- K2 leaves the late list, and shows under the closed filter with its history.
- The overview lists the K3 check as due.
- K3's check offers a new access request to the same company, with details filled in.
- Moving K4's check, and dropping it, both work.
- No notification fires with the app closed. The test only checks that nothing is scheduled outside the app.

## Journey states

- `late-no-reply`. F1 from D10.
- `reminder-sent-two-weeks`. F2 from D10.
- `complaint-sent`. F2 with a complaint marked sent and `TEST-REG-20417` noted.
- `closed-erasure-check-due`. K3 from D11.
