# Move: mail saved as a file

GM-07 high risk (outside input), GM-10 low. D33, Proton, from `gmail-setup-file-address-set`.

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| `gmail-move-file-saved` holds one mbox under the scratch home; it parses, and holds exactly the selected messages | GM-07 | R-60, R-118, R-122 |
| No provider stand-in is started, and no request is logged | GM-07 | R-122 |
| The step says to import the file on Proton's own page, and to say when it is done | GM-07 | |
| The archive is unchanged after the save | GM-07 | R-119 |
| Marking it imported asks for the count Proton shows (`gmail-move-file-imported`) | GM-10 | |
| Typing N shows no difference | GM-10 | R-118 |
| N − 3 says plainly that 3 fewer arrived; N + 3 that 3 more did | GM-10 | R-118 |
| A difference can be acknowledged, and the journey goes on | GM-10 | |
| `gmail-move-file-counts-typed` says 88 fewer arrived, shows no contacts difference, and shows calendars as skipped. Mail's difference offers Back to Mail and Accept and continue | GM-10 | R-118 |
| With `ines`, the file holds 7 messages | GM-07 | R-118 |
| All of the above with AI off and no model | GM-07, GM-10 | R-27 |
| With Tuta picked, mail is saved as one file as for Proton, and no provider stand-in starts | GM-07 | R-122, R-155 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `mailfile-split` | D27 `large` in 3 parts, Proton | One file holding every selected message from all parts, once | GM-07 | R-60, R-118, R-122 | stored in `gmail-setup-file-address-set`, save |
| `mailfile-tuta` | Tuta picked in place of Proton | One file, as for Proton; no stand-in started | GM-07 | R-122, R-155 | stored in `gmail-setup-file-address-set`, re-pick Tuta and save |
| `mailfile-odd-path` | Save folder under the scratch home named with spaces, `Mära 山田`, and 200 bytes | Saved there; the path shown whole as plain text | GM-07 | R-122 | typed at `gmail-setup-file-address-set`, save dialog |
| `mailfile-cancel` | Save dialog cancelled | Nothing written; not marked saved | GM-07 | R-122 | typed at `gmail-setup-file-address-set`, save dialog |
| `mailfile-unwritable` | Chosen folder read-only; then the scratch volume full partway | Says it could not save; not marked saved; archive unchanged | GM-07 | R-119, R-122 | stored in `gmail-setup-file-address-set`, save |
| `mailfile-from-lines` | Bodies with `From ` and `>From ` at line starts | The file parses back to the manifest's count | GM-07 | R-45, R-60 | stored in `gmail-setup-file-address-set`, save |
| `mailfile-oversize` | D32 `oversize` messages, Proton | Both kept in the file, which has no size limit, and still parses | GM-07 | R-60, R-154 | stored in `gmail-setup-file-address-set`, save |
