# Downlink test data: formats

The input and output formats, the public spec each follows, and what a shape check confirms. The spec links are in [shared/sources.md](shared/sources.md).

## Rules

| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-38 | Input shape | The export is CSV per RFC 4180, in UTF-8: a header row; commas, quotes, and line breaks quoted inside letters; non-Latin names that open in a spreadsheet | DR-16 | 2026-11-04 |
| R-39 | Trust | Export cells starting with `=`, `+`, `-`, `@`, a tab, or a CR get a leading `'` and never run as formulas. Fixtures start names and notes with each one | DR-16 | 2026-11-04 |
| R-40 | Input shape | Export fixtures include a request whose letters together pass 32,767 characters, the spreadsheet cell limit | DR-16 | 2026-11-04 |
| R-41 | Input shape | Mail drafts are `mailto:` URIs per RFC 6068; fixtures cover subject and body encoding, line breaks, non-ASCII text, and a letter near common URI length limits | DR-08 | 2026-11-04 |
| R-42 | Input shape | Typed emails are checked as an addr-spec under RFC 5322 section 3.4.1; fixtures hold near misses and valid unusual forms, such as plus tags and subdomains | DR-04 | 2026-11-04 |
| R-43 | Trust | Form addresses are `https` URLs per RFC 3986; fixtures hold `http`, a bare domain, a `javascript:` scheme, and an internationalized domain per RFC 5890 | DR-04 | 2026-11-04 |
| R-44 | Input shape | Uplink domains include an internationalized domain and its punycode form (RFC 3492), a subdomain, and mixed case, matched as one company where the story says so | DR-05 | 2026-11-04 |
| R-45 | Input shape | Domain matching uses the Public Suffix List as published; a trap domain on a real top-level domain uses a real service's public domain, otherwise `.test` | DR-05 | 2026-11-04 |
| R-46 | Time | Dates are ISO 8601 calendar dates; deadline fixtures hold 31 January plus one month, 29 February, a send on 31 December, and both EU daylight-saving switches | DR-08, DR-09 | 2026-11-04 |
| R-47 | Time | Deadline fixtures record both the calendar-month due date and the next-working-day one, and assert the one the shipped law row picks | DR-09 | 2026-11-04 |
| R-48 | Time | Holiday fixtures use only holidays fixed and published for that year, such as the UK late May bank holiday in 2026 | DR-09 | 2026-11-04 |
| R-49 | Input shape | Countries are ISO 3166-1 alpha-2 codes, covering every EU and EEA member, the UK, and at least one uncovered country | DR-02 | 2026-11-04 |
| R-50 | Input shape | Letters are plain UTF-8 text; fixtures hold right-to-left text, emoji, combining marks, and very long fields | DR-07, DR-20 | 2026-11-04 |
| R-51 | Input shape | Public Suffix List private-section fixtures: `a.github.io` does not match `b.github.io`, and `github.io` or `co.uk` on its own matches only itself | DR-05 | 2026-11-14 |
| R-52 | Input shape | Trap domains rely only on long-standing Public Suffix List entries, such as `co.uk` and `github.io`, so a list update cannot flip a result | DR-05 | 2026-11-14 |
| R-53 | Input shape | Search fixtures hold the NFC and NFD forms of a name (UAX #15) and mixed case, so `bucher` finds both forms of `Bücher` | DR-03 | 2026-11-14 |
| R-54 | Input shape | Name-match fixtures differ only in case, or in blank characters at either end: spaces, a tab, and a no-break space | DR-04, DR-05 | 2026-11-14 |
| R-55 | Input shape | One export fixture fills every kept field: references, the check date, the extension and late notes, and a hand-kept request with no due date | DR-02, DR-16 | 2026-11-14 |
| R-56 | Input shape | Each export row has one cell for its letters as sent and one for its history, in date order, with an undo as its own event | DR-10, DR-16 | 2026-11-14 |
| R-57 | Evidence and citations | Letter-check fixtures drop, in turn, the kind, the article, and the due date, from a reworded letter and from a hand-edited one | DR-20 | 2026-11-14 |
| R-58 | Trust | Typed company names, notes, and pasted replies include markup, bidi control characters, and a `javascript:` link, each shown as plain text | DR-04, DR-10, DR-18 | 2026-11-14 |
| R-90 | Input shape | Bracket-blank fixtures cover:<br>• the template's own blanks left in<br>• one blank at the end of a huge edit<br>• a blank typed by hand, `[sic]`, and `[1]`<br>• full-width and unclosed brackets | DR-07 | 2026-11-14 |
