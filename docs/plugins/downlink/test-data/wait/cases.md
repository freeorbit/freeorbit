# Downlink test data: cases

DR-09 is high risk (evidence). Data: DS-DR-25. The dates it counts from are the `request-date` classes in [formats.md](../formats.md#input-classes).

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `extended-to` | At the law's limit | 2026-06-02, for Larkspur Rail sent 2026-03-02 | The due date moves to it; extended and the reason are shown | DR-09, DR-10 | R-DR-36 |
| `extended-to` | Past the limit | 2026-06-03; 2026-07-30 | The due date stays 2026-06-02; the company's date is a note that the law allows less; late, days left, and the reminder follow 2026-06-02 | DR-09, DR-10 | R-DR-36 |
| `arrival-date` | Not given, by post | Sent 2026-05-11, no arrival date | Day one is the sent day plus the shipped days, marked as a guess | DR-09 | R-DR-25 |
| `arrival-date` | Given | 2026-05-13, for a letter sent 2026-05-11 | Day one is that day, not a guess | DR-09 | R-DR-25 |

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `d25-late-edge` | Today 2026-05-20, 2026-05-21, then 2026-06-30, reopening the app each time; Moss & Pike untouched, refused, waiting on my ID, answered in full, or closed, pairwise | Untouched: not late on the due day, with 0 days left; late from the day after, on the request and the overview. The other four are never late | DR-01, DR-09, DR-11 | R-DR-37, R-DR-72 | date at `downlink-gb-in-flight`, open overview |
| `d25-post-guess` | Hollin & Daughters by post 2026-05-11, no arrival; sent corrected to 2026-05-08; arrival 2026-05-13 entered; sent corrected to 2026-05-09 | The guess uses the shipped days, is marked as a guess, and moves with the first correction. The entered 2026-05-13 stays through the second | DR-08, DR-09 | R-DR-25 | typed at `downlink-ask-four-drafted`, mark sent |

DR-10 is high risk (evidence). Data: DS-DR-26. Notes follow the `typed-text` classes in [formats.md](../formats.md#input-classes).

DR-11 is high risk (privacy). Data: DS-DR-27. The ask and proof dates are the `event-date` classes in [events](#input-classes). Not late while paused is `d25-late-edge` in [due](#input-classes).

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `event-date` | Not given | Left as offered | Today, 2026-05-14 | DR-10 | R-DR-20 |
| `event-date` | From the sent day to today | 2026-03-10, Bright Kettle's sent day; 2026-05-14 | Kept | DR-10 | R-DR-74 |
| `event-date` | Before the sent day, or after today | 2026-03-09 for Bright Kettle; 2026-05-15 | Refused, with the reason | DR-10 | R-DR-74 |
| `event-date` | Today, just past local midnight | 2026-05-15, with the clock at 00:30 local, 2026-05-14 22:30 UTC | Kept as today | DR-10 | R-DR-60 |
| `event-date` | ID ask on the sent day, the due day, or past due | 2026-03-10, 2026-04-10, 2026-04-11 for Bright Kettle; proof 2026-05-04 | Kept; the deadline pauses; after proof, a whole new period from 2026-05-04 | DR-11 | R-DR-73 |
| `event-date` | Proof on the ID-ask day | Asked and proof both 2026-04-27 | Kept; a whole new period from 2026-04-27 | DR-11 | R-DR-73 |
| `event-date` | Proof before its ID ask, or after today | 2026-04-26; 2026-05-15, against an ask on 2026-04-27 | Refused, with the reason | DR-11 | R-DR-73 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `d26-order-undo` | Three events on one day, then events on later days; undo once, twice in a row, and after a restart | One day's events list in the order entered.<br>• Undo takes back the last change entered<br>• A second undo in a row is not offered<br>• After a restart the undo shows in the history, and the change stays undone | DR-10 | R-DR-56, R-DR-74, R-DR-89 | typed at `downlink-gb-in-flight`, record events, undo |
| `d26-two-kinds` | Tamarind Outfitters' access and erasure, answered in part | The list holds each kind's items; answered in full needs every item of both kinds ticked | DR-10 | R-DR-25 | typed at `downlink-gb-closed-set`, reopen and record |
| `d27-pause-order` | Before the ID ask: nothing, Larkspur Rail's extension to 2026-06-02, or an earlier ask and proof; status before the ask: sent, acknowledged, or extended, pairwise | After proof, a whole new period from the proof date.<br>• An earlier extension is dropped, and no extension note decides late<br>• The history shows each pause<br>• The status goes back to the one before this ask<br>• An extended one goes back to extended, with the new period's due date | DR-09, DR-11 | R-DR-73, R-DR-102 | typed at `downlink-gb-in-flight`, record ID asked, then proof sent |
| `d27-drop-file` | A file named `DLCANARY-D27-9.png` dropped on the request | Nothing is kept; the scan finds the name nowhere | DR-11 | R-DR-08, R-DR-75 | typed at `downlink-wait-proof-pushback`, drop a file |
