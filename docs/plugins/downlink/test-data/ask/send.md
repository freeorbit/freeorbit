# Downlink test data: ask, send it myself

DR-08 is high risk (irreversible). Data: D24. The plugin sends nothing (R-06).

| Check | Stories | Rules |
| --- | --- | --- |
| Only each company's ways show: email for Bright Kettle, form for Larkspur Rail, post for Hollin & Daughters, all three for Quillon Bank | DR-08 | R-59 |
| The draft reaches the fake mail app as a `mailto:` to the privacy email, and nothing is sent | DR-08 | R-06, R-18, R-41 |
| The form opens its `https` address in the fake browser | DR-08 | R-18, R-19 |
| Post copies the letter, or saves it through the fake dialog | DR-08 | R-18 |
| Mark sent defaults to 2026-05-14; the date and the letter with its `DLCANARY-D24-n` are kept | DR-08 | R-34 |
| A corrected sent date:<br>• moves the due date<br>• moves a guessed arrival date, and keeps an entered one (`d25-post-guess`)<br>• leaves the kept letter with the dates it was made with | DR-08 | R-34 |
| The help says to keep the reply or receipt, and to note a reference | DR-08 | |
| The step finishes with AI off and no model | DR-08 | R-29 |

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `d24-draft-limit` | Moss & Pike's draft URI at 1,800 and 1,801 characters, in ASCII and with `sh-names` text | 1,800 opens whole; 1,801 opens with the subject only and says to paste; the clipboard already holds the whole letter | DR-08 | R-41, R-69, R-70 | stored in `downlink-ask-four-drafted`, open draft |
| `d24-draft-chars` | Subject and body with `&`, `?`, `%`, `#`, line breaks, emoji, and right-to-left text | The fake mail app decodes the letter back byte for byte | DR-08 | R-41, R-50 | stored in `downlink-ask-four-drafted`, open draft |
| `d24-day-edge` | Mark sent at 23:30 and at 00:30 local | The default date is the local day both times | DR-08 | R-60 | date at `downlink-ask-four-drafted`, mark sent |
| `d24-date-edge` | Sent date 2025-12-31, 2026-01-31, 2026-03-29, and 2026-05-15 | Past dates kept as entered; 2026-05-15 refused with the reason | DR-08, DR-10 | R-46 | typed at `downlink-ask-four-drafted`, mark sent |
| `d24-after-event` | Moss & Pike's sent date corrected to 2026-04-19, 2026-04-22, and 2026-04-23 | The first two kept; 2026-04-23, after the acknowledgement, refused with the reason | DR-08 | R-34 | typed at `downlink-gb-in-flight`, correct sent date |
| `d24-twice` | Mark sent twice, or quit between the dialog and its save | One sent event; after a restart, sent or not sent, never half | DR-08 | R-34 | stored in `downlink-ask-four-drafted`, mark sent |
| `d24-bad-form` | A stored form address of `http:`, `javascript:`, or no scheme | The fake browser gets no call | DR-08 | R-43 | unit |
