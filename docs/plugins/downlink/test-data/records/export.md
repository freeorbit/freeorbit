# Downlink test data: records, export

DR-16 is high risk (privacy). Data: DS-DR-30.

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-DR-151 | Exporting all of `downlink-gb-closed-set` gives one row per request | DR-16 | R-DR-55, R-DR-80 | |
| C-DR-152 | Exporting one request gives one row | DR-16 | R-DR-80 | |
| C-DR-153 | Each row holds the company, what was asked, the letters as sent in one cell, the history in date order in another, and my notes | DR-16 | R-DR-56 | |
| C-DR-154 | Every kept field is there: references, the check date, the extension and late notes, and `downlink-ch-hand-kept`'s empty due date | DR-02, DR-16 | R-DR-55 | |
| C-DR-155 | The file is CSV per RFC 4180 in UTF-8 and reads back equal to the manifest, so with every `export-csv` class | DR-16 | R-DR-11, R-DR-38, R-DR-39, R-DR-40 | |
| C-DR-156 | It is saved only through the fake dialog; nothing is sent; no export text outside the chosen path | DR-16 | R-DR-06, R-DR-18, R-DR-79 | |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `records-export-path` | Unusual names | A folder with spaces; `Rhea 山田` in NFC and NFD; a 200-byte file name | Saved there | DR-16 | R-DR-79 |
| `records-export-path` | None chosen | The dialog cancelled | No file; nothing left in temp; the step as it was | DR-16 | R-DR-79, R-DR-138 |
| `records-export-path` | A folder it cannot write | A read-only folder | A plain message; no file; nothing left in temp | DR-16 | R-DR-79, R-DR-138 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `d30-cut-off` | Export all; the fake volume fills after 1 KB | The failure is said; no export text outside the chosen path; the part-written file is removed | DR-16 | R-DR-79, R-DR-138 | stored in `downlink-large-mix`, export |
