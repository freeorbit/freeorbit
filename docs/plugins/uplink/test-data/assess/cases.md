# Assess: cases

GM-01 is high risk (outside input). DS-GM-27 `small` unless a row says otherwise. The archive's classes are `takeout-archive`, `takeout-parts`, `mbox`, and `message` in [formats.md](../formats.md).

GM-02, low risk. DS-GM-27 unless a row says DS-GM-28.

GM-26 is high risk (privacy). DS-GM-28 `small`, Tomás. Specs: RFC 3501 §5.1.3 (folder names), RFC 6154, RFC 8314 (TLS), RFC 5530.

GM-24, low risk. It joins Set up, whose data is in [provider/](../provider.md). Tomás, from `gmail-imap-at-setup`.

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `picked-file` | Odd file names | Spaces; `Mära 山田`; U+202E; a 250-byte name | Name shown whole, as plain text; size right | GM-01 | |
| `picked-file` | In a read-only folder | The folder and every part read-only | Reads; nothing asks to write beside it | GM-01 | R-GM-94 |
| `picked-files` | Parts of one export, mail in several | `large` 002 and 003, both with mail | One mail source; each message once | GM-01 | R-GM-95 |
| `picked-files` | Another export without mail | `small` then `contacts-only`; `contacts-only` then `small` | Both accepted; contacts and calendars from both; mail from `small` only | GM-01 | R-GM-95 |
| `picked-files` | Another export with mail | `later` beside `small`; Ines's `ines` beside Mara's `small` | Refused before the read, with why; nothing read from it | GM-01 | R-GM-95 |
| `picked-files` | The same file twice | One part picked twice in one pick; picked again after removing it | Listed once | GM-01 | R-GM-95 |
| `app-password` | Grouped, with white space | The canary in groups of 4 split by spaces, or U+00A0; a leading tab; trailing spaces | All white space of any kind removed; the stand-in accepts it | GM-26 | none |
| `app-password` | Any other text | The canary one character off; another dataset's canary | The refusal of `gmail-imap-refused` | GM-26 | none |
| `app-password` | Empty, or white space only | Nothing typed; three spaces; a tab and U+3000 | Refused before connecting; the log shows no LOGIN | GM-26 | none |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `arc-stop` | How the read ends early × profile {`small`, `large` in 3 parts}<br>• × which read {the first; the mail replaced by `later`}<br>• Cancel at 90% of the last part<br>• The last part damaged after the others are read<br>• App closed at 50%, then started again | No checklist, scan rows, or copied mail<br>• Every part hashes the same, with the same modified time<br>• After the restart it opens paused, with Resume and no archive name<br>• A replacement read cut short leaves the mail, summary, and checklist from before | GM-01 | R-GM-94 | stored in `gmail-prepare-started`, pick and read, or stored in `gmail-assess-files-replace`, replace and read |
| `arc-pick-again` | The second pick {the same archive again; the same archive after Forget; after 003 is placed beside, from `gmail-assess-parts-missing`; the moved part chosen again, and Forget chosen instead, from `gmail-assess-file-gone`} | One summary; no count doubled; with 003 added, the summary equals the manifest<br>• After Forget, no file in the app home holds any path canary | GM-01 | R-GM-96 | stored in `gmail-assess-summary`, `gmail-assess-parts-missing`, or `gmail-assess-file-gone`, pick and read |
| `arc-two-exports` | Pairwise:<br>• The picks {`large` 001, `contacts-only`; `contacts-only`, `small`}<br>• or {`small`, `later`; `small`, `ines`}<br>• × when the second comes {before the read; after it}<br>• × the offer of `large`'s other parts {taken; declined} | Mail from one export only<br>• No `DLPH-D27-LATER-` message beside `small`'s<br>• None doubled<br>• Another export's mail: refused before the read (G-GM-15)<br>• After the read it asks to replace<br>• Declined parts are not read; the summary names only the files read<br>• Every file hashes the same | GM-01 | R-GM-94, R-GM-95, R-GM-96 | stored in `gmail-assess-files`, pick and read |
