# Downlink test data: Wait and the overview

Flows: Overview, Wait. Shared rules and personas are in [core.md](core.md).

## Rules

- The guess days for post are read from the shipped law row. Only the broken-row fixture fixes a number. (2026-11-04)

## Datasets

### D8. Deadlines
Covers: DR-09, all lines. DR-01 (the late line).
Starts from: `deadline-fixtures-loaded`.

Holds fixtures T1 to T18, except T16, which covers DR-11 (see below). Each is one request with a sent date, a channel, a today value, and the due date expected under both readings: plain calendar month, and shifted to the next working day.

A passing run shows the following:
- Each request's due date matches the reading in its shipped law row.
- Days left are counted from the fixed today.
- The rule is shown in words.
- T1 is due `2026-05-08`, not `2026-05-09`. This proves the day received is day one.
- In T11, the guessed received date is the sent date plus the days in the shipped law row. It is marked as a guess, and the due date counts from it.
- T18's changed received date moves the due date.
- T15's due date moves no later than `2026-04-30`, and the request says it was extended and why.
- The step's help says what the deadline is, when a company may extend it, and what the user can do when it passes.
- A request past its due date with no answer shows late on the request and on the overview.

### D9. Record what happened, and the ID check
Covers: DR-10, DR-11, all lines.
Starts from: `history-paths-loaded`.

`p-uk` has nine requests, each walked through one event path. Today is `2026-05-14`.
- R1. Sent `2026-04-08`, acknowledged `2026-04-09` with note `DLCANARY-D9-1`.
- R2. Sent `2026-03-02`. ID asked `2026-03-09`. Paused, and not late on today, although the original due date `2026-04-02` has passed.
- R3. Same as R2, plus proof sent `2026-03-20`, so due `2026-04-20` and late on today.
- R4. Sent `2026-03-16`, extended by the company to `2026-06-12`, within the law's three months to `2026-06-16`.
- R5. Sent `2026-03-16`, extended by the company to `2026-07-31`. The date is kept, and the request says the law allows only up to `2026-06-16`.
- R6. Access, answered in part `2026-04-30`. Ticked: the copy and the purposes. Not ticked: recipients, retention, source, and rights. A reminder is offered.
- R7. Answered in full `2026-05-02`. All six ticked.
- R8. Refused `2026-04-22`. Reason "SYNTHETIC: cannot identify you DLCANARY-D9-2". A complaint is offered.
- R9. Sent `2026-03-02`. ID asked `2026-03-09`, with a note quoting a request for a passport scan, `DLCANARY-D9-3`. The "this asks for too much" reply is marked sent. The date defaults to `2026-05-14` and is corrected to `2026-03-12`. No proof is sent.
- Company reference `TEST-REF-88123` is on R6. A later letter to that company includes it.

A passing run shows the following:
- The full status list is there, and late can never be picked.
- Each event shows its date and note, in order.
- The ID screen says a reply from the address used with the company, or logging into the account, is usually enough.
  - It says a company should ask only for what it needs, and that a passport or ID card is rarely needed for an online account.
  - It offers the "this goes too far" reply, which the user copies or opens as a draft and sends themself.
- R2 and R9 each say the deadline is paused. Neither shows late on today, and neither shows a due date counted from the sent date.
- In R9, the reply sent on `2026-03-12` is in the history after the ID request of `2026-03-09`, with its date. The deadline stays paused, and R9 is still waiting on the user's ID.
- In R3, the deadline starts again from the proof date `2026-03-20`, by the shipped law row's rule, and does not count from the sent date or the ID request.
- The step's help says what an ID check does to the deadline, and what to do if the request seems too much. The step finishes with AI off.
- Nothing is sent over the network when the reply is marked sent. The reply text holds no ID details and no `DLCANARY-D9-3`.
- There is no upload or attach control, and nothing ID-shaped is kept.
- The help says to keep files and replies yourself.

### D12. Mixed overview
Covers: DR-01, all lines.
Starts from: `due-within-seven-days`.

`p-uk`, small profile, today `2026-05-14`.
- O1. Sent `2026-03-30`, due `2026-04-30`, late 14 days. This is the most late.
- O2. Sent `2026-04-08`, due `2026-05-08`, late 6 days.
- O3. Answered in part and late. It counts as late, not as answered in part.
- O4. Sent `2026-04-20`, due `2026-05-20`, 6 days left.
- O5. Sent `2026-04-14`, due `2026-05-14`, due today. Not late.
- O6. Sent `2026-04-21`, due `2026-05-21`, 7 days out. This is the boundary.
- O7. Sent `2026-05-04`, due `2026-06-04`.
- O8 and O9. Not sent.
- O10. Waiting on ID.
- O11. Closed done.
- O12. Closed given up, past due.

A passing run shows the following:
- Block counts and status counts follow the four-block table.
- O1, O2, and O3 are listed as late, with company, kind, and due date. O11 and O12 are not.
- O4 and O5 are listed as due within seven days.
- The suggested step is O1.

Then, with no data change, today is set to `2026-05-21`:
- O4 is now late. This proves late is worked out on open.

A third pass with no late and nothing due suggests O8. A fourth with nothing unsent suggests picking a company.

## Edge-case fixtures

| Fixture | What is wrong or unusual | Covers | Reach |
| --- | --- | --- | --- |
| T1 | Email, sent `2026-04-08`. Plain due `2026-05-08` (Fri). | DR-09 | stored in `deadline-fixtures-loaded`, then open its due date |
| T2 | Sent `2026-01-31`. No 31 February: plain `2026-02-28` (Sat), shifted `2026-03-02` (Mon). | DR-09 | stored in `deadline-fixtures-loaded`, then open its due date |
| T3 | Sent `2028-01-31`. Leap year: due `2028-02-29` (Tue). | DR-09 | stored in `deadline-fixtures-loaded`, then open its due date |
| T4 | Sent `2028-02-29`. Due `2028-03-29` (Wed). | DR-09 | stored in `deadline-fixtures-loaded`, then open its due date |
| T5 | Sent `2026-12-31`, the last day of the year. Plain `2027-01-31` (Sun), shifted `2027-02-01` (Mon). | DR-09 | stored in `deadline-fixtures-loaded`, then open its due date |
| T6 | Sent `2026-03-29`, the EU spring clock change. Due `2026-04-29`. No off-by-one. | DR-09 | stored in `deadline-fixtures-loaded`, then open its due date |
| T7 | Sent `2026-10-25`, the EU autumn clock change. Due `2026-11-25`. | DR-09 | stored in `deadline-fixtures-loaded`, then open its due date |
| T8 | `p-uk` sent `2026-04-25` (Sat). Due `2026-05-25`, a UK bank holiday, which the first pass does not move. | DR-09 | stored in `deadline-fixtures-loaded`, then open its due date |
| T9 | Clock fixed at `2026-03-29T00:30` Europe/Berlin, which is still 28 March in UTC. Today must be 29 March. | DR-01, DR-09 | unit |
| T10 | Clock fixed at `2026-05-14T23:59` Pacific/Auckland against a request due `2026-05-14`. Not late until the local date passes. | DR-01, DR-09 | unit |
| T11 | Post, sent `2026-06-01`, no arrival date. Received is the sent date plus the shipped row's guess days, marked as a guess. Due is one month from that. | DR-09 | stored in `deadline-fixtures-loaded`, then open its due date |
| T12 | Post, sent `2026-06-01`, arrival entered `2026-06-04`. Due `2026-07-04` (plain). | DR-09 | stored in `deadline-fixtures-loaded`, then open its due date |
| T13 | Post, arrival entered before the sent date. | DR-09, Gaps | date at `sent-waiting`, then Mark sent or the arrival date |
| T14 | Sent date in the future. | DR-08, Gaps | date at `sent-waiting`, then Mark sent or the arrival date |
| T15 | Sent `2026-01-31`, extension asked. Law maximum `2026-04-30`. | DR-09, DR-10 | stored in `deadline-fixtures-loaded`, then open its due date |
| T16 | ID asked, then ID asked a second time before the proof. | DR-11 | typed at `waiting-on-id`, then mark a second ID request |
| T17 | A deliberately broken law row with no guess days for post. Request as in T11. | DR-09, Gaps | unit |
| T18 | Web form, sent `2026-04-08`, received changed to `2026-04-10`. Plain due `2026-05-10` (Sun), shifted `2026-05-11` (Mon). | DR-09 | stored in `deadline-fixtures-loaded`, then open its due date |

## Journey states

- `waiting-on-id`. R2 from D9.
- `id-reply-sent`. R9 from D9. ID asked, the too-far reply marked sent `2026-03-12`, and the deadline still paused.
- `extended-beyond-law`. R5 from D9.
- `answered-in-part`. R6 from D9, with the reference noted.
- `refused`. R8 from D9.
- `mixed-overview-medium`. The medium profile, today `2026-05-14`.
- `deadline-fixtures-loaded`. `p-uk` and `p-eu` set, requests T1 to T18 seeded with their sent dates and channels, clock fixed at the default today.
- `history-paths-loaded`. `p-uk` set to GB, today `2026-05-14`, requests R1 to R9 from D9 seeded with their events and canaries.

## Gaps

- The deadline rule is shipped data still under legal reading. The stories do not say whether a deadline that falls on a weekend or public holiday moves, or whose holidays count for each country. T2, T5, and T8 carry both values until the law rows settle it.
- The ICO also starts the clock when a fee is paid, where a fee is allowed. No story has a fee, so there is no fixture.
- Whether day seven counts as "in the next seven days" is not said. O6 sits on that line.
- An arrival date before the sent date (T13), and a sent date in the future (T14), have no stated behavior.
- DR-11 does not say how a second ID request before the proof works (T16).
- What a law row with no guess days for post does (T17) is not said.
- The overview's block counts for closed requests, and for a check that is due, are not said beyond "leaves the counts of open requests".
- DR-11 does not say how the deadline starts again when the company accepts the too-far reply and asks for no other proof. The only restart it names is marking proof sent. R9 asserts only that the deadline stays paused.
- DR-11 does not say whether a too-far reply marked after the proof was already sent is allowed, or what it does to the restarted deadline. There is no fixture until it is.
