# Downlink test data: Records

Flows: Records. Shared rules and personas are in [core.md](core.md).

## Rules

- Export files go only to a scratch directory chosen per run. (2026-11-04)

## Datasets

### D13. Export
Covers: DR-16, all lines.
Starts from: `export-ready`.

Uses the medium profile plus fixture X1 to X13 rows. Export runs through the fake save dialog to a scratch path.

A passing run shows the following:
- A UTF-8 file per RFC 4180 with a header row, for all requests and for one.
- Multi-line letters, commas, double quotes, Greek, Arabic, emoji, and combining marks round-trip.
- Cells starting with `=`, `+`, `-`, or `@` do not run as formulas.
- Every canary placed in notes and letters appears in the export, and the D18 reply canary does not.
- The file goes only to the chosen path. There is no network activity.
- The full export has one row per request, plus the header. A single-request export has one row.
- A request with a request letter, a reminder, and a complaint holds all three as sent, in its one row.
- In X11, the history is in date order, not the order it was entered.

### D14. Remove
Covers: DR-17, all lines. DR-04 (remove line).
Starts from: `remove-ready`.

`p-uk` has Bright Kettle with three requests: one not sent, one sent, one closed. Canaries `DLCANARY-D14-1` to `-6` are spread across letters, notes, details, and the reference. Lumen Grocer has one request.

A passing run shows the following:
- Removing the sent request asks first. After confirming, its canaries are gone from the plugin's data on disk, and the help says a sent letter is not unsent.
- Removing Bright Kettle says three requests go with it, then removes all of them and their canaries.
- Lumen Grocer is untouched.
- Deleting everything is left to the app (APP-08) and is not tested here.

## Edge-case fixtures

| Fixture | What is wrong or unusual | Covers | Reach |
| --- | --- | --- | --- |
| X1 to X10 | Export rows: a multi-line letter, an embedded `"`, a comma, each formula prefix, a 20,000-character letter, an empty note, and a closed request. | DR-16 | stored in `export-ready`, then Export |
| X11 | A request whose events were entered out of order: acknowledged entered after answered, and the sent date corrected last. | DR-16 | stored in `export-ready`, then Export |
| X12 | Two events on the same date. | DR-16, Gaps | stored in `export-ready`, then Export |
| X13 | One request with three letters as sent, each 20,000 characters. | DR-16, Gaps | stored in `export-ready`, then Export |

## Journey states

- `export-ready`. The medium profile plus rows X1 to X13, today `2026-05-14`.
- `remove-ready`. `p-uk` with Bright Kettle (three requests: not sent, sent, closed) and Lumen Grocer (one request), canaries `DLCANARY-D14-1` to `-6` in place.

## Gaps

- Where each letter and history entry sits within a row (own columns, or one cell) is not said. D13 asserts that each is present, as sent, and in order. In X13, three 20,000-character letters in one cell would pass a spreadsheet's 32,767-character cell limit, and the story says a spreadsheet opens the file.
- The order of two events on the same date in the export (X12) is not said.
