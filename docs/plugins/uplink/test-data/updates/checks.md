# Guided account updates: checks

GM-16 is high risk (outside input, privacy). DS-GM-23, with fixture catalog v1 unless a row says v2 or the app. Its input classes are format ones, in [formats.md](../formats.md).

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-241 | Four task tabs; S3 opens on Change email, marked suggested<br>• S11 opens on Change email with no tab marked<br>• In `gmail-updates-midway`, skipped S6 opens on Unsubscribe, marked suggested | GM-16, GM-34 | | |
| C-GM-245 | S1 shows its count, years, and kinds with only `netflix.com` and `mailer.netflix.com`, not the catalog's unused addresses | GM-16 | R-GM-69 | |
| C-GM-246 | S7 Unsubscribe offers the https link of 2026-09-14, from the newest mail with one, dated<br>• S8 offers its `mailto:`, opening a draft in the mail-app stand-in; nothing sent | GM-16 | R-GM-31, R-GM-32, R-GM-67, R-GM-68 | |
| C-GM-247 | Every shipped tab with steps lists at least one source and its checked date | GM-16 | | |
| C-GM-249 | After the v2 update, S4 shows its new Change email | GM-16 | R-GM-70 | |
| C-GM-252 | With a note written on S7 Unsubscribe, the offered link stays above it | GM-16, GM-31 | | |

*The list.*

GM-17, GM-18, and GM-34 are low risk: checks only. DS-GM-23 `tiny` unless a row names `typical`.

*Own guides.*

GM-31 is low risk (Ken, 2026-11-13), so it gets checks only. Starts from `gmail-updates-fresh`, `gmail-updates-own-guides`, or `gmail-updates-catalog-v2`.

*Export and hand-over.*

GM-27 and GM-33 are high risk (privacy).

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-215 | Markdown and CSV both parse back, with service, category, status, and suggested task.<br>• Each task's state: shipped or not covered<br>• Both give back every `export-text` class in formats.md unchanged | GM-27 | R-GM-54, R-GM-55, R-GM-71 | |
| C-GM-216 | Own guides and "Close loyalty card" appear with their sources, marked mine<br>• The v2 export says nothing about "updated"<br>• S12 says it was added by the user | GM-27 | | |
| C-GM-218 | The hand-over shows each service with name and domains; skipped S6 is unticked until ticked | GM-33 | | |
| C-GM-219 | Downlink then lists only names and domains: no status, category, guide, or canary.<br>• S12, with no domains, is offered and listed by name | GM-33 | R-GM-24, R-GM-73 | |
| C-GM-220 | The checklist is unchanged after sending; from `gmail-updates-downlink-sent`, sending S1 and S4 adds only S4 | GM-33 | R-GM-73 | |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `export-path` | Names in any script | A CJK folder, spaces, an emoji folder | Written where chosen | GM-27 | |
| `export-path` | A file of that name exists | The last export's name | Replaced whole after the dialog's confirm | GM-27 | |
| `export-path` | A folder it cannot write | A read-only folder | Says it failed; no file left | GM-27 | R-GM-198 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `optout-newest-pick` | Newest link mail holds `mailto:` only, or https and `mailto:`; link mails whose clock times sort opposite to their instants, across offsets and Sydney's 2026-10-04 change hour | The newest mail by instant gives the link: its first https on the service's site, else its `mailto:`; its date in Sydney | GM-16 | R-GM-49, R-GM-67, R-GM-68 | stored in `gmail-prepare-started`, scan and open |
| `outfile-stopped` | Save dialog cancelled, or the disk-full stand-in fills mid-write; Markdown and CSV | No file, not even a partial one; disk full says it failed | GM-27 | R-GM-198 | typed at `gmail-updates-midway`, export |
| `handover-downlink-off` | Downlink turned off between opening and confirming | Nothing reaches Downlink | GM-33 | R-GM-73 | stored in `gmail-updates-downlink-on`, confirm |
