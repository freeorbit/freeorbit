# Assess: bring in an archive

GM-01 is high risk (outside input). DS-GM-27 `small` unless a row says otherwise. The archive's classes are `takeout-archive`, `takeout-parts`, `mbox`, and `message` in [formats.md](../formats.md).

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-15 | The step and its help say the archive is read-only, name messages, contacts, and calendars as what is read, and say the file and Gmail are not changed | GM-01 | | |
| C-GM-16 | Picking shows the file name and size before any read; the size agrees with the file's bytes | GM-01 | | |
| C-GM-17 | Picking any one part of `large` finds the other two; the summary equals the manifest | GM-01 | R-GM-43, R-GM-95 | |
| C-GM-18 | `gmail-assess-parts-missing` names the parts it read, 001 and 002 | GM-01 | R-GM-95 | |
| C-GM-19 | The `.tgz` form gives the same summary as the ZIP | GM-01 | R-GM-43 | |
| C-GM-20 | After a read, a forget, and a failed read, every part hashes the same, with the same modified time | GM-01 | R-GM-94 | |
| C-GM-21 | No stand-in logs a request during Assess | GM-01 | R-GM-31, R-GM-32 | |
| C-GM-22 | Forget leaves no file in the app home that holds the path canary | GM-01 | R-GM-96 | |
| C-GM-23 | A cancelled read leaves no checklist, no scan rows, and no copied mail | GM-01 | | |
| C-GM-24 | Each class below gives its Expect at pick and read<br>• Every `takeout-archive` and `takeout-parts` class<br>• `mbox` / `From ` at a body line start<br>• `message` / Wrong or mixed charsets<br>• A failing one leaves no checklist and no copied mail | GM-01 | R-GM-94 | |

*The size of the job.*

GM-02, low risk. DS-GM-27 unless a row says DS-GM-28.

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-25 | `gmail-assess-summary` shows the manifest's counts: messages and mailbox bytes, Spam, Trash, and Drafts included.<br>• Also 60 contacts, 2 calendars, and the service estimate<br>• `tiny`, `typical`, and `large` match their manifests too | GM-02 | R-GM-38 | |
| C-GM-26 | `gmail-assess-empty` shows a zero for every count and an estimate of 0, and still offers continue and stop; `gmail-assess-ines` shows 0 contacts and 0 calendars | GM-02 | | |
| C-GM-27 | The summary and its help say the counts are a snapshot that leaves out mail after the export, and the service count is an estimate | GM-02 | | |
| C-GM-28 | Stop without forget keeps the path and summary; stop with forget is `gmail-assess-forgotten` | GM-02 | R-GM-94, R-GM-96 | |
| C-GM-29 | Continue opens Choose a provider with nothing copied | GM-02 | | |
| C-GM-30 | No summary line shows a domain, an address, a subject, or a canary | GM-02 | R-GM-21 | |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `picked-file` | Odd file names | Spaces; `Mära 山田`; U+202E; a 250-byte name | Name shown whole, as plain text; size right | GM-01 | |
| `picked-file` | In a read-only folder | The folder and every part read-only | Reads; nothing asks to write beside it | GM-01 | R-GM-94 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `arc-stop` | How the read ends early × profile {`small`, `large` in 3 parts}<br>• Cancel at 90% of the last part<br>• The last part damaged after the others are read<br>• App closed at 50%, then started again | No checklist, scan rows, or copied mail<br>• Every part hashes the same, with the same modified time<br>• After the restart it opens paused, with Resume and no archive name | GM-01 | R-GM-94 | stored in `gmail-prepare-started`, pick and read |
| `arc-pick-again` | The second pick {the same archive again; the same archive after Forget; after 003 is placed beside, from `gmail-assess-parts-missing`} | One summary; no count doubled; with 003 added, the summary equals the manifest | GM-01 | R-GM-96 | stored in `gmail-assess-summary` or `gmail-assess-parts-missing`, pick and read |
