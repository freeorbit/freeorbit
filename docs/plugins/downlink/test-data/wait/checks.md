# Downlink test data: checks

DR-09 is high risk (evidence). Data: DS-DR-25. The dates it counts from are the `request-date` classes in [formats.md](../formats.md#input-classes).

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-DR-166 | In `downlink-gb-in-flight`, Moss & Pike is due 2026-05-20 with 6 days left, and the rule shows in words from the shipped row | DR-09 | R-DR-25 | |
| C-DR-167 | For email and form, day one is the sent day; correcting the sent day moves the due date | DR-09 | R-DR-47 | |
| C-DR-168 | Hollin & Daughters' post letter is due from the arrival date I entered, 2026-05-06 | DR-09 | R-DR-25 | |
| C-DR-169 | Larkspur Rail shows extended, the reason, and 2026-06-02 | DR-09 | R-DR-36 | |
| C-DR-170 | Bright Kettle, and Quillon Bank answered in part, show late on the request and the overview; refused Hollin & Daughters shows a complaint, not late | DR-01, DR-09 | R-DR-72 | |
| C-DR-171 | The same sent day, 2026-04-20, gives GB, `DE-BY`, and NO each the due date their shipped row gives | DR-09 | R-DR-25, R-DR-47 | |
| C-DR-172 | Every `request-date` class gives the due date the shipped row picks, for email, form, and post | DR-09 | R-DR-46 to R-DR-48, R-DR-60 | |
| C-DR-173 | In `downlink-large-mix`, all 1,200 due dates and late flags match the manifest | DR-09 | R-DR-24 | |
| C-DR-174 | The help says what the deadline is, when it may be extended, and what to do when it passes | DR-09 | | walk |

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

## Checks

*Wait, record what happened.*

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

*Wait, proof of who I am.*

DR-11 is high risk (privacy). Data: DS-DR-27. The ask and proof dates are the `event-date` classes in [events.md](checks.md). Not late while paused is `d25-late-edge` in [due.md](checks.md).

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-DR-185 | Waiting on my ID, dated 2026-04-27: the deadline pauses, the request says so, and it shows no days left | DR-11 | R-DR-73 | |
| C-DR-186 | The plugin lists reasonable proof: a reply from the address I use, or logging in; it says a passport is rarely needed online | DR-11 | | |
| C-DR-187 | Proof sent on 2026-05-04: a whole new period from 2026-05-04, by the shipped rule. The status goes back to the one it had before the ID ask | DR-11 | R-DR-25, R-DR-73, R-DR-102 | |
| C-DR-188 | The pushback reply is mine to send; marking it sent adds it to the history with its date, and the pause stays | DR-11 | R-DR-06, R-DR-18 | |
| C-DR-189 | No control asks for, stores, or attaches an ID document | DR-11 | R-DR-03, R-DR-75 | |
| C-DR-190 | After each fixture here and each proof `event-date` class, no file is in plugin storage, logs, or temp; notes are kept only as notes | DR-11 | R-DR-08, R-DR-75 | |
| C-DR-191 | The help says what an ID check does to the deadline, and what to do if it asks too much | DR-11 | | walk |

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
