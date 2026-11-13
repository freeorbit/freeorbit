# Downlink test data: follow up, complain to the regulator

DR-13 is high risk (evidence). Data: D28.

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

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `d28-reminders` | Bright Kettle with no reminder, one, or three | The attach list names each reminder held, and none when there is none | DR-13 | R-77 | stored in `downlink-gb-in-flight`, start complaint |
| `d28-history` | 40 events with undos and canary notes | Every date in history order, undos as the request shows them | DR-13 | R-74, R-76 | stored in `downlink-gb-in-flight`, start complaint |
| `d28-kept-copy` | Complaint edited, marked sent, then where I live changed | The kept complaint is the same byte for byte | DR-13 | R-34 | stored in `downlink-fu-complaint-sent`, change where I live |
| `d28-moved` | `p-uk` moves to `DE-BY`, then starts a complaint about a request sent under UK GDPR | Sent to the `DE-BY` regulator row; the request still shows UK GDPR. The complaint cites UK GDPR, the law it was sent under | DR-02, DR-13 | R-25 | typed at `downlink-gb-in-flight`, start complaint |
| `d28-reg-shape` | A test copy of a regulator row with a page only, or a postal address only | Only the way the row has is shown | DR-13 | R-25, R-33 | stored in `downlink-gb-in-flight`, start complaint |
| `d28-reg-ref` | Regulator reference of 500 characters, with markup and bidi controls | Kept whole, shown as plain text | DR-13 | R-58 | typed at `downlink-fu-complaint-sent`, note reference |
