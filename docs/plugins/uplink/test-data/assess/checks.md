# Assess: checks

GM-01 is high risk (outside input). DS-GM-27 `small` unless a row says otherwise. The archive's classes are `takeout-archive`, `takeout-parts`, `mbox`, and `message` in [formats.md](../formats.md).

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-16 | Picking shows the file name and size before any read; the size agrees with the file's bytes | GM-01 | | |
| C-GM-17 | Picking any one part of `large` finds the other two; the summary equals the manifest | GM-01 | R-GM-43, R-GM-95 | |
| C-GM-18 | `gmail-assess-parts-missing` names the parts it read, 001 and 002 | GM-01 | R-GM-95 | |
| C-GM-19 | The `.tgz` form gives the same summary as the ZIP | GM-01 | R-GM-43 | |
| C-GM-22 | Forget leaves no file in the app home that holds the path canary | GM-01 | R-GM-96 | |

*The size of the job.*

GM-02, low risk. DS-GM-27 unless a row says DS-GM-28.

*IMAP and an app password.*

GM-26 is high risk (privacy). DS-GM-28 `small`, Tomás. Specs: RFC 3501 §5.1.3 (folder names), RFC 6154, RFC 8314 (TLS), RFC 5530.

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-09 | The summary and scan over IMAP equal DS-GM-27 `small`'s | GM-02, GM-13, GM-26 | R-GM-97 | |
| C-GM-10 | The stand-in log for Assess and the scan holds read-only selects and header fetches only | GM-13, GM-26 | R-GM-33, R-GM-100 | |
| C-GM-11 | Move's contacts and calendar steps say they need a Takeout archive; skipping both lets the journey go on | GM-08, GM-09, GM-26 | | |
| C-GM-14 | Mail comes from one source: connecting Gmail forgets the Takeout's mail; a Takeout brought in after adds contacts, calendars, and filters only | GM-01, GM-26 | | |

*Own domain.*

GM-24, low risk. It joins Set up, whose data is in [provider/](../provider/README.md). Tomás, from `gmail-imap-at-setup`.

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `picked-file` | Odd file names | Spaces; `Mära 山田`; U+202E; a 250-byte name | Name shown whole, as plain text; size right | GM-01 | |
| `picked-file` | In a read-only folder | The folder and every part read-only | Reads; nothing asks to write beside it | GM-01 | R-GM-94 |
| `app-password` | Grouped, with white space | The canary in groups of 4 split by spaces, or U+00A0; a leading tab; trailing spaces | All white space of any kind removed; the stand-in accepts it | GM-26 | R-GM-98 |
| `app-password` | Any other text | The canary one character off; another dataset's canary | The refusal of `gmail-imap-refused` | GM-26 | R-GM-53, R-GM-98 |
| `app-password` | Empty, or white space only | Nothing typed; three spaces; a tab and U+3000 | Refused before connecting; the log shows no LOGIN | GM-26 | R-GM-98 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `arc-stop` | How the read ends early × profile {`small`, `large` in 3 parts}<br>• Cancel at 90% of the last part<br>• The last part damaged after the others are read<br>• App closed at 50%, then started again | No checklist, scan rows, or copied mail<br>• Every part hashes the same, with the same modified time<br>• After the restart it opens paused, with Resume and no archive name | GM-01 | R-GM-94 | stored in `gmail-prepare-started`, pick and read |
| `arc-pick-again` | The second pick {the same archive again; the same archive after Forget; after 003 is placed beside, from `gmail-assess-parts-missing`} | One summary; no count doubled; with 003 added, the summary equals the manifest | GM-01 | R-GM-96 | stored in `gmail-assess-summary` or `gmail-assess-parts-missing`, pick and read |
| `imapgate-resume` | How the scan breaks at 40% of `large` {BYE; `NO [UNAVAILABLE]`; pause and resume; disconnect, then reconnect with the password} × one folder's UIDVALIDITY {same, changed}, pairwise | Rows so far kept; after reconnecting, counts equal the manifest; a changed folder is read again, and no count is doubled | GM-13, GM-26 | R-GM-97, R-GM-181 | stored in `gmail-imap-connected`, scan, break, resume |
