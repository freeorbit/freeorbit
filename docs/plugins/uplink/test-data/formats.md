# Uplink test data: formats

The input and output formats, and the public spec for each. Drawn fresh on 2026-11-13 in chunk 38b.

## Rules

| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-43 | Input shape | A Takeout archive is ZIP (PKWARE APPNOTE) or `.tgz` (POSIX pax, RFC 1952), named `takeout-<UTC stamp>-NNN` with parts numbered from 001 | GM-01 | 2026-11-13 |
| R-44 | Input shape | Inside it, mail is `Takeout/Mail/*.mbox`, contacts `Takeout/Contacts/**/*.vcf`, and calendars `Takeout/Calendar/*.ics`; a shape check against a maintainer's own export confirms paths, and nothing is copied from it | GM-01, GM-02 | 2026-11-13 |
| R-45 | Input shape | Mail is mbox per RFC 4155, one `From ` line per message, with `>From ` quoting in bodies | GM-01, GM-13 | 2026-11-13 |
| R-46 | Input shape | Messages follow RFC 5322, including section 4's obsolete forms, MIME RFC 2045 to 2049, encoded words RFC 2047 and 2231, and UTF-8 headers RFC 6532 | GM-13 | 2026-11-13 |
| R-47 | Input shape | Labels and Gmail categories sit in `X-Gmail-Labels`, comma-separated, as Takeout writes it; the shape check confirms the label names, and the data never guesses them | GM-12, GM-13 | 2026-11-13 |
| R-48 | Input shape | List headers follow RFC 2369 and RFC 2919, one-click unsubscribe RFC 8058, and `mailto:` RFC 6068 | GM-13, GM-14, GM-16 | 2026-11-13 |
| R-49 | Time | `Date` headers span offsets from -1200 to +1400, plus `-0000` and obsolete zone names, and `From ` lines use the asctime form in UTC | GM-13, GM-16 | 2026-11-13 |
| R-50 | Input shape | Contacts are vCard 3.0 (RFC 2426), as Google exports them, with `TYPE=pref` on a preferred email; some cards are vCard 4.0 (RFC 6350) with `PREF=1` | GM-08, GM-19, GM-20 | 2026-11-13 |
| R-51 | Input shape | Calendars are iCalendar (RFC 5545), with VTIMEZONE, RRULE, and all-day DATE events | GM-09, GM-10 | 2026-11-13 |
| R-52 | Stand-ins | The Gmail IMAP stand-in speaks IMAP4rev1 (RFC 3501), with Gmail's X-GM-EXT-1 as Google's IMAP extensions page gives it | GM-26 | 2026-11-13 |
| R-53 | Stand-ins | A refused app password gets `NO [AUTHENTICATIONFAILED]` (RFC 5530) | GM-26 | 2026-11-13 |
| R-54 | Input shape | A checklist export is UTF-8: Markdown per CommonMark 0.31.2, CSV per RFC 4180, and a shape check parses both back | GM-27 | 2026-11-13 |
| R-55 | Trust | Service names and own guides in an export include text that starts with `=`, `+`, `-`, or `@`, or holds commas, quotes, newlines, or `\|`, and the parsed export gives them back unchanged | GM-27, GM-31, GM-32 | 2026-11-13 |
| R-56 | Trust | Links are URLs per RFC 3986; "same site" is the registrable domain by the Public Suffix List, and IDN hosts (RFC 5891) appear in both U-label and A-label form | GM-29, GM-31, GM-37 | 2026-11-13 |
| R-57 | Stand-ins | The Claude stand-in answers in the Messages API shape, with web search and web fetch results, and token usage for spend | GM-29, GM-37, GM-39 | 2026-11-13 |
| R-58 | Stand-ins | The Claude stand-in returns the documented errors (401 authentication_error, 402 billing_error, 429 rate_limit_error, 504 timeout_error, 529 overloaded_error) in the `error` object with a `request_id` | GM-37 | 2026-11-13 |
| R-59 | Never sent or stored | The Claude stand-in's error messages include the key canary, so a run shows the app removes it before showing the error | GM-37 | 2026-11-13 |
| R-60 | Input shape | Where the app cannot write to the provider, mail is handed over as the Takeout mbox itself (RFC 4155), for the provider's own importer | GM-07, GM-10 | 2026-11-13 |
| R-61 | Stand-ins | The provider stand-in takes mail by IMAP APPEND (RFC 3501); contacts and calendars leave as vCard and iCal files the user imports, never CardDAV or CalDAV | GM-07, GM-08, GM-09, GM-10 | 2026-11-13 |
| R-62 | Stand-ins | GM-20 sends by SMTP submission (RFC 6409) from the new address, or the user sends a prepared message; GM-21 reads the new Inbox over IMAP read-only, or a newer Takeout | GM-20, GM-21 | 2026-11-13 |
| R-63 | Input shape | Filters come from Gmail's filter export, an XML file in the archive's Mail folder with "filter" in its name; an archive without one is a case of its own | GM-12 | 2026-11-13 |
| R-64 | Stand-ins | The user's own web tools are MCP servers over HTTP | GM-29 | 2026-11-13 |
| R-65 | Shipping | The shipped catalog is one TOML file per service, and the shape check reads it back | GM-41 | 2026-11-13 |
| R-66 | Input shape | One small Takeout has its folder and file names in another language, as an account's language sets them | GM-01, GM-02 | 2026-11-13 |
