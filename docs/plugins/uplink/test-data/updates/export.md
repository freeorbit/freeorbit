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

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `outfile-formula-cells` | Notes and task names start with `=`, `+`, `-`, `@`, and hold commas, quotes, CRLF, `\|` | Parsed back unchanged | GM-27 | R-55 | typed at `gmail-updates-own-guides`, export both |
| `outfile-huge-note` | A 5 MB note in every persona script | Whole note in both files | GM-27 | R-71 | typed at `gmail-updates-own-guides`, export both |
| `outfile-cancelled` | Save dialog cancelled | No file, not even a partial one | GM-27 | | typed at `gmail-updates-midway`, export |
| `outfile-unwritable` | Read-only folder, then a disk-full stand-in | Says it failed; no partial file left | GM-27 | | typed at `gmail-updates-midway`, export |
| `outfile-overwrite` | A file of that name exists | Replaced whole after the dialog's confirm | GM-27 | | typed at `gmail-updates-midway`, export |
| `outfile-typical` | 180 services | Every service, once | GM-27 | | stored in `gmail-updates-typical`, export both |
| `outfile-unicode-path` | Path with CJK, spaces, and an emoji folder | Written where chosen | GM-27 | | typed at `gmail-updates-midway`, export |
| `handover-no-domains` | S12, which has no domains, ticked | Offered by name, and Downlink lists it by name | GM-33 | R-24 | stored in `gmail-updates-downlink-on`, send |
| `handover-none-ticked` | Every service unticked | Send is not offered; nothing reaches Downlink | GM-33 | R-73 | typed at `gmail-updates-downlink-on`, send |
| `handover-downlink-off` | Downlink turned off between opening and confirming | Nothing reaches Downlink | GM-33 | R-73 | stored in `gmail-updates-downlink-on`, confirm |
