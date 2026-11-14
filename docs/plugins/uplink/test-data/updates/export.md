# Guided account updates: export and hand-over

GM-27 and GM-33 are high risk (privacy).

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-214 | Export from `gmail-updates-own-guides` while filtered to Shopping writes all 12 services; from `gmail-updates-typical`, each of 180 once | GM-27 | | |
| C-GM-215 | Markdown and CSV both parse back, with service, category, status, and suggested task.<br>• Each task's state: shipped or not covered<br>• Both give back every `export-text` class in formats.md unchanged | GM-27 | R-GM-54, R-GM-55, R-GM-71 | |
| C-GM-216 | Own guides and "Close loyalty card" appear with their sources, marked mine<br>• The v2 export says nothing about "updated"<br>• S12 says it was added by the user | GM-27 | | |
| C-GM-217 | Send to Downlink is absent in `gmail-updates-fresh` and sits beside Export in `gmail-updates-downlink-on`.<br>• With every service unticked, Send is not offered and nothing reaches Downlink | GM-33 | R-GM-73 | |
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
| `outfile-stopped` | Save dialog cancelled, or the disk-full stand-in fills mid-write; Markdown and CSV | No file, not even a partial one; disk full says it failed | GM-27 | R-GM-198 | typed at `gmail-updates-midway`, export |
| `handover-downlink-off` | Downlink turned off between opening and confirming | Nothing reaches Downlink | GM-33 | R-GM-73 | stored in `gmail-updates-downlink-on`, confirm |
