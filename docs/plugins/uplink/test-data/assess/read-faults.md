# Assess: archive faults

GM-01 is high risk (outside input). D27 `small` unless a row says otherwise.

## Edge-case fixtures

Reach for each: stored in `gmail-prepare-started`, pick and read.

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `arc-two-exports` | One folder holds parts 001 and 002 of one stamp, and 001 to 003 of another; pick the first 001 | Only same-stamp parts join | GM-01 | R-95 | stored in `gmail-prepare-started`, pick and read |
| `arc-cancel-late` | `large`, cancelled at 90% of part 003 | No checklist, rows, or copied mail; parts unchanged | GM-01 | R-94 | stored in `gmail-prepare-started`, pick and read |
| `arc-truncated` | ZIP cut at 60%, central directory gone | Fails with a reason; nothing kept | GM-01 | R-94 | stored in `gmail-prepare-started`, pick and read |
| `arc-crc-bad` | One mbox entry with a wrong CRC-32 | Fails with a reason; nothing kept | GM-01 | | stored in `gmail-prepare-started`, pick and read |
| `arc-empty-part` | Part 002 is 0 bytes | Fails, naming that part; nothing kept | GM-01 | R-95 | stored in `gmail-prepare-started`, pick and read |
| `arc-not-takeout` | A ZIP of photos with no `Takeout/` folder | Fails with a reason; nothing kept | GM-01 | R-44 | stored in `gmail-prepare-started`, pick and read |
| `arc-no-mail` | A Takeout with Contacts and Drive, no Mail | A summary with zero mail that says mail is missing | GM-01, GM-02 | R-44 | stored in `gmail-prepare-started`, pick and read |
| `arc-path-escape` | Entries `../../escape.mbox`, an absolute path, and a symlink | Nothing written outside the app home; those entries not read | GM-01 | | stored in `gmail-prepare-started`, pick and read |
| `arc-bomb` | A 40 KB entry that inflates past 50 GB | Disk and memory do not grow without bound; if the read stops, nothing kept | GM-01 | | stored in `gmail-prepare-started`, pick and read |
| `arc-zip64` | One 4.5 GB mbox entry in Zip64 (APPNOTE) | Read; counts equal the manifest | GM-01 | R-43 | stored in `gmail-prepare-started`, pick and read |
| `arc-foreign-names` | German folder and file names | Same summary as the English form | GM-01 | R-66 | stored in `gmail-prepare-started`, pick and read |
| `arc-odd-name` | File name with spaces, `Mära 山田`, U+202E, 250 bytes | Name shown whole, as plain text; size right | GM-01 | | typed at `gmail-prepare-started`, pick |
| `arc-read-only` | Archive in a read-only folder | Reads; nothing asks to write beside it | GM-01 | R-94 | stored in `gmail-prepare-started`, pick and read |
| `arc-from-lines` | Bodies with `>From ` and `>>From ` lines | Message count equals the manifest | GM-01 | R-45 | stored in `gmail-prepare-started`, pick and read |
| `arc-charset-mix` | `tiny` with every charset share of core.md, 1% mislabeled | Read completes; count equals the manifest | GM-01 | R-46 | stored in `gmail-prepare-started`, pick and read |
| `arc-pick-again` | The same archive picked twice, and again after Forget | One summary; no count doubled | GM-01 | R-96 | stored in `gmail-prepare-started`, pick and read |
