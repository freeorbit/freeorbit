# Downlink test data: checks

DR-12 has no Risk line, so it has checks and no edge-case fixtures. Data: DS-DR-28.

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-DR-49 | A reminder is offered on Bright Kettle (late) and Quillon Bank (part answer), not on Moss & Pike (acknowledged, not yet due) | DR-12 | | |
| C-DR-50 | Bright Kettle's reminder names the first request, sent 2026-03-10, due 2026-04-10 | DR-12 | R-DR-76 | |
| C-DR-51 | Quillon Bank's reminder names the four items not ticked | DR-12 | R-DR-76 | |
| C-DR-52 | I can edit it, and send it myself as in DR-08, through the fakes; marking it sent keeps the date | DR-12 | R-DR-18, R-DR-34 | |
| C-DR-53 | A reminder leaves the due date as it was; the request says the deadline already passed | DR-12 | | |
| C-DR-54 | In `downlink-fu-reminded-day14`, a complaint is suggested for Bright Kettle (day 14) and not yet for Quillon Bank (day 13) | DR-12, DR-13 | R-DR-36 | |
| C-DR-55 | A complaint can be started from any request at any time | DR-12, DR-13 | | |
| C-DR-56 | A second reminder can be sent by hand; only one is ever suggested | DR-12 | R-DR-36 | |
| C-DR-57 | In `downlink-ch-hand-kept`, a plain reminder is offered, and no complaint | DR-07, DR-12, DR-13 | | |
| C-DR-58 | The help says a reminder is not required by law, and why it often works | DR-12 | | walk |
| C-DR-59 | A template blank left in a reminder is named before I send it (`letter-text`).<br>• A bracket I typed is not named<br>• Classes: A template blank left in; Brackets that are not the template's | DR-12 | R-DR-90 | |

## Checks

*Follow up, complain to the regulator.*

DR-13 is high risk (evidence). Data: DS-DR-28. The complaint's text has the `letter-text` classes and its regulator the `regulator-row` classes, in [formats.md](../formats.md#input-classes).

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-DR-41 | A complaint is offered on Bright Kettle (late), Hollin & Daughters (refused), and Quillon Bank (part answer after a reminder); not on Moss & Pike | DR-13 | | |
| C-DR-42 | It goes to the ICO for `p-uk`, the `DE-BY` regulator for `p-eu`, and the NO regulator for `p-eea`, with the page or address from the shipped row | DR-13 | R-DR-25, R-DR-27 | |
| C-DR-43 | Starting a complaint opens the regulator's page from the shipped row; the fake browser gets that URL and no other | DR-13 | R-DR-19, R-DR-25 | |
| C-DR-44 | It holds the company, what was asked, each date from the history, and what went wrong; I can edit it | DR-13 | R-DR-76 | |
| C-DR-45 | It lists what to attach: letters the plugin holds as sent, and the reply I keep myself; it attaches nothing | DR-13 | R-DR-77 | |
| C-DR-46 | I send it myself; marking it sent keeps the date; `TEST-REG-0001` and later replies can be noted | DR-13 | R-DR-06, R-DR-14, R-DR-18 | |
| C-DR-47 | The help says what a regulator can and cannot do, that it may take months, and that it is free | DR-13 | | walk |
| C-DR-48 | After a move to CH, a complaint is still offered, cites UK GDPR, and names the blank regulator before I send it (`d28-move`) | DR-02, DR-13 | R-DR-90, R-DR-148 | |

*Follow up, close and check again later.*

DR-14 and DR-15 have no Risk line, so they have checks and no edge-case fixtures. Data: DS-DR-29.

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-DR-30 | Closing as done or given up takes an optional note; the request leaves the open counts and the late list | DR-01, DR-14 | | |
| C-DR-31 | The closed filter lists Netflix, Tamarind Outfitters, and Ostrava Lamps, each with its whole history | DR-14 | | |
| C-DR-32 | Reopening Ostrava Lamps returns it to sent, and it shows as late on today | DR-09, DR-14 | R-DR-72 | |
| C-DR-33 | At `downlink-gb-closed-set`, with a new Netflix erasure made Not sent, reopening the closed one waits and says why; once the new one is closed, reopening works | DR-06, DR-14 | | |
| C-DR-34 | Closing Fjordlys' erasure as done offers a check date of 2026-11-14, or none.<br>• With today 2026-08-29, 30, and 31 it gives 2027-02-28<br>• With today 2027-08-31 it gives 2028-02-29 | DR-15 | R-DR-46, R-DR-78 | |
| C-DR-35 | Netflix's check, due today, is listed on the overview after the late and due-soon rows, and is the next step once nothing is late (D-DR-034) | DR-01, DR-15 | R-DR-78 | |
| C-DR-36 | The check offers a new access request to Netflix with my details filled in | DR-07, DR-15 | R-DR-68 | |
| C-DR-37 | A check can be moved or dropped; Tamarind Outfitters' joint access and erasure letter, one<br>• Moving Netflix's check to 2026-05-15 keeps it off the due list until that day | DR-15 | R-DR-78 | |
| C-DR-38 | Reopening Netflix keeps its check date | DR-15 | | |
| C-DR-39 | The notifier stand-in records no call with the app closed | DR-15 | R-DR-18 | |
| C-DR-40 | The help says a company may keep some data by law | DR-15 | | walk |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `regulator-reference` | Empty | nothing noted | Allowed; the complaint stays sent | DR-13 | |
| `regulator-reference` | Long | 500 characters, `TEST-REG-` then a canary | Kept whole | DR-13 | R-DR-14, R-DR-147 |
| `regulator-reference` | Markup and controls | `<b>`, U+202E, a `javascript:` link | Shown as plain text, kept as typed | DR-13 | R-DR-58 |
| `regulator-reply-note` | Outside text | markup, bidi controls, a `javascript:` link, `SYNTHETIC:` text with `DLCANARY-D28-n` | Shown as plain text, in history order | DR-13 | R-DR-04, R-DR-58, R-DR-147 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `d28-attach` | On Bright Kettle, pairwise: reminders held none, one, or three × reply none, in part, or refused × history of 3 events, or 40 with undos and canary notes | The attach list names the request and each reminder as held, and the reply as mine; every date by value, in history order; undos shown as the request shows them | DR-13 | R-DR-74, R-DR-76, R-DR-77 | stored in `downlink-gb-in-flight`, start complaint |
| `d28-move` | Move to `DE-BY` or to CH × before starting the complaint, or after marking it sent | Before: the new place's regulator, or for CH a blank regulator named before sending; the complaint cites UK GDPR. After: the kept complaint is byte for byte the same | DR-02, DR-13 | R-DR-25, R-DR-34, R-DR-148 | typed at `downlink-gb-in-flight` or `downlink-fu-complaint-sent`, change where I live |
