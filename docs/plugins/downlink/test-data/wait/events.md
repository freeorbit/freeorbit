# Downlink test data: wait, record what happened

DR-10 is high risk (evidence). Data: DS-DR-26. Notes follow the `typed-text` classes in [formats.md](../formats.md#input-classes).

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-DR-175 | The nine statuses are offered; late is shown, never offered | DR-10 | | |
| C-DR-176 | Each change keeps its date and an optional note, by the `event-date` and `typed-text` classes; the history lists them in date order | DR-10 | R-DR-74 | |
| C-DR-177 | Quillon Bank's part answer shows the six access items, with a copy and the purposes ticked; the four others offer a reminder | DR-10, DR-12 | R-DR-25 | |
| C-DR-178 | Answered in full only once all items are ticked; with one unticked, a reminder is offered | DR-10 | | |
| C-DR-179 | Refused asks for the reason and offers a complaint | DR-10, DR-13 | R-DR-04 | |
| C-DR-180 | `TEST-REF-QB-01` appears in the next letter to Quillon Bank | DR-10 | R-DR-14 | |
| C-DR-181 | Undoing Moss & Pike's part answer returns it to acknowledged, and the history shows the undo | DR-10 | R-DR-56, R-DR-74 | |
| C-DR-182 | An empty note (`typed-text` Empty or blanks only): no note is kept | DR-10 | R-DR-74 | |
| C-DR-183 | In `downlink-medium-mix`, each request's history of about 450 events matches the manifest order | DR-10 | R-DR-24 | |
| C-DR-184 | No reply text or file is kept; the help says to keep them myself | DR-10 | R-DR-05, R-DR-08 | |

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `event-date` | Not given | Left as offered | Today, 2026-05-14 | DR-10 | R-DR-20 |
| `event-date` | From the sent day to today | 2026-03-10, Bright Kettle's sent day; 2026-05-14 | Kept | DR-10 | R-DR-74 |
| `event-date` | Before the sent day, or after today | 2026-03-09 for Bright Kettle; 2026-05-15 | Refused, with the reason | DR-10 | R-DR-74 |
| `event-date` | Today, just past local midnight | 2026-05-15, with the clock at 00:30 local, 2026-05-14 22:30 UTC | Kept as today | DR-10 | R-DR-60 |
| `event-date` | ID ask on the sent day, the due day, or past due | 2026-03-10, 2026-04-10, 2026-04-11 for Bright Kettle; proof 2026-05-04 | Kept; the deadline pauses; after proof, a whole new period from 2026-05-04 | DR-11 | R-DR-73 |
| `event-date` | Proof on the ID-ask day | Asked and proof both 2026-04-27 | Kept; a whole new period from 2026-04-27 | DR-11 | R-DR-73 |
| `event-date` | Proof before its ID ask, or after today | 2026-04-26; 2026-05-15, against an ask on 2026-04-27 | Refused, with the reason | DR-11 | R-DR-73 |

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `d26-order-undo` | Three events on one day, then events on later days; undo once, twice in a row, and after a restart | One day's events list in the order entered.<br>• Undo takes back the last change entered<br>• A second undo in a row is not offered<br>• After a restart the undo shows in the history, and the change stays undone | DR-10 | R-DR-56, R-DR-74, R-DR-89 | typed at `downlink-gb-in-flight`, record events, undo |
| `d26-two-kinds` | Tamarind Outfitters' access and erasure, answered in part | The list holds each kind's items; answered in full needs every item of both kinds ticked | DR-10 | R-DR-25 | typed at `downlink-gb-closed-set`, reopen and record |
