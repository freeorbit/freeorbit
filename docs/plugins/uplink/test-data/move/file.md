# Move: mail saved as a file

GM-07 high risk (outside input), GM-10 low. D33, Proton, from `gmail-setup-file-address-set`. Which providers get a file is the `move-provider` classes in [mail-faults.md](mail-faults.md).

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| `gmail-move-file-saved` holds one mbox under the scratch home<br>• It parses back to the manifest's count<br>• It holds exactly the selected messages from all parts<br>• So with `takeout-parts` / All parts present, `mbox`, `message`, and `append-size` | GM-07 | R-60, R-118, R-122 |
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

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `save-path` | Unusual names | A folder under the scratch home with spaces; `Mära 山田`, in NFC and NFD; a 200-byte name | Saved there; the path shown whole, as plain text | GM-07 | R-122 |
| `save-path` | None chosen | The save dialog cancelled | Nothing written; not marked saved | GM-07 | R-122 |
| `save-path` | Read-only folder | D33's `ro` folder | Says it could not save; not marked saved; the archive unchanged | GM-07 | R-119, R-122 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `mailfile-disk-full` | D33 `full`: the volume fills partway through the save | Says it could not save; not marked saved; the archive unchanged; the partial file removed | GM-07 | R-119, R-122, R-188 | stored in `gmail-setup-file-address-set`, save |
