# Move: mail copy input classes and edge cases

GM-07 is high risk (outside input). DS-GM-32 to the provider stand-in, unless a row says otherwise. The archive's and messages' classes are in [formats.md](../formats.md); the save path's are in [file](#input-classes).

GM-07, high risk (outside input); input classes and edge cases in [mail-faults](#input-classes). DS-GM-32 from `gmail-move-choosing`, unless a row names DS-GM-34.

GM-10, low risk. DS-GM-32 from `gmail-move-all-copied`, unless a row says otherwise. The file path is in [file](#input-classes).

GM-07 high risk (outside input), GM-10 low. DS-GM-33, Proton, from `gmail-setup-file-address-set`. Which providers get a file is the `move-provider` classes in [mail-faults](#input-classes).

*Contacts.* GM-08, low risk. DS-GM-32 from `gmail-move-mail-copied`, unless a row says otherwise. GM-09, low risk. DS-GM-32 from `gmail-move-mail-copied`, unless a row says otherwise.

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `move-folders` | Several folder labels, all ticked | Inbox and a user label; three nested user labels | Kept once in each folder | GM-07 | R-GM-121, R-GM-153 |
| `move-folders` | No folder label | None at all; only Important, Starred, Unread, Opened, All Mail, or a Category label | Listed and kept under Archived | GM-07 | R-GM-117 |
| `move-folders` | Spam or Trash | Spam; Trash | Listed unticked, shown excluded with Include | GM-07 | R-GM-117 |
| `append-size` | At the limit | 67,108,864 bytes sent | Copied | GM-07 | R-GM-154 |
| `append-size` | Past the limit | 67,108,865 bytes sent | Counted turned away; no APPEND logged for it; the rest of its folder copied | GM-07 | R-GM-152, R-GM-154 |
| `append-size` | Either, to a saved file | Both sizes, Proton | Both in the file, which still parses | GM-07 | R-GM-60, R-GM-154 |
| `move-provider` | Writable | Fastmail, Zoho, Mailfence | IMAP copy to the provider stand-in; no file saved | GM-07 | R-GM-108, R-GM-155 |
| `move-provider` | Not writable | Proton, Tuta | One saved mbox; no provider stand-in starts | GM-07 | R-GM-122, R-GM-155 |
| `save-path` | Unusual names | A folder under the scratch home with spaces; `Mära 山田`, in NFC and NFD; a 200-byte name | Saved there; the path shown whole, as plain text | GM-07 | R-GM-122 |
| `save-path` | None chosen | The save dialog cancelled | Nothing written; not marked saved | GM-07 | R-GM-122 |
| `save-path` | Read-only folder | DS-GM-33's `ro` folder | Says it could not save; not marked saved; the archive unchanged | GM-07 | R-GM-119, R-GM-122 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `mailcopy-two-folders-one-off` | A message labelled Inbox and a user label; the user label unticked before the copy | Kept in Inbox only; nothing APPENDed to the unticked folder | GM-07 | R-GM-117, R-GM-153 | typed at `gmail-move-choosing`, untick and copy |
| `mailcopy-retry` | After `drop` or after `refuse-one`; Retry pressed once or twice fast | One retry runs; nothing twice in a folder<br>• It APPENDs only what the stand-in lacks<br>• After `refuse-one`, it sends the turned-away message again<br>• After `refuse-one`, the folder shows Copied with a turned-away note | GM-07 | R-GM-152, R-GM-153 | stored in `gmail-move-label-dropped`, or `gmail-move-choosing` copied with `refuse-one`, then retry |
| `mailcopy-quit-mid-append` | DS-GM-32 `large`, resumed, then a hard quit during an APPEND, then restart and resume | Each message once per folder; the cut message kept once, whole, or not at all | GM-07 | R-GM-121, R-GM-153 | stored in `gmail-move-copy-paused`, resume and quit |
| `mailfile-disk-full` | DS-GM-33 `full`: the volume fills partway through the save | Says it could not save; not marked saved; the archive unchanged; the partial file removed | GM-07 | R-GM-119, R-GM-122, R-GM-188 | stored in `gmail-setup-file-address-set`, save |
