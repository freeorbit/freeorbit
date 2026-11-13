# Assess: bring in an archive

GM-01 is high risk (outside input). D27 `small` unless a row says otherwise.

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| The step and its help say the archive is read-only, name messages, contacts, and calendars as what is read, and say the file and Gmail are not changed | GM-01 | |
| Picking shows the file name and size before any read; the size agrees with the file's bytes | GM-01 | |
| Picking any one part of `large` finds the other two; the summary equals the manifest | GM-01 | R-43, R-95 |
| `gmail-assess-parts-missing` names the parts it read, 001 and 002 | GM-01 | R-95 |
| The `.tgz` form gives the same summary as the ZIP | GM-01 | R-43 |
| After a read, a forget, and a failed read, every part hashes the same, with the same modified time | GM-01 | R-94 |
| No stand-in logs a request during Assess | GM-01 | R-31, R-32 |
| Forget leaves no file in the app home that holds the path canary | GM-01 | R-96 |
| A cancelled read leaves no checklist, no scan rows, and no copied mail | GM-01 | |
| All of the above with AI off and no model | GM-01 | R-27 |

The fixtures are in [read-faults.md](read-faults.md).
