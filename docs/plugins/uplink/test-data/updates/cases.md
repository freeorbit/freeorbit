# Guided account updates: cases

GM-16 is high risk (outside input, privacy). DS-GM-23, with fixture catalog v1 unless a row says v2 or the app. Its input classes are format ones, in [formats.md](../formats.md).

GM-17, GM-18, and GM-34 are low risk. DS-GM-23 `tiny` unless a row names `typical`.

GM-31 is low risk (Ken, 2026-11-13), so it gets no edge-case fixtures. Starts from `gmail-updates-fresh`, `gmail-updates-own-guides`, or `gmail-updates-catalog-v2`.

GM-27 and GM-33 are high risk (privacy).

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
