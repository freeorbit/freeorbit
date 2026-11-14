# Downlink test data: follow up, reminders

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
