# Downlink test data: ask, send it myself

DR-08 is high risk (irreversible). Data: D24. The plugin sends nothing (R-06).

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-22 | Only each company's ways show: email for Bright Kettle, form for Larkspur Rail, post for Hollin & Daughters, all three for Quillon Bank | DR-08 | R-59 | |
| C-23 | The draft reaches the fake mail app as a `mailto:` to the privacy email.<br>• It holds for each `mailto-draft` class<br>• Past the limit, the fake clipboard holds the whole letter before the draft opens<br>• Nothing is sent | DR-08 | R-06, R-18, R-41, R-69, R-70 | |
| C-24 | The form opens its `https` address in the fake browser | DR-08 | R-18, R-19 | |
| C-25 | A stored form address that is not `https` (`form-url` Not an `https` URL): the fake browser gets no call | DR-08 | R-43 | |
| C-26 | Post copies the letter, or saves it through the fake dialog | DR-08 | R-18 | |
| C-27 | Mark sent defaults to the local day, 2026-05-14.<br>• Also when run at 23:30 and at 00:30 local<br>• A typed date follows the `request-date` classes<br>• The date and the letter with its `DLCANARY-D24-n` are kept | DR-08, DR-10 | R-34, R-46, R-60 | |
| C-28 | A corrected sent date:<br>• moves the due date<br>• moves a guessed arrival date, and keeps an entered one (`d25-post-guess`)<br>• leaves the kept letter with the dates it was made with | DR-08 | R-34 | |
| C-29 | The help says to keep the reply or receipt, and to note a reference | DR-08 | | walk |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `d24-after-event` | Moss & Pike's sent date corrected to 2026-04-19, 2026-04-22, and 2026-04-23 | The first two kept; 2026-04-23, after the acknowledgement, refused with the reason | DR-08, DR-10 | R-34 | typed at `downlink-gb-in-flight`, correct sent date |
| `d24-twice` | Mark sent twice, or quit between the dialog and its save | One sent event; after a restart, sent or not sent, never half | DR-08 | R-22 | stored in `downlink-ask-four-drafted`, mark sent |
