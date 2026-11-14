# Downlink test data: checks

DR-12 has no Risk line, so it has checks and no edge-case fixtures. Data: DS-DR-28.

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-DR-50 | Bright Kettle's reminder names the first request, sent 2026-03-10, due 2026-04-10 | DR-12 | R-DR-76 | |
| C-DR-51 | Quillon Bank's reminder names the four items not ticked | DR-12 | R-DR-76 | |
| C-DR-52 | I can edit it, and send it myself as in DR-08, through the fakes; marking it sent keeps the date | DR-12 | R-DR-18, R-DR-34 | |
| C-DR-53 | A reminder leaves the due date as it was; the request says the deadline already passed | DR-12 | | |
| C-DR-54 | In `downlink-fu-reminded-day14`, a complaint is suggested for Bright Kettle (day 14) and not yet for Quillon Bank (day 13) | DR-12, DR-13 | R-DR-36 | |
| C-DR-56 | A second reminder can be sent by hand; only one is ever suggested | DR-12 | R-DR-36 | |
| C-DR-58 | The help says a reminder is not required by law, and why it often works | DR-12 | | walk |

## Checks

*Follow up, complain to the regulator.*

DR-13 is high risk (evidence). Data: DS-DR-28. The complaint's text has the `letter-text` classes and its regulator the `regulator-row` classes, in [formats.md](../formats.md#input-classes).

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-DR-44 | It holds the company, what was asked, each date from the history, and what went wrong; I can edit it | DR-13 | R-DR-76 | |
| C-DR-46 | I send it myself; marking it sent keeps the date; `TEST-REG-0001` and later replies can be noted | DR-13 | R-DR-06, R-DR-14, R-DR-18 | |
| C-DR-47 | The help says what a regulator can and cannot do, that it may take months, and that it is free | DR-13 | | walk |

*Follow up, close and check again later.*

DR-14 and DR-15 have no Risk line, so they have checks and no edge-case fixtures. Data: DS-DR-29.

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-DR-30 | Closing as done or given up takes an optional note; the request leaves the open counts and the late list | DR-01, DR-14 | | |
| C-DR-32 | Reopening Ostrava Lamps returns it to sent, and it shows as late on today | DR-09, DR-14 | R-DR-72 | |
| C-DR-37 | A check can be moved or dropped; Tamarind Outfitters' joint access and erasure letter, one<br>• Moving Netflix's check to 2026-05-15 keeps it off the due list until that day | DR-15 | R-DR-78 | |
| C-DR-38 | Reopening Netflix keeps its check date | DR-15 | | |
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
