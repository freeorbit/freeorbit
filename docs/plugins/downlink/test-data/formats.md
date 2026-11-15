# Downlink test data: formats

The input and output formats, the public spec each follows, and what a shape check confirms. The spec links are in [shared/sources.md](shared/sources.md).

## Rules

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-DR-38 | Input shape | product | The export is CSV per RFC 4180, in UTF-8: a header row; commas, quotes, and line breaks quoted inside letters; non-Latin names that open in a spreadsheet | DR-16 | 2026-11-04 |
| R-DR-39 | Trust | safety | Export cells starting with `=`, `+`, `-`, `@`, a tab, or a CR get a leading `'` and never run as formulas. Fixtures start names and notes with each one | DR-16 | 2026-11-04 |
| R-DR-40 | Input shape | craft | Export fixtures include a request whose letters together pass 32,767 characters, the spreadsheet cell limit | DR-16 | 2026-11-04 |
| R-DR-55 | Input shape | craft | One export fixture fills every kept field: references, the check date, the extension and late notes, and a hand-kept request with no due date | DR-02, DR-16 | 2026-11-14 |
| R-DR-58 | Trust | safety | Typed company names, notes, and pasted replies include markup, bidi control characters, and a `javascript:` link, each shown as plain text | DR-04, DR-07, DR-08, DR-10, DR-18 | 2026-11-14 |

## Input classes

Each input is named once. An Expect holds for every flow that reads the input. A flow's own outcome is in that flow's checks.

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `letter-text` | A template blank left in | `[your name]` as shipped; a reminder's or complaint's own blank; one blank as the last line of a 20,000-character edit and of a 100,000-character one | Each blank is named before the letter is copied, drafted, put in a form, or sent | DR-07, DR-12, DR-13 | none |
| `letter-text` | Brackets that are not the template's | Hand-typed `[customer number]` and `[blank]`; `[sic]`; `[1]`; full-width `［your name］`; unclosed `[your name` | Left alone; nothing named | DR-07, DR-12, DR-13 | none |
| `letter-text` | Very long | An edit to 20,000 characters, with right-to-left text and emoji | Kept whole and shown whole | DR-07, DR-20 | none |
| `letter-text` | Mixed scripts | Right-to-left text, emoji, combining marks, NFD accents | Kept byte for byte and shown as typed; never folded | DR-07, DR-12, DR-13 | none |
| `letter-text` | Empty | Every line deleted; only blank lines | Not saved; Next is off; Mark sent refuses it | DR-07, DR-08 | none |
| `letter-text` | Drops what the law needs | The kind; the article; the due date; all three; from a reworded letter and from a hand edit | Warns before I send, naming each one dropped, with AI on or off | DR-07, DR-08, DR-20 | none |
| `letter-text` | Placeholder-shaped text I typed | My own edit holds text shaped like Reword's placeholder for my name | Left as I typed it | DR-20 | R-DR-84 |
| `form-url` | Case and internationalized | `HTTPS://MossPike.TEST/f`, `https://bücher.test/privacy`, `https://xn--bcher-kva.test/privacy` | Accepted as `https` | DR-04 | none |
| `typed-text` | Markup and hidden marks | `<b>Moss</b> & Pike`; `<script>`; Markdown; U+202E + `ekiP & ssoM`; U+2066 and other bidi controls; `[x](javascript:alert(1))` | Shown as plain text; nothing runs or opens | DR-04, DR-10, DR-18, DR-19 | R-DR-58 |
| `typed-text` | Wrong encoding | Latin-1 bytes of `Kühn` pasted as UTF-8; a lone U+FFFD | Kept as pasted, as plain text; nothing fails | DR-18 | |
| `typed-text` | Formula starts | Leading `=`, `+`, `-`, `@`, a tab, a CR | Kept as typed; only the export adds `'` | DR-10, DR-16 | R-DR-39 |
| `uplink-service-name` | Text that could act | NFD, U+202E, emoji, `<img src=x>`, a `javascript:` link | Shown as plain text; nothing runs | DR-05 | R-DR-58 |
| `uplink-service` | Domain beats name | Named `Netflix`, on `fjordlys.test` | Matches Fjordlys | DR-05 | |
| `uplink-service` | Several matching domains | `quillon.test`, then `tamarind.test` | Matches Quillon Bank, the first match | DR-05 | |
| `uplink-payload` | Large | 400 services (large profile) | All arrive | DR-05 | none |
| `uplink-payload` | Fields beyond name and domains | Mail snippet, status, guide, address, a token-like field, each holding `DLCANARY-D22-n` | Dropped; the R-DR-08 scan finds no canary | DR-05 | R-DR-08, R-DR-31 |
| `uplink-payload` | Two services, one company | `Bright Kettle` and `BK Mail`, both on `brightkettle.test` | One company, named `Bright Kettle` (the first) | DR-05 | |
| `country` | UK | `GB` | UK GDPR and the ICO | DR-02 | none |
| `country` | Germany, no state | `DE` with no state picked | Asks for a state; nothing is saved until one is picked | DR-02 | R-DR-86 |
| `regulator-row` | Contact shape | A test copy with a page only; one with a postal address only | Only the way the row has is shown; the fake browser gets that page and no other | DR-13 | R-DR-19, R-DR-146 |
| `export-csv` | Separators in a cell | Commas, `"` quotes, CRLF, a lone CR, a lone LF, in letters and notes | Quoted; reads back byte for byte | DR-16 | R-DR-38, R-DR-80 |
| `export-csv` | Formula starts | A name, note, or letter edit starting `=`, `+`, `-`, `@`, a tab, or a CR; a note of `-5` | Starts with `'`; reads back as `'` plus the text; never runs | DR-16 | R-DR-39 |
| `export-csv` | Formula character later | `Moss = Pike`, `Pike-Moss`, `a@b` | Unchanged | DR-16 | R-DR-39 |
| `export-csv` | At and past the cell limit | Letters of 32,767 characters; 32,768; 36,000 across a letter and two reminders | Kept whole; reads back equal | DR-16 | R-DR-40, R-DR-80 |
| `export-csv` | Any script, markup, and controls | Every `sh-names` variant; `<script>`; U+202E; a `javascript:` link in a note | Written as typed; reads back equal to the manifest | DR-16 | R-DR-38, R-DR-58 |
| `export-csv` | Empty kept fields | A hand-kept request with no due date; no note, reference, or check date | The column is there, the cell empty; the letter as sent is present | DR-02, DR-16 | R-DR-55 |
| `export-csv` | Many rows | 1,200 requests, letters up to 20,000 characters | One row each after the header; reads back equal | DR-16 | R-DR-80 |
