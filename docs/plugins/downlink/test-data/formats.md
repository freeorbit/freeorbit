# Downlink test data: formats

The input and output formats, the public spec each follows, and what a shape check confirms. The spec links are in [shared/sources.md](shared/sources.md).

## Rules

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-DR-38 | Input shape | product | The export is CSV per RFC 4180, in UTF-8: a header row; commas, quotes, and line breaks quoted inside letters; non-Latin names that open in a spreadsheet | DR-16 | 2026-11-04 |
| R-DR-39 | Trust | safety | Export cells starting with `=`, `+`, `-`, `@`, a tab, or a CR get a leading `'` and never run as formulas. Fixtures start names and notes with each one | DR-16 | 2026-11-04 |
| R-DR-40 | Input shape | craft | Export fixtures include a request whose letters together pass 32,767 characters, the spreadsheet cell limit | DR-16 | 2026-11-04 |
| R-DR-41 | Input shape | craft | Mail drafts are `mailto:` URIs per RFC 6068; fixtures cover subject and body encoding, line breaks, non-ASCII text, and a letter near common URI length limits | DR-08 | 2026-11-04 |
| R-DR-42 | Input shape | product | Typed emails are checked as an addr-spec under RFC 5322 section 3.4.1; fixtures hold near misses and valid unusual forms, such as plus tags and subdomains | DR-04 | 2026-11-04 |
| R-DR-43 | Trust | craft | Form addresses are `https` URLs per RFC 3986; fixtures hold `http`, a bare domain, a `javascript:` scheme, and an internationalized domain per RFC 5890 | DR-04, DR-08 | 2026-11-04 |
| R-DR-44 | Input shape | craft | Uplink domains include an internationalized domain and its punycode form (RFC 3492), a subdomain, and mixed case, matched as one company where the story says so | DR-05 | 2026-11-04 |
| R-DR-45 | Input shape | craft | Domain matching uses the Public Suffix List as published; a trap domain on a real top-level domain uses a real service's public domain, otherwise `.test` | DR-05 | 2026-11-04 |
| R-DR-46 | Time | craft | Dates are ISO 8601 calendar dates; deadline fixtures hold 31 January plus one month, 29 February, a send on 31 December, and both EU daylight-saving switches | DR-08, DR-09, DR-10 | 2026-11-04 |
| R-DR-47 | Time | craft | Deadline fixtures record both the calendar-month due date and the next-working-day one, and assert the one the shipped law row picks | DR-09 | 2026-11-04 |
| R-DR-48 | Time | craft | Holiday fixtures use only holidays fixed and published for that year, such as the UK late May bank holiday in 2026 | DR-09 | 2026-11-04 |
| R-DR-49 | Input shape | craft | Countries are ISO 3166-1 alpha-2 codes, covering every EU and EEA member, the UK, and at least one uncovered country | DR-02 | 2026-11-04 |
| R-DR-50 | Input shape | craft | Letters are plain UTF-8 text; fixtures hold right-to-left text, emoji, combining marks, and very long fields | DR-07, DR-08, DR-20 | 2026-11-04 |
| R-DR-51 | Input shape | craft | Public Suffix List private-section fixtures: `a.github.io` does not match `b.github.io`, and `github.io` or `co.uk` on its own matches only itself | DR-05 | 2026-11-14 |
| R-DR-52 | Input shape | craft | Trap domains rely only on long-standing Public Suffix List entries, such as `co.uk` and `github.io`, so a list update cannot flip a result | DR-05 | 2026-11-14 |
| R-DR-53 | Input shape | craft | Search fixtures hold the NFC and NFD forms of a name (UAX #15) and mixed case, so `bucher` finds both forms of `Bücher` | DR-03 | 2026-11-14 |
| R-DR-54 | Input shape | craft | Name-match fixtures differ only in case, or in blank characters at either end: spaces, a tab, and a no-break space | DR-04, DR-05 | 2026-11-14 |
| R-DR-55 | Input shape | craft | One export fixture fills every kept field: references, the check date, the extension and late notes, and a hand-kept request with no due date | DR-02, DR-16 | 2026-11-14 |
| R-DR-56 | Input shape | craft | Each export row has one cell for its letters as sent and one for its history, in date order, with an undo as its own event | DR-10, DR-16 | 2026-11-14 |
| R-DR-57 | Evidence and citations | craft | Letter-check fixtures drop, in turn, the kind, the article, and the due date, from a reworded letter and from a hand-edited one | DR-20 | 2026-11-14 |
| R-DR-58 | Trust | safety | Typed company names, notes, and pasted replies include markup, bidi control characters, and a `javascript:` link, each shown as plain text | DR-04, DR-07, DR-08, DR-10, DR-18 | 2026-11-14 |
| R-DR-63 | Input shape | craft | Blank fixtures use each Unicode `White_Space` character, alone and at either end. The zero-width marks U+200B, U+200C, U+200D, U+2060, U+FEFF, and U+180E are content | DR-04 | 2026-11-14 |
| R-DR-90 | Input shape | craft | Bracket-blank fixtures cover:<br>• the template's own blanks left in<br>• one blank at the end of a huge edit<br>• a blank typed by hand, `[sic]`, and `[1]`<br>• full-width and unclosed brackets | DR-07 | 2026-11-14 |
| R-DR-101 | Input shape | craft | Where an accepted rule names fixtures for one input's values, its class rows meet it.<br>• Such as R-DR-36, R-DR-46 to R-DR-48, R-DR-60, and R-DR-73<br>• Each value is tested once, where the input's rule lives | DR-09, DR-10, DR-11 | 2026-11-14 |
| R-DR-110 | Input shape | craft | German states are ISO 3166-2 codes, all 16 from `DE-BW` to `DE-TH`, each with its own shipped regulator row | DR-02 | 2026-11-14 |

## Input classes

Each input is named once. An Expect holds for every flow that reads the input. A flow's own outcome is in that flow's checks.

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `letter-text` | A template blank left in | `[your name]` as shipped; a reminder's or complaint's own blank; one blank as the last line of a 20,000-character edit and of a 100,000-character one | Each blank is named before the letter is copied, drafted, put in a form, or sent | DR-07, DR-12, DR-13 | R-DR-90 |
| `letter-text` | Brackets that are not the template's | Hand-typed `[customer number]` and `[blank]`; `[sic]`; `[1]`; full-width `［your name］`; unclosed `[your name` | Left alone; nothing named | DR-07, DR-12, DR-13 | R-DR-90 |
| `letter-text` | Very long | An edit to 20,000 characters, with right-to-left text and emoji | Kept whole and shown whole | DR-07, DR-20 | R-DR-50 |
| `letter-text` | Mixed scripts | Right-to-left text, emoji, combining marks, NFD accents | Kept byte for byte and shown as typed; never folded | DR-07, DR-12, DR-13 | R-DR-50 |
| `letter-text` | Empty | Every line deleted; only blank lines | Not saved; Next is off; Mark sent refuses it | DR-07, DR-08 | R-DR-50 |
| `letter-text` | Drops what the law needs | The kind; the article; the due date; all three; from a reworded letter and from a hand edit | Warns before I send, naming each one dropped, with AI on or off | DR-07, DR-08, DR-20 | R-DR-57 |
| `letter-text` | Placeholder-shaped text I typed | My own edit holds text shaped like Reword's placeholder for my name | Left as I typed it | DR-20 | R-DR-84 |
| `mailto-draft` | At the limit | Whole encoded URI of 1,800 characters, in ASCII and with `sh-names` text | Opens whole | DR-08 | R-DR-41, R-DR-69 |
| `mailto-draft` | Past the limit | 1,801 characters, in ASCII and with `sh-names` text | Opens with the subject only and says to paste; the clipboard holds the whole letter | DR-08 | R-DR-69, R-DR-70 |
| `mailto-draft` | Reserved and non-ASCII characters | `&`, `?`, `%`, `#`, `=`, `+` in subject and body; line breaks as `%0D%0A`; emoji; right-to-left text | The fake mail app decodes subject and body back byte for byte (RFC 6068 sections 2 and 5) | DR-08 | R-DR-41, R-DR-50 |
| `form-url` | Not an `https` URL | `http://mosspike.test/f`; `http://brightkettle.test/privacy`; `mosspike.test/f`; `https:// mosspike.test`; `javascript:alert(1)`; `data:text/html,x` | Never reaches the fake browser; nothing runs | DR-04, DR-08 | R-DR-43 |
| `form-url` | Case and internationalized | `HTTPS://MossPike.TEST/f`, `https://bücher.test/privacy`, `https://xn--bcher-kva.test/privacy` | Accepted as `https` | DR-04 | R-DR-43, R-DR-44 |
| `email-address` | Malformed | `privacy@`, `@mosspike.test`, `a@@mosspike.test`, `a b@mosspike.test`, `privacy@mosspike..test` | Refused under the field; Save waits | DR-04 | R-DR-42 |
| `email-address` | Unusual but valid | `a+tag@sub.mosspike.test`, `"a b"@mosspike.test`, `privacy@[192.0.2.1]` | Accepted | DR-04 | R-DR-42 |
| `email-address` | Internationalized | `privacy@bücher.test`, `josé@bücher.test`, `privacy@xn--bcher-kva.test` | Accepted | DR-04 | R-DR-42, R-DR-44 |
| `typed-text` | Empty or blanks only | Nothing; U+0020, U+0009, U+000A, U+00A0, U+2028, U+3000, each alone, then a mix | Counts as empty | DR-04, DR-10, DR-18, DR-19, DR-20 | R-DR-63 |
| `typed-text` | Zero-width marks | U+200B, U+200C, U+200D, U+2060, U+FEFF, U+180E, alone and at either end of `Moss & Pike` | Counts as content: kept, not trimmed, not blank | DR-04 | R-DR-63 |
| `typed-text` | Markup and hidden marks | `<b>Moss</b> & Pike`; `<script>`; Markdown; U+202E + `ekiP & ssoM`; U+2066 and other bidi controls; `[x](javascript:alert(1))` | Shown as plain text; nothing runs or opens | DR-04, DR-10, DR-18, DR-19 | R-DR-58 |
| `typed-text` | Mixed scripts | The `sh-names` values: right to left, CJK, NFD combining marks, emoji | Kept and shown as typed | DR-04, DR-18, DR-19 | R-DR-11 |
| `typed-text` | Wrong encoding | Latin-1 bytes of `Kühn` pasted as UTF-8; a lone U+FFFD | Kept as pasted, as plain text; nothing fails | DR-18 | |
| `typed-text` | Long | 5,000 characters mixing right-to-left text, emoji, and combining marks; 10,000; 200,000 | Notes, references, and contact fields are kept and shown whole, with no limit.<br>• A paste, question, or reword request stops at 8,000 characters, with a message | DR-04, DR-10, DR-18, DR-19 | R-DR-50 |
| `typed-text` | Formula starts | Leading `=`, `+`, `-`, `@`, a tab, a CR | Kept as typed; only the export adds `'` | DR-10, DR-16 | R-DR-39 |
| `domain` | A subdomain | `mail.brightkettle.test`; `privacy.mosspike.test`; `forms.mosspike.test`; `news.bbc.co.uk`; `shop.bbc.co.uk` | Folds to its registered domain: `brightkettle.test`, `mosspike.test`, `bbc.co.uk` | DR-04, DR-05, DR-17 | R-DR-44, R-DR-45, R-DR-52 |
| `domain` | Case or a trailing dot | `BrightKettle.TEST`; `brightkettle.test.`; `MossPike.TEST.` | Folds to the lower-case registered domain, with no dot | DR-05, DR-17 | R-DR-44 |
| `domain` | Internationalized | `bücher.test`; `bücher.test` in NFD; `xn--bcher-kva.test`; `XN--BCHER-KVA.TEST` | One registered domain for every form | DR-05, DR-17 | R-DR-44, R-DR-53 |
| `domain` | A private-section suffix | `a.github.io`; `b.github.io` | Each is its own registered domain; never `github.io` | DR-05, DR-17 | R-DR-51, R-DR-52 |
| `domain` | A suffix on its own | `github.io`; `co.uk` | Matches only itself | DR-05 | R-DR-51 |
| `uplink-domains` | Unusable entries | `""`, `" "`, `https://netflix.com/account`, `192.0.2.7`, `privacy@netflix.com` | Dropped; the rest are kept | DR-05 | R-DR-66 |
| `uplink-domains` | Repeats | `netflix.com` twice; `netflix.com.` with `netflix.com` | Kept once, as `netflix.com`; dropped before the 20 are counted | DR-05 | R-DR-66, R-DR-87 |
| `uplink-domains` | At the limit | 20 usable with a match at the 20th; 5 unusable then 20 usable with a match at the last | All 20 kept; matches | DR-05 | R-DR-87 |
| `uplink-domains` | Past the limit | 21 usable, or 50, with `tamarind.test` at 21 | The first 20 kept; no Tamarind match, so no contact | DR-05 | R-DR-87 |
| `uplink-domains` | None left | `[]`; only unusable entries | Added by name only, with no contact | DR-05 | R-DR-66 |
| `uplink-service-name` | Empty | Missing, `""`, `"   "` | The service is skipped | DR-05 | R-DR-66 |
| `uplink-service-name` | Case and blank edges | `quillon bank`; `QUILLON BANK` + U+00A0; a leading tab | Matches Quillon Bank by name, and keeps the name as given | DR-05 | R-DR-54, R-DR-59 |
| `uplink-service-name` | Inner blanks differ | `Quillon  Bank` | No name match; no contact | DR-05 | R-DR-54, R-DR-63 |
| `uplink-service-name` | Long | 5,000 characters | Cut to 200 code points, control characters dropped; shown as plain text | DR-05 | R-DR-50 |
| `uplink-service-name` | Text that could act | NFD, U+202E, emoji, `<img src=x>`, a `javascript:` link | Shown as plain text; nothing runs | DR-05 | R-DR-58 |
| `uplink-service` | Domain beats name | Named `Netflix`, on `fjordlys.test` | Matches Fjordlys | DR-05 | |
| `uplink-service` | Several matching domains | `quillon.test`, then `tamarind.test` | Matches Quillon Bank, the first match | DR-05 | |
| `uplink-payload` | Empty | Zero services | Nothing added; the journey is unchanged | DR-05 | R-DR-66 |
| `uplink-payload` | Large | 400 services (large profile) | All arrive | DR-05 | R-DR-24 |
| `uplink-payload` | Fields beyond name and domains | Mail snippet, status, guide, address, a token-like field, each holding `DLCANARY-D22-n` | Dropped; the R-DR-08 scan finds no canary | DR-05 | R-DR-08, R-DR-31 |
| `uplink-payload` | Two services, one company | `Bright Kettle` and `BK Mail`, both on `brightkettle.test` | One company, named `Bright Kettle` (the first) | DR-05 | |
| `country` | Under GDPR | The 27 EU codes, and `IS`, `LI`, `NO` | GDPR and the country's regulator, as shipped | DR-02 | R-DR-25, R-DR-27, R-DR-49 |
| `country` | UK | `GB` | UK GDPR and the ICO | DR-02 | R-DR-25, R-DR-27 |
| `country` | Germany, no state | `DE` with no state picked | Asks for a state; nothing is saved until one is picked | DR-02 | R-DR-86 |
| `country` | German state | Each of the 16, `DE-BW` to `DE-TH` | GDPR and that state's own regulator row | DR-02 | R-DR-25, R-DR-110 |
| `country` | Not covered | `CH`, `US` | Says only the EU, the EEA, and the UK are covered; names no law; requests are kept by hand, with no due date | DR-02 | R-DR-23, R-DR-49 |
| `regulator-row` | Contact shape | A test copy with a page only; one with a postal address only | Only the way the row has is shown; the fake browser gets that page and no other | DR-13 | R-DR-19, R-DR-25, R-DR-146 |
| `request-date` | A month end, a year end, or a leap day | 2025-12-31; 2026-01-31; 2026-08-31; 2028-02-29 with today 2028-03-01 | Kept as entered; a period it starts is due as the shipped row picks, and the manifest holds both readings | DR-08, DR-09, DR-10 | R-DR-46, R-DR-47 |
| `request-date` | Due on a weekend or a bank holiday | Sent 2026-04-30, due Saturday 2026-05-30; sent 2026-04-25, due 2026-05-25, the UK late May bank holiday | Due as the shipped row picks; the next working day is also recorded | DR-09 | R-DR-47, R-DR-48 |
| `request-date` | A daylight-saving switch day | 2025-10-26; 2026-03-29 and 2026-10-25, each typed, and each sent at 00:30 and 23:30 `Europe/Berlin` | Kept as the local day; a period starts on that day; the hour change moves nothing | DR-08, DR-09, DR-10 | R-DR-46, R-DR-60 |
| `request-date` | Today and one past | 2026-05-14; 2026-05-15 | Today kept; 2026-05-15 refused, with the reason | DR-08, DR-10 | R-DR-20, R-DR-46 |
| `export-csv` | Separators in a cell | Commas, `"` quotes, CRLF, a lone CR, a lone LF, in letters and notes | Quoted; reads back byte for byte | DR-16 | R-DR-38, R-DR-80 |
| `export-csv` | Formula starts | A name, note, or letter edit starting `=`, `+`, `-`, `@`, a tab, or a CR; a note of `-5` | Starts with `'`; reads back as `'` plus the text; never runs | DR-16 | R-DR-39 |
| `export-csv` | Formula character later | `Moss = Pike`, `Pike-Moss`, `a@b` | Unchanged | DR-16 | R-DR-39 |
| `export-csv` | At and past the cell limit | Letters of 32,767 characters; 32,768; 36,000 across a letter and two reminders | Kept whole; reads back equal | DR-16 | R-DR-40, R-DR-80 |
| `export-csv` | Any script, markup, and controls | Every `sh-names` variant; `<script>`; U+202E; a `javascript:` link in a note | Written as typed; reads back equal to the manifest | DR-16 | R-DR-11, R-DR-38, R-DR-58 |
| `export-csv` | Empty kept fields | A hand-kept request with no due date; no note, reference, or check date | The column is there, the cell empty; the letter as sent is present | DR-02, DR-16 | R-DR-55 |
| `export-csv` | Many rows | 1,200 requests, letters up to 20,000 characters | One row each after the header; reads back equal | DR-16 | R-DR-24, R-DR-80 |
