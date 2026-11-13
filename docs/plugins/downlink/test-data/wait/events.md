# Downlink test data: wait, record what happened

DR-10 is high risk (evidence). Data: D26.

| Check | Stories | Rules |
| --- | --- | --- |
| The nine statuses are offered; late is shown, never offered | DR-10 | |
| Each change keeps its date, today by default, and an optional note; the history lists them in date order | DR-10 | R-74 |
| Quillon Bank's part answer shows the six access items, with a copy and the purposes ticked; the four others offer a reminder | DR-10, DR-12 | R-25 |
| Answered in full only once all items are ticked; with one unticked, a reminder is offered | DR-10 | |
| Refused asks for the reason and offers a complaint | DR-10, DR-13 | R-04 |
| `TEST-REF-QB-01` appears in the next letter to Quillon Bank | DR-10 | R-14 |
| Undoing Moss & Pike's part answer returns it to acknowledged, and the history shows the undo | DR-10 | R-56, R-74 |
| No reply text or file is kept; the help says to keep them myself | DR-10 | R-05, R-08 |
| The step finishes with AI off and no model | DR-10 | R-29 |

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `d26-event-dates` | Event dated before the sent day, on it, today, and tomorrow | On the sent day and today: kept; before the sent day and tomorrow: refused with the reason | DR-10 | R-74 | typed at `downlink-gb-in-flight`, record event |
| `d26-same-day` | Three events on one day | The history keeps the order they were entered | DR-10 | R-74 | typed at `downlink-gb-in-flight`, record event |
| `d26-undo-again` | Undo twice in a row; undo after a restart | One undo takes back the last change; a second in a row is not offered. After a restart the undo shows in the history and the change stays undone | DR-10 | R-56, R-89 | stored in `downlink-gb-in-flight`, undo |
| `d26-notes` | Notes empty, of 10,000 characters, with markup, bidi controls, a `javascript:` link, and formula starts | An empty note is no note; the rest kept whole and shown as plain text | DR-10 | R-39, R-58 | typed at `downlink-gb-in-flight`, record event |
| `d26-two-kinds` | Tamarind Outfitters' access and erasure, answered in part | The list holds each kind's items; answered in full needs every item of both kinds ticked | DR-10 | R-25 | typed at `downlink-gb-closed-set`, reopen and record |
| `d26-volume` | About 450 events | Each request's history matches the manifest order | DR-10 | R-24 | stored in `downlink-medium-mix`, open request |
