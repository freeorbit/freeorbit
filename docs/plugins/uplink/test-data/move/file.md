# Move: mail saved as a file

GM-07 high risk (outside input), GM-10 low. DS-GM-33, Proton, from `gmail-setup-file-address-set`. Which providers get a file is the `move-provider` classes in [mail-faults.md](mail-faults.md).

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-124 | `gmail-move-file-saved` holds one mbox under the scratch home; with `ines`, 7 messages<br>• It parses back to the manifest's count<br>• It holds exactly the selected messages from all parts<br>• So with `takeout-parts` / All parts present, `mbox`, `message`, and `append-size` | GM-07 | R-GM-60, R-GM-118, R-GM-122 | |
| C-GM-125 | The step says to import the file on Proton's own page, then say when done<br>• Marking it imported asks for the count Proton shows (`gmail-move-file-imported`)<br>• A difference can be acknowledged, and the journey goes on | GM-07, GM-10 | | |
| C-GM-126 | Typing N shows no difference; N − 3 says plainly that 3 fewer arrived, and N + 3 that 3 more did | GM-10 | R-GM-118 | |
| C-GM-127 | `gmail-move-file-counts-typed` says 88 fewer arrived, shows no contacts difference, and shows calendars as skipped. Mail's difference offers Back to Mail and Accept and continue | GM-10 | R-GM-118 | |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `save-path` | Unusual names | A folder under the scratch home with spaces; `Mära 山田`, in NFC and NFD; a 200-byte name | Saved there; the path shown whole, as plain text | GM-07 | R-GM-122 |
| `save-path` | None chosen | The save dialog cancelled | Nothing written; not marked saved | GM-07 | R-GM-122 |
| `save-path` | Read-only folder | DS-GM-33's `ro` folder | Says it could not save; not marked saved; the archive unchanged | GM-07 | R-GM-119, R-GM-122 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `mailfile-disk-full` | DS-GM-33 `full`: the volume fills partway through the save | Says it could not save; not marked saved; the archive unchanged; the partial file removed | GM-07 | R-GM-119, R-GM-122, R-GM-188 | stored in `gmail-setup-file-address-set`, save |
