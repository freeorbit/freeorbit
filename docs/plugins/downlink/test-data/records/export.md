# Downlink test data: records, export

DR-16 is high risk (privacy). Data: D30.

| Check | Stories | Rules |
| --- | --- | --- |
| Exporting all of `downlink-gb-closed-set` gives one row per request | DR-16 | R-55, R-80 |
| Exporting one request gives one row | DR-16 | R-80 |
| Each row holds the company, what was asked, the letters as sent in one cell, the history in date order in another, and my notes | DR-16 | R-56 |
| Every kept field is there: references, the check date, and the extension and late notes | DR-16 | R-55 |
| The file is CSV per RFC 4180 in UTF-8, and non-Latin names open as typed | DR-16 | R-11, R-38 |
| It is saved only through the fake dialog; nothing is sent | DR-16 | R-06, R-18, R-79 |
| The step finishes with AI off and no model | DR-16 | R-29 |

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `d30-long-cell` | Bright Kettle's letters, 36,000 characters | The cell is kept whole and reads back equal | DR-16 | R-40, R-80 | stored in `downlink-rec-long-letters`, export |
| `d30-formula` | Names and notes starting `=`, `+`, `-`, `@`, a tab, or a CR | No cell runs as a formula; each such cell starts with `'` and reads back as `'` plus the text, as the manifest holds | DR-16 | R-39 | stored in `downlink-gb-closed-set`, export |
| `d30-quoting` | Letters with commas, quotes, CRLF, a lone CR, and a lone LF | Quoted, and read back byte for byte | DR-16 | R-38, R-80 | stored in `downlink-gb-closed-set`, export |
| `d30-hand-kept` | Export from `downlink-ch-hand-kept` | The row has an empty due date and its letter as sent | DR-02, DR-16 | R-55 | stored in `downlink-ch-hand-kept`, export |
| `d30-large` | 1,200 requests | Reads back equal to the manifest | DR-16 | R-24, R-80 | stored in `downlink-large-mix`, export |
| `d30-cancel` | Dialog cancelled, or a path that cannot be written | No file, a plain message, nothing left in temp | DR-16 | R-79 | stored in `downlink-gb-closed-set`, export |
| `d30-cut-off` | A write that fails after 1 KB | The failure is said; no export text outside the chosen path | DR-16 | R-79 | unit |
