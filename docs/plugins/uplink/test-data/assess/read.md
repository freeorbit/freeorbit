# Assess: bring in an archive

GM-01 is high risk (outside input). D27 `small` unless a row says otherwise. The archive's classes are `takeout-archive`, `takeout-parts`, `mbox`, and `message` in [formats.md](../formats.md).

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-15 | The step and its help say the archive is read-only, name messages, contacts, and calendars as what is read, and say the file and Gmail are not changed | GM-01 | | |
| C-16 | Picking shows the file name and size before any read; the size agrees with the file's bytes | GM-01 | | |
| C-17 | Picking any one part of `large` finds the other two; the summary equals the manifest | GM-01 | R-43, R-95 | |
| C-18 | `gmail-assess-parts-missing` names the parts it read, 001 and 002 | GM-01 | R-95 | |
| C-19 | The `.tgz` form gives the same summary as the ZIP | GM-01 | R-43 | |
| C-20 | After a read, a forget, and a failed read, every part hashes the same, with the same modified time | GM-01 | R-94 | |
| C-21 | No stand-in logs a request during Assess | GM-01 | R-31, R-32 | |
| C-22 | Forget leaves no file in the app home that holds the path canary | GM-01 | R-96 | |
| C-23 | A cancelled read leaves no checklist, no scan rows, and no copied mail | GM-01 | | |
| C-24 | Each class below gives its Expect at pick and read<br>• Every `takeout-archive` and `takeout-parts` class<br>• `mbox` / `From ` at a body line start<br>• `message` / Wrong or mixed charsets<br>• A failing one leaves no checklist and no copied mail | GM-01 | R-94 | |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `picked-file` | Odd file names | Spaces; `Mära 山田`; U+202E; a 250-byte name | Name shown whole, as plain text; size right | GM-01 | |
| `picked-file` | In a read-only folder | The folder and every part read-only | Reads; nothing asks to write beside it | GM-01 | R-94 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `arc-stop` | How the read ends early × profile {`small`, `large` in 3 parts}<br>• Cancel at 90% of the last part<br>• The last part damaged after the others are read<br>• App closed at 50%, then started again | No checklist, scan rows, or copied mail<br>• Every part hashes the same, with the same modified time<br>• After the restart it opens paused, with Resume and no archive name | GM-01 | R-94 | stored in `gmail-prepare-started`, pick and read |
| `arc-pick-again` | The second pick {the same archive again; the same archive after Forget; after 003 is placed beside, from `gmail-assess-parts-missing`} | One summary; no count doubled; with 003 added, the summary equals the manifest | GM-01 | R-96 | stored in `gmail-assess-summary` or `gmail-assess-parts-missing`, pick and read |
