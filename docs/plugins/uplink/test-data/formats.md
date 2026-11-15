# Uplink test data: formats

The input and output formats, and the public spec for each. Drawn fresh on 2026-11-13 in chunk 38b.

## Rules

| ID | Category | Type | Rule | Stories | Accepted | By |
| --- | --- | --- | --- | --- | --- | --- |
| R-GM-43 | Input shape | craft | A Takeout archive is ZIP (PKWARE APPNOTE) or `.tgz` (POSIX pax, RFC 1952), named `takeout-<UTC stamp>-NNN` with parts numbered from 001 | GM-01 | 2026-11-13 |  |
| R-GM-44 | Input shape | craft | Inside it, mail is `Takeout/Mail/*.mbox`, contacts `Takeout/Contacts/**/*.vcf`, and calendars `Takeout/Calendar/*.ics`; a shape check against a maintainer's own export confirms paths, and nothing is copied from it | GM-01, GM-02 | 2026-11-13 |  |
| R-GM-45 | Input shape | craft | Mail is mbox per RFC 4155, one `From ` line per message, with `>From ` quoting in bodies | GM-01, GM-13 | 2026-11-13 |  |
| R-GM-46 | Input shape | craft | Messages follow RFC 5322, including section 4's obsolete forms, MIME RFC 2045 to 2049, encoded words RFC 2047 and 2231, and UTF-8 headers RFC 6532 | GM-13 | 2026-11-13 |  |
| R-GM-47 | Input shape | craft | Labels and Gmail categories sit in `X-Gmail-Labels`, comma-separated, as Takeout writes it; the shape check confirms the label names, and the data never guesses them | GM-12, GM-13 | 2026-11-13 |  |
| R-GM-48 | Input shape | craft | List headers follow RFC 2369 and RFC 2919, one-click unsubscribe RFC 8058, and `mailto:` RFC 6068 | GM-13, GM-14, GM-16 | 2026-11-13 |  |
| R-GM-49 | Time | craft | `Date` headers span offsets from -1200 to +1400, plus `-0000` and obsolete zone names, and `From ` lines use the asctime form in UTC | GM-13, GM-16 | 2026-11-13 |  |
| R-GM-50 | Input shape | craft | Contacts are vCard 3.0 (RFC 2426), as Google exports them, with `TYPE=pref` on a preferred email; some cards are vCard 4.0 (RFC 6350) with `PREF=1` | GM-08, GM-19, GM-20 | 2026-11-13 |  |
| R-GM-51 | Input shape | craft | Calendars are iCalendar (RFC 5545), with VTIMEZONE, RRULE, and all-day DATE events | GM-09, GM-10 | 2026-11-13 |  |
| R-GM-52 | Stand-ins | craft | The Gmail IMAP stand-in speaks IMAP4rev1 (RFC 3501), with Gmail's X-GM-EXT-1 as Google's IMAP extensions page gives it | GM-26 | 2026-11-13 |  |
| R-GM-53 | Stand-ins | craft | A refused app password gets `NO [AUTHENTICATIONFAILED]` (RFC 5530) | GM-26 | 2026-11-13 |  |
| R-GM-54 | Input shape | product | A checklist export is UTF-8: Markdown per CommonMark 0.31.2, CSV per RFC 4180, and a shape check parses both back | GM-27 | 2026-11-13 |  |
| R-GM-55 | Trust | safety | Service names and own guides in an export include text that starts with `=`, `+`, `-`, or `@`, or holds commas, quotes, newlines, or `\|`, and the parsed export gives them back unchanged | GM-27, GM-31, GM-32 | 2026-11-13 |  |
| R-GM-56 | Trust | product | Links are URLs per RFC 3986; "same site" is the registrable domain by the Public Suffix List, and IDN hosts (RFC 5891) appear in both U-label and A-label form | GM-29, GM-31, GM-37 | 2026-11-13 |  |
| R-GM-57 | Stand-ins | craft | The Claude stand-in follows the App's R-APP-29, plus web search and web fetch results (parked, D-APP-048) | GM-29, GM-37, GM-39 | 2026-11-13 | 37a |
| R-GM-58 | Stand-ins | craft | The Claude stand-in returns the documented errors (401 authentication_error, 402 billing_error, 429 rate_limit_error, 504 timeout_error, 529 overloaded_error) in the `error` object with a `request_id` (parked, D-APP-048) | GM-37 | 2026-11-13 | 37a |
| R-GM-59 | Never sent or stored | safety | The Claude stand-in's error messages include the key canary, so a run shows the app removes it before showing the error (parked, D-APP-048) | GM-37 | 2026-11-13 | 37a |
| R-GM-60 | Input shape | product | Where the app cannot write to the provider, mail is handed over as the Takeout mbox itself (RFC 4155), for the provider's own importer | GM-07, GM-10 | 2026-11-13 |  |
| R-GM-61 | Stand-ins | craft | The provider stand-in takes mail by IMAP APPEND (RFC 3501); contacts and calendars leave as vCard and iCal files the user imports, never CardDAV or CalDAV | GM-07, GM-08, GM-09, GM-10 | 2026-11-13 |  |
| R-GM-62 | Stand-ins | craft | GM-20 sends by SMTP submission (RFC 6409) from the new address, or the user sends a prepared message; GM-21 reads the new Inbox over IMAP read-only, or a newer Takeout | GM-20, GM-21 | 2026-11-13 |  |
| R-GM-63 | Input shape | craft | Filters come from Gmail's filter export, an XML file in the archive's Mail folder with "filter" in its name; an archive without one is a case of its own | GM-12 | 2026-11-13 |  |
| R-GM-64 | Stand-ins | craft | The user's own web tools are MCP servers over HTTP | GM-29 | 2026-11-13 |  |
| R-GM-65 | Shipping | craft | The shipped catalog is one TOML file per service, and the shape check reads it back | GM-41 | 2026-11-13 |  |
| R-GM-66 | Input shape | craft | One small Takeout has its folder and file names in another language, as an account's language sets them | GM-01, GM-02 | 2026-11-13 |  |

## Input classes

Each format's classes, for every flow that reads it. The fixed today is 2026-11-13 in the user's zone, Sydney. A flow names the classes it relies on in its own file, with its own outcome there.

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `takeout-archive` | Damaged container | ZIP cut at 60% or mid-entry, central directory gone; one mbox entry with a wrong CRC-32; `.tgz` cut mid-member | Fails with a reason; nothing kept from it | GM-01, GM-21 | R-GM-43, R-GM-94 |
| `takeout-archive` | Not a Takeout | A ZIP of photos with no `Takeout/` folder; a 0-byte file | Fails with a reason; nothing kept | GM-01, GM-21 | R-GM-43, R-GM-44 |
| `takeout-archive` | A Takeout with no Mail | Contacts and Drive, no `Mail/` folder | A summary with zero mail that says mail is missing | GM-01, GM-02 | R-GM-44 |
| `takeout-archive` | Entry paths leaving the folder | `../../escape.mbox`; an absolute path; a symlink entry | Those entries not read; nothing written outside the app home | GM-01 | R-GM-179 |
| `takeout-archive` | Inflates far past its size | A 40 KB entry that inflates past 50 GB; entries, paths, contacts, or filters one past their kind's limit | Disk and memory stay bounded; no overall ceiling; past one kind's limit the archive could not be read, and nothing kept | GM-01 | |
| `takeout-archive` | At the 4 GiB entry boundary | One mbox entry of 4 GiB minus 1 byte in plain ZIP; one of 4.5 GB in Zip64 (APPNOTE 4.5) | Read; counts equal the manifest | GM-01 | R-GM-43, R-GM-182 |
| `takeout-archive` | Names in another language | German folder and file names | Same summary as the English form | GM-01, GM-02 | R-GM-66 |
| `takeout-parts` | All parts present | DS-GM-27 `large` in 3 parts | Every part read; each message once; counts equal the manifest | GM-01, GM-07 | R-GM-43, R-GM-95 |
| `takeout-parts` | Last part absent | 001 and 002 of 3; 002 picked | The summary names the parts read | GM-01 | R-GM-95 |
| `takeout-parts` | A middle part absent | 001 and 003 of 3; either picked | Names 002 as missing; nothing read until it is brought | GM-01 | R-GM-95 |
| `takeout-parts` | A part of 0 bytes | 002 of 3 is 0 bytes | Fails, naming that part; nothing kept | GM-01 | R-GM-95 |
| `takeout-parts` | Two exports in one folder | 001 and 002 of one stamp, 001 to 003 of another; the first 001 picked | Only same-stamp parts join | GM-01 | R-GM-95 |
| `mbox` | `From ` at a body line start | Bodies with `From `, `>From `, and `>>From ` lines | Each message whole; count equals the manifest | GM-01, GM-07, GM-13 | R-GM-45 |
| `mbox` | Cut short | The last message ends mid-header | Earlier messages kept; the read completes | GM-13 | R-GM-45 |
| `message` | Encoded words | RFC 2047 B and Q words in UTF-8 and ISO-8859-1, folded across lines; the only kind word in an encoded Subject; a From name in ISO-2022-JP; raw UTF-8 headers (RFC 6532) | Decoded before matching; same outcome as the plain text | GM-13, GM-21 | R-GM-46 |
| `message` | Wrong or mixed charsets | Raw 8-bit in Subject and From; a declared charset that does not match the bytes; each profile's charset and transfer-encoding mix, 1% labelled wrong | Read without failing; count equals the manifest; ASCII words still match | GM-01, GM-07, GM-13 | R-GM-46 |
| `message` | Origin missing or odd | No From; a group-syntax From; obsolete forms (RFC 5322 §4); Sender only | Read without failing; no From falls back to Reply-To, then List-Id; a Sender alone names no organization | GM-13 | R-GM-46 |
| `message` | No or bad Date | No Date; empty `Date:`; `Date: someday`; `Date: soon` | Read and still counted; gives no date and no year | GM-13, GM-16, GM-21 | R-GM-49 |
| `message` | Date after today | `Fri, 13 Nov 2026 23:59:59 +1100`; `Sat, 14 Nov 2026 00:00:00 +1100`; `Fri, 13 Nov 2026 01:00:00 -1200`, after today in Sydney; 2031-01-01 | Still counted; the first adds 2026; the rest add no year | GM-07, GM-13, GM-21 | R-GM-49 |
| `message` | Earliest real date | `Thu, 01 Jan 1970 00:00:00 +0000` | A real date; adds 1970 | GM-07, GM-13 | R-GM-49 |
| `message` | Zones and the local-year edge | `-1200`, `+1400`, `-0000`, `EST` and other obsolete names; 02:30 in Sydney's skipped hour on 2026-10-04; 2009-12-31T13:00:00Z and 12:59:59Z, each also at +1400 and -1200 | Each read as its instant; date and year as in Sydney: 13:00:00Z gives 2010, 12:59:59Z gives 2009 | GM-07, GM-13, GM-16 | R-GM-49, R-GM-67 |
| `message` | Huge headers | 1 MB of headers; 5,000 Received lines; a 64 KB Subject | Read without a stall; still counted | GM-13, GM-21 | R-GM-21, R-GM-46 |
| `message` | Message-ID missing or shared | None; one message stored twice with one Message-ID; two different messages sharing one | From a Takeout each stored message stands alone; over IMAP a message in two labels is one (DS-GM-28) | GM-07, GM-13 | R-GM-45 |
| `message` | List header forms | List-Id only; List-Unsubscribe only; List-Post only | Each counts as list headers | GM-13, GM-14 | R-GM-48 |
| `list-unsubscribe` | A kind never offered | `http://`, `javascript:`, `data:`, `ftp:`, `file:`, alone in the header | No link from this mail | GM-16 | R-GM-48, R-GM-68 |
| `list-unsubscribe` | Empty | Header present but blank; `<>`; a comment only | No link from this mail | GM-16 | R-GM-48 |
| `list-unsubscribe` | Folded or commented | Folded over 3 lines; an RFC 2047 encoded comment between links | The https link, whole | GM-16 | R-GM-48 |
| `list-unsubscribe` | Huge | 64 KB with 200 links | The first https link, without a stall | GM-16 | R-GM-48 |
| `list-unsubscribe` | Off the service's site | `https://unsub.evil.invalid/x`, an https host on another registrable domain | Offered, marked off-site | GM-16 | R-GM-56 |
| `list-unsubscribe` | User part before the host | `https://weekly-digest.test@evil.invalid/x` | Refused: no link from that header (D-GM-117) | GM-16 | R-GM-56 |
| `from-domain` | One domain, two forms | `bücher.test` and `xn--bcher-kva.test`; `NETFLIX.COM` and `netflix.com` | One service; the domain shown once | GM-16 | R-GM-56 |
| `gmail-imap` | No trusted TLS | Untrusted certificate; a plain port with no TLS | No connection; the log shows no LOGIN or AUTHENTICATE | GM-26 | R-GM-98 |
| `gmail-imap` | Refusal echoing the password | `NO [AUTHENTICATIONFAILED]` whose text holds the typed password | Refusal shown without the canary; the canary is in no log | GM-26 | R-GM-25, R-GM-53, R-GM-98 |
| `gmail-imap` | Folder names | Labels in modified UTF-7; nested with `/`; `[Google Mail]` in place of `[Gmail]` | Names decoded; special folders found by flags, not names | GM-26 | R-GM-52 |
| `gmail-imap` | Server text with markup | `[ALERT]` text holding HTML tags and a `javascript:` link | Shown as plain text; nothing opens | GM-26 | |
| `vcard` | No email | No EMAIL line; an EMAIL with an empty value | Listed; cannot be picked | GM-19, GM-20 | R-GM-138 |
| `vcard` | Malformed email | `kim lowe at example.net`; `a@@example.net`; `@example.net`; `ada@example.com.` | Can be picked; fails at send as not a usable address; in no envelope | GM-19, GM-20 | R-GM-143 |
| `vcard` | Twin cards | Same email in another case (C1, C8); an exact copy of a card; one email on two cards with different names | Listed once, under the first card's name; one message to that address.<br>• Matched ignoring case only, with no A-label folding | GM-19, GM-20 | R-GM-142 |
| `vcard` | Preferred email | 3.0 `TYPE=pref` on the second email; 4.0 `PREF=1` on the second; two emails and no pref; two emails both marked preferred | Told at the preferred email, else the first.<br>• Two preferred: the lowest rank wins; a tie keeps the first | GM-19, GM-20 | R-GM-50, R-GM-138 |
| `vcard` | Non-ASCII address | `leila@bücher.test` (C5); `jürgen@example.net` (C10) | The IDN domain goes as its A-label or by SMTPUTF8.<br>• The non-ASCII local part goes by SMTPUTF8 when offered<br>• Otherwise it fails with a reason, and the rest are sent | GM-19, GM-20 | R-GM-56, R-GM-141 |
| `vcard` | The user's own card | Her old or new address on a card, in any case | Left out; never sent to | GM-19, GM-20 | R-GM-138 |
| `vcard` | Odd but valid lines | Folded lines; a quoted-printable name (3.0); line ends that are LF only | Read the same as the plain card | GM-19, GM-20 | R-GM-50 |
| `vcard` | Name with markup or controls | `<b>Ada</b>`; `<script>`; U+202E; a 300-character name | Shown as plain text, never cut mid-character | GM-19, GM-20 | R-GM-216 |
| `smtp-reply` | Refused for good | `550 5.1.1`; `553 5.1.3`; `554 5.7.1`; reply text holding HTML and a `javascript:` link | That recipient fails, with the reason shown as plain text; the rest go on | GM-20 | R-GM-141, R-GM-216 |
| `smtp-reply` | Refused for now | `451 4.3.0`; `450 4.2.1`; `452 4.5.3` | That recipient fails and is offered for Retry; the rest go on | GM-20 | R-GM-141 |
| `smtp-reply` | Session lost mid-send | `421 4.7.0` after 2 are accepted; the connection closed after a 250; no reply before the stand-in's timeout | The accepted stay sent; the rest are offered for Retry | GM-20 | R-GM-142 |
| `smtp-reply` | Sign-in refused | `535 5.7.8` whose text holds the sign-in canary; `530 5.7.0` | Nothing sent and nothing recorded as told.<br>• The reason is shown without the canary<br>• The canary is in no log | GM-20 | R-GM-25, R-GM-215 |
| `model-reply` | Broken steps | Punctuation alone; stray code; HTML and `<script>`; empty steps | No Save; the panel says it could not use the answer | GM-29 | R-GM-77 |
| `model-reply` | Cites a page never read | A source the read stub never served; one it serves but did not read this run; a non-https source | Not listed as a source | GM-29 | R-GM-79 |
| `model-reply` | At the size limit | 262,144 bytes as the stub sends them, with 500 steps | A proposal; Save keeps every step | GM-29 | R-GM-92 |
| `model-reply` | One byte past the limit | 262,145 bytes | Refused with a message; no proposal; nothing saved | GM-29 | R-GM-92 |
| `mcp-search-reply` | Three or more https results | 3; 4; 7 https results | The first 3 in result order are read; the read stub logs 3 | GM-29 | R-GM-76 |
| `mcp-search-reply` | Non-https results | `http:` and `ftp:` results beside 2 https ones | Not read; the 2 https ones are | GM-29 | R-GM-76 |
| `guide-link` | Same site | `help.harbour-clinic.test`; `harbour-clinic.test:8443`; another address on `netflix.com` for S1 | Not marked | GM-29 | R-GM-56 |
| `guide-link` | Userinfo before the host | `https://harbour-clinic.test@evil.invalid/x` | Marked; the host shown is `evil.invalid` | GM-29 | R-GM-56, R-GM-77 |
| `guide-link` | Lookalike host | `harbour-cIinic.test`; a form with a Cyrillic letter, and its `xn--` A-label | Marked | GM-29 | R-GM-56, R-GM-76 |
| `guide-link` | Not https | `http:`, `mailto:`, `javascript:`, `data:` | Shown whole; never opens; never saved as a link | GM-29 | R-GM-77 |
| `guide-link` | Service has no domains | Any https link, on S12 | Not marked | GM-29 | R-GM-56 |
| `catalog-text` | Markup and controls | HTML, `<script>`, Markdown, U+202E in section text | Shown as plain text; nothing runs | GM-16 | R-GM-197 |
| `export-text` | Formula and delimiter text | Starts with `=`, `+`, `-`, `@`; holds commas, quotes, CRLF, `\|` | Parsed back unchanged from both files | GM-27 | R-GM-55 |
| `export-text` | Huge, any script | A 5 MB note in each persona script; U+00A0 and U+3000 at the edges | Whole and unchanged in both files | GM-27 | R-GM-71 |

## Gaps

| ID | Kind | Category | Question | Stories |
| --- | --- | --- | --- | --- |
| G-GM-04 | dispute | Stand-ins | Should R-GM-52 drop X-GM-EXT-1?<br>• The stand-in offers IMAP4rev1 and UIDPLUS only<br>• GM-26 asks for no Gmail extension, and the IMAP door reads `[Gmail]/` names as labels without it | GM-26 |
| G-GM-05 | dispute | Trust | Should R-GM-55 expect the guarded cell in the CSV, and the text unchanged in Markdown?<br>• The CSV puts a `'` before a cell starting with `=`, `+`, `-`, or `@`, so a spreadsheet does not run it<br>• GM-27 asks for no byte-for-byte round trip | GM-27, GM-32 |
