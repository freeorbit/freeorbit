# Uplink test data: formats

The input and output formats, and the public spec for each. Drawn fresh on 2026-11-13 in chunk 38b.

## Rules

| ID | Category | Type | Rule | Stories | Accepted | By |
| --- | --- | --- | --- | --- | --- | --- |
| R-GM-43 | Input shape | craft | A Takeout archive is ZIP (PKWARE APPNOTE) or `.tgz` (POSIX pax, RFC 1952), named `takeout-<UTC stamp>-NNN` with parts numbered from 001 | GM-01 | 2026-11-13 |  |
| R-GM-44 | Input shape | craft | Inside it, mail is `Takeout/Mail/*.mbox`, contacts `Takeout/Contacts/**/*.vcf`, and calendars `Takeout/Calendar/*.ics`; a shape check against a maintainer's own export confirms paths, and nothing is copied from it | GM-01, GM-02 | 2026-11-13 |  |
| R-GM-45 | Input shape | craft | Mail is mbox per RFC 4155, one `From ` line per message, with `>From ` quoting in bodies | GM-01, GM-13 | 2026-11-13 |  |
| R-GM-46 | Input shape | craft | Messages follow RFC 5322, including section 4's obsolete forms, MIME RFC 2045 to 2049, encoded words RFC 2047 and 2231, and UTF-8 headers RFC 6532 | GM-13 | 2026-11-13 |  |
| R-GM-50 | Input shape | craft | Contacts are vCard 3.0 (RFC 2426), as Google exports them, with `TYPE=pref` on a preferred email; some cards are vCard 4.0 (RFC 6350) with `PREF=1` | GM-08, GM-19, GM-20 | 2026-11-13 |  |
| R-GM-51 | Input shape | craft | Calendars are iCalendar (RFC 5545), with VTIMEZONE, RRULE, and all-day DATE events | GM-09, GM-10 | 2026-11-13 |  |
| R-GM-55 | Trust | safety | Service names and own guides in an export include text that starts with `=`, `+`, `-`, or `@`, or holds commas, quotes, newlines, or `\|`<br>• The Markdown gives them back unchanged<br>• The CSV too, but for one `'` before a cell starting with `=`, `+`, `-`, or `@` | GM-27, GM-31, GM-32 | 2026-11-21 |  |
| R-GM-59 | Never sent or stored | safety | The Claude stand-in's error messages include the key canary, so a run shows the app removes it before showing the error (parked, D-APP-048) | GM-37 | 2026-11-13 | 37a |
| R-GM-60 | Input shape | product | Where the app cannot write to the provider, mail is handed over as the Takeout mbox itself (RFC 4155), for the provider's own importer | GM-07, GM-10 | 2026-11-13 |  |
| R-GM-61 | Stand-ins | craft | The provider stand-in takes mail by IMAP APPEND (RFC 3501); contacts and calendars leave as vCard and iCal files the user imports, never CardDAV or CalDAV | GM-07, GM-08, GM-09, GM-10 | 2026-11-13 |  |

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
| `takeout-archive` | Names in another language | German folder and file names | Same summary as the English form | GM-01, GM-02 | none |
| `takeout-parts` | All parts present | DS-GM-27 `large` in 3 parts | Every part read; each message once; counts equal the manifest | GM-01, GM-07 | R-GM-43, R-GM-95 |
| `takeout-parts` | Last part absent | 001 and 002 of 3; 002 picked | 001 is offered beside 002 and added only when the user says; the summary names the parts read | GM-01 | R-GM-95 |
| `takeout-parts` | A middle part absent | 001 and 003 of 3; either picked | 002 is named missing before the read; the user can read anyway, and the summary names 001 and 003 | GM-01 | R-GM-95 |
| `takeout-parts` | A part of 0 bytes | 002 of 3 is 0 bytes | Fails, naming that part; nothing kept | GM-01 | R-GM-95 |
| `takeout-parts` | Two exports in one folder | 001 and 002 of one stamp, 001 to 003 of another, both among 2,000 unrelated files; the first 001 picked | Only the picked export's parts are offered; none is added until the user says | GM-01 | R-GM-95 |
| `takeout-parts` | Unfinished downloads beside | `-002.zip.crdownload`; `-002.zip.part`; a Safari `-002.zip.download` folder | Not offered as a part | GM-01 | R-GM-95 |
| `takeout-parts` | Where the mail sits | `large`'s 001 with contacts and calendars and no mail; mail only in 002 and 003; the `small` `.tgz` form; German folder names | Each file's kinds, shown before the read, match the manifest; a part with no mail never counts as a second mail source | GM-01 | R-GM-44 |
| `mbox` | `From ` at a body line start | Bodies with `From `, `>From `, and `>>From ` lines | Each message whole; count equals the manifest | GM-01, GM-07, GM-13 | R-GM-45 |
| `mbox` | Cut short | The last message ends mid-header | Earlier messages kept; the read completes | GM-13 | R-GM-45 |
| `message` | Encoded words | RFC 2047 B and Q words in UTF-8 and ISO-8859-1, folded across lines; the only kind word in an encoded Subject; a From name in ISO-2022-JP; raw UTF-8 headers (RFC 6532) | Decoded before matching; same outcome as the plain text | GM-13, GM-21 | R-GM-46 |
| `message` | Wrong or mixed charsets | Raw 8-bit in Subject and From; a declared charset that does not match the bytes; each profile's charset and transfer-encoding mix, 1% labelled wrong | Read without failing; count equals the manifest; ASCII words still match | GM-01, GM-07, GM-13 | R-GM-46 |
| `message` | Origin missing or odd | No From; a group-syntax From; obsolete forms (RFC 5322 §4); Sender only | Read without failing; no From falls back to Reply-To, then List-Id; a Sender alone names no organization | GM-13 | R-GM-46 |
| `message` | Huge headers | 1 MB of headers; 5,000 Received lines; a 64 KB Subject | Read without a stall; still counted | GM-13, GM-21 | R-GM-21, R-GM-46 |
| `message` | Message-ID missing or shared | None; one message stored twice with one Message-ID; two different messages sharing one | From a Takeout each stored message stands alone; over IMAP a message in two labels is one (DS-GM-28) | GM-07, GM-13 | R-GM-45 |
| `gmail-imap` | No trusted TLS | Untrusted certificate; a plain port with no TLS | No connection; the log shows no LOGIN or AUTHENTICATE | GM-26 | none |
| `gmail-imap` | Refusal echoing the password | `NO [AUTHENTICATIONFAILED]` whose text holds the typed password | Refusal shown without the canary; the canary is in no log | GM-26 | R-GM-25 |
| `gmail-imap` | Folder names | Labels in modified UTF-7; nested with `/`; `[Google Mail]` in place of `[Gmail]` | Names decoded; special folders found by flags, not names | GM-26 | none |
| `gmail-imap` | Server text with markup | `[ALERT]` text holding HTML tags and a `javascript:` link | Shown as plain text; nothing opens | GM-26 | |
| `vcard` | No email | No EMAIL line; an EMAIL with an empty value | Listed; cannot be picked | GM-19, GM-20 | none |
| `vcard` | Malformed email | `kim lowe at example.net`; `a@@example.net`; `@example.net`; `ada@example.com.` | Can be picked; fails at send as not a usable address; in no envelope | GM-19, GM-20 | R-GM-143 |
| `vcard` | Twin cards | Same email in another case (C1, C8); an exact copy of a card; one email on two cards with different names | Listed once, under the first card's name; one message to that address.<br>• Matched ignoring case only, with no A-label folding | GM-19, GM-20 | none |
| `vcard` | Preferred email | 3.0 `TYPE=pref` on the second email; 4.0 `PREF=1` on the second; two emails and no pref; two emails both marked preferred | Told at the preferred email, else the first.<br>• Two preferred: the lowest rank wins; a tie keeps the first | GM-19, GM-20 | R-GM-50 |
| `vcard` | Non-ASCII address | `leila@bücher.test` (C5); `jürgen@example.net` (C10) | The IDN domain goes as its A-label or by SMTPUTF8.<br>• The non-ASCII local part goes by SMTPUTF8 when offered<br>• Otherwise it fails with a reason, and the rest are sent | GM-19, GM-20 | none |
| `vcard` | The user's own card | Her old or new address on a card, in any case | Left out; never sent to | GM-19, GM-20 | none |
| `vcard` | Odd but valid lines | Folded lines; a quoted-printable name (3.0); line ends that are LF only | Read the same as the plain card | GM-19, GM-20 | R-GM-50 |
| `vcard` | Name with markup or controls | `<b>Ada</b>`; `<script>`; U+202E; a 300-character name | Shown as plain text, never cut mid-character | GM-19, GM-20 | R-GM-216 |
| `smtp-reply` | Refused for good | `550 5.1.1`; `553 5.1.3`; `554 5.7.1`; reply text holding HTML and a `javascript:` link | That recipient fails, with the reason shown as plain text; the rest go on | GM-20 | R-GM-216 |
| `smtp-reply` | Sign-in refused | `535 5.7.8` whose text holds the sign-in canary; `530 5.7.0` | Nothing sent and nothing recorded as told.<br>• The reason is shown without the canary<br>• The canary is in no log | GM-20 | R-GM-25, R-GM-215 |
| `model-reply` | Broken steps | Punctuation alone; stray code; HTML and `<script>`; empty steps | No Save; the panel says it could not use the answer | GM-29 | R-GM-77 |
| `guide-link` | Userinfo before the host | `https://harbour-clinic.test@evil.invalid/x` | Marked; the host shown is `evil.invalid` | GM-29, GM-37 | R-GM-77 |
| `guide-link` | Not https | `http:`, `mailto:`, `javascript:`, `data:` | Shown whole; never opens; never saved as a link | GM-29, GM-37 | R-GM-77 |
| `catalog-text` | Markup and controls | HTML, `<script>`, Markdown, U+202E in section text | Shown as plain text; nothing runs | GM-16 | R-GM-197 |
| `export-text` | Formula and delimiter text | Starts with `=`, `+`, `-`, `@`; holds commas, quotes, CRLF, `\|` | Markdown gives it back unchanged; the CSV unchanged but for one `'` before a cell starting with `=`, `+`, `-`, or `@` | GM-27, GM-32 | R-GM-55 |
| `export-text` | Huge, any script | A 5 MB note in each persona script; U+00A0 and U+3000 at the edges | Whole and unchanged in both files | GM-27 | none |
