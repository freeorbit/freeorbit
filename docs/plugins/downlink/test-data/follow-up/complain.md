# Downlink test data: follow up, complain to the regulator

DR-13 is high risk (evidence). Data: DS-DR-28. The complaint's text has the `letter-text` classes and its regulator the `regulator-row` classes, in [formats.md](../formats.md#input-classes).

## Checks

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
