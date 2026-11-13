# Downlink test data: follow up, complain to the regulator

DR-13 is high risk (evidence). Data: D28. The complaint's text has the `letter-text` classes and its regulator the `regulator-row` classes, in [formats.md](../formats.md#input-classes).

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| A complaint is offered on Bright Kettle (late), Hollin & Daughters (refused), and Quillon Bank (part answer after a reminder); not on Moss & Pike | DR-13 | |
| It goes to the ICO for `p-uk`, the `DE-BY` regulator for `p-eu`, and the NO regulator for `p-eea`, with the page or address from the shipped row | DR-13 | R-25, R-27 |
| Starting a complaint opens the regulator's page from the shipped row; the fake browser gets that URL and no other | DR-13 | R-19, R-25 |
| It holds the company, what was asked, each date from the history, and what went wrong; I can edit it | DR-13 | R-76 |
| It lists what to attach: letters the plugin holds as sent, and the reply I keep myself; it attaches nothing | DR-13 | R-77 |
| I send it myself; marking it sent keeps the date; `TEST-REG-0001` and later replies can be noted | DR-13 | R-06, R-14, R-18 |
| No complaint is offered in `downlink-ch-hand-kept` | DR-07, DR-13 | |
| The help says what a regulator can and cannot do, that it may take months, and that it is free | DR-13 | |
| The step finishes with AI off and no model | DR-13 | R-29 |
| After a move to CH, a complaint is still offered, cites UK GDPR, and names the blank regulator before I send it (`d28-move`) | DR-02, DR-13 | R-90, R-148 |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `regulator-reference` | Empty | nothing noted | Allowed; the complaint stays sent | DR-13 | |
| `regulator-reference` | Long | 500 characters, `TEST-REG-` then a canary | Kept whole | DR-13 | R-14, R-147 |
| `regulator-reference` | Markup and controls | `<b>`, U+202E, a `javascript:` link | Shown as plain text, kept as typed | DR-13 | R-58 |
| `regulator-reply-note` | Outside text | markup, bidi controls, a `javascript:` link, `SYNTHETIC:` text with `DLCANARY-D28-n` | Shown as plain text, in history order | DR-13 | R-04, R-58, R-147 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `d28-attach` | On Bright Kettle, pairwise: reminders held none, one, or three × reply none, in part, or refused × history of 3 events, or 40 with undos and canary notes | The attach list names the request and each reminder as held, and the reply as mine; every date by value, in history order; undos shown as the request shows them | DR-13 | R-74, R-76, R-77 | stored in `downlink-gb-in-flight`, start complaint |
| `d28-move` | Move to `DE-BY` or to CH × before starting the complaint, or after marking it sent | Before: the new place's regulator, or for CH a blank regulator named before sending; the complaint cites UK GDPR. After: the kept complaint is byte for byte the same | DR-02, DR-13 | R-25, R-34, R-148 | typed at `downlink-gb-in-flight` or `downlink-fu-complaint-sent`, change where I live |
