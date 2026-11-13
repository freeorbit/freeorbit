# Guided account updates: export and hand-over

GM-27 and GM-33 are high risk (privacy).

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| Export from `gmail-updates-own-guides` while filtered to Shopping writes all 12 services | GM-27 | |
| Markdown and CSV both parse back, with service, category, status, suggested task, and each task's shipped or not-covered state | GM-27 | R-54 |
| Own guides and "Close loyalty card" appear with their sources, marked mine; the v2 export says nothing about "updated" | GM-27 | |
| S12 says it was added by the user | GM-27 | |
| The export has no body, subject, address, unsubscribe, or app-password canary, and no address list | GM-27 | R-23 |
| Export works in a home where AI was never turned on | GM-27 | R-27 |
| Send to Downlink is absent in `gmail-updates-fresh` and sits beside Export in `gmail-updates-downlink-on` | GM-33 | |
| The hand-over shows each service with name and domains; skipped S6 is unticked until ticked | GM-33 | |
| Downlink then lists only names and domains: no status, category, guide, or canary | GM-33 | R-24, R-73 |
| The checklist is unchanged after sending; from `gmail-updates-downlink-sent`, sending S1 and S4 adds only S4 | GM-33 | R-73 |
| Both files give back every `export-text` class in formats.md unchanged | GM-27 | R-55, R-71 |
| In `gmail-updates-typical`, both files list each of the 180 services once | GM-27 | |
| Ticking S12, which has no domains, offers it by name, and Downlink lists it by name | GM-33 | R-24 |
| With every service unticked, Send is not offered and nothing reaches Downlink | GM-33 | R-73 |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `export-path` | Names in any script | A CJK folder, spaces, an emoji folder | Written where chosen | GM-27 | |
| `export-path` | A file of that name exists | The last export's name | Replaced whole after the dialog's confirm | GM-27 | |
| `export-path` | A folder it cannot write | A read-only folder | Says it failed; no file left | GM-27 | R-198 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `outfile-stopped` | Save dialog cancelled, or the disk-full stand-in fills mid-write; Markdown and CSV | No file, not even a partial one; disk full says it failed | GM-27 | R-198 | typed at `gmail-updates-midway`, export |
| `handover-downlink-off` | Downlink turned off between opening and confirming | Nothing reaches Downlink | GM-33 | R-73 | stored in `gmail-updates-downlink-on`, confirm |
