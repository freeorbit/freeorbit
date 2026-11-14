# Move: mail copy input classes and edge cases

GM-07 is high risk (outside input). DS-GM-32 to the provider stand-in, unless a row says otherwise. The archive's and messages' classes are in [formats.md](../formats.md); the save path's are in [file.md](mail.md).

## Checks

*Mail.*

GM-07, high risk (outside input); input classes and edge cases in [mail-faults.md](mail.md). DS-GM-32 from `gmail-move-choosing`, unless a row names DS-GM-34.

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-128 | The folder list is the manifest's, with `move-folders`' Archived and unticked Spam and Trash<br>• An excluded label sends none of the messages whose only folder it is | GM-07 | R-GM-117, R-GM-118, R-GM-121 | |
| C-GM-129 | Progress shows the current folder and overall progress, and both reach the manifest's counts | GM-07 | R-GM-118 | |
| C-GM-130 | `gmail-move-label-dropped`, or a folder under `refuse`, is marked failed and the rest copied<br>• Retry APPENDs only the messages the stand-in lacks<br>• It ends with each kept once in each selected folder it is in<br>• Its log shows none sent twice | GM-07 | R-GM-116, R-GM-121, R-GM-152, R-GM-153 | |
| C-GM-131 | `gmail-move-copy-frozen` shows Inbox copied and the other selected folders copying.<br>• Spam and Trash excluded, and about 62% of the copies<br>• `gmail-move-copy-paused` shows the same progress after the restart<br>• Resumed, each keeps each message once in each selected folder it is in | GM-07 | R-GM-121, R-GM-153, R-GM-160 | |
| C-GM-132 | Each kept message matches its manifest Message-ID, body canary, and date<br>• Across the `message` and `mbox` classes<br>• Copied byte for byte, with the Date header unchanged<br>• Kept once per folder, matched by body canary<br>• So under `message` / Message-ID missing or shared too<br>• From all parts, once, under `takeout-parts` / All parts present | GM-07 | R-GM-118, R-GM-121, R-GM-153 | |
| C-GM-133 | `gmail-move-empty` shows nothing to copy, and nothing reaches the stand-in; in `gmail-move-ines`, it keeps all 7 messages | GM-07 | R-GM-118 | |
| C-GM-134 | `gmail-move-imap-ready` lists DS-GM-28 `small`'s folders at the manifest's counts; `gmail-move-imap-copied` matches the selected ones.<br>• Before the copy the provider stand-in logs nothing<br>• The Gmail stand-in logs reads only, and changes no flag | GM-07, GM-26 | R-GM-33, R-GM-123 | |
| C-GM-135 | No log holds a subject, body, or address canary | GM-07 | R-GM-21 | |
| C-GM-136 | The help says Gmail is not changed, that I can leave the page, and that finished folders stay copied | GM-07 | | walk |
| C-GM-137 | A turned-away message (`refuse-one`, or `append-size` past the limit) shows in a turned-away count; the rest of its folder is copied | GM-07 | R-GM-152, R-GM-154 | |

*Checking the move.*

GM-10, low risk. DS-GM-32 from `gmail-move-all-copied`, unless a row says otherwise. The file path is in [file.md](mail.md).

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-112 | Mail, contacts, and calendars each show Gmail and new counts, both the manifest's<br>• Excluded folders and calendars are counted on neither side<br>• In `gmail-move-skipped-both`, only mail is counted | GM-10 | R-GM-117, R-GM-118 | |
| C-GM-113 | `gmail-move-counts-off` says plainly that mail differs by one.<br>• Retrying from there ends with equal counts and no message doubled<br>• Acknowledging the difference continues to Forwarding | GM-10 | R-GM-116, R-GM-121 | |
| C-GM-114 | After `gmail-move-label-dropped` with no retry, the check shows that folder's messages missing | GM-10 | R-GM-118 | |
| C-GM-115 | In `gmail-move-imap-copied`, mail is counted against DS-GM-28's folders | GM-10, GM-26 | R-GM-97 | |
| C-GM-116 | The help says what is counted on each side and why the counts can differ | GM-10 | | walk |

*Mail saved as a file.*

GM-07 high risk (outside input), GM-10 low. DS-GM-33, Proton, from `gmail-setup-file-address-set`. Which providers get a file is the `move-provider` classes in [mail-faults.md](mail.md).

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-124 | `gmail-move-file-saved` holds one mbox under the scratch home; with `ines`, 7 messages<br>• It parses back to the manifest's count<br>• It holds exactly the selected messages from all parts<br>• So with `takeout-parts` / All parts present, `mbox`, `message`, and `append-size` | GM-07 | R-GM-60, R-GM-118, R-GM-122 | |
| C-GM-125 | The step says to import the file on Proton's own page, then say when done<br>• Marking it imported asks for the count Proton shows (`gmail-move-file-imported`)<br>• A difference can be acknowledged, and the journey goes on | GM-07, GM-10 | | |
| C-GM-126 | Typing N shows no difference; N − 3 says plainly that 3 fewer arrived, and N + 3 that 3 more did | GM-10 | R-GM-118 | |
| C-GM-127 | `gmail-move-file-counts-typed` says 88 fewer arrived, shows no contacts difference, and shows calendars as skipped. Mail's difference offers Back to Mail and Accept and continue | GM-10 | R-GM-118 | |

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
