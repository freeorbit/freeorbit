# Move: mail

GM-07, high risk (outside input); input classes and edge cases in [mail-faults.md](mail-faults.md). D32 from `gmail-move-choosing`, unless a row names D34.

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-128 | The folder list is the manifest's, with `move-folders`' Archived and unticked Spam and Trash<br>• An excluded label sends none of the messages whose only folder it is | GM-07 | R-117, R-118, R-121 | |
| C-129 | Progress shows the current folder and overall progress, and both reach the manifest's counts | GM-07 | R-118 | |
| C-130 | `gmail-move-label-dropped`, or a folder under `refuse`, is marked failed and the rest copied<br>• Retry APPENDs only the messages the stand-in lacks<br>• It ends with each kept once in each selected folder it is in<br>• Its log shows none sent twice | GM-07 | R-116, R-121, R-152, R-153 | |
| C-131 | `gmail-move-copy-frozen` shows Inbox copied and the other selected folders copying.<br>• Spam and Trash excluded, and about 62% of the copies<br>• `gmail-move-copy-paused` shows the same progress after the restart<br>• Resumed, each keeps each message once in each selected folder it is in | GM-07 | R-121, R-153, R-160 | |
| C-132 | Each kept message matches its manifest Message-ID, body canary, and date<br>• Across the `message` and `mbox` classes<br>• Copied byte for byte, with the Date header unchanged<br>• Kept once per folder, matched by body canary<br>• So under `message` / Message-ID missing or shared too<br>• From all parts, once, under `takeout-parts` / All parts present | GM-07 | R-118, R-121, R-153 | |
| C-133 | `gmail-move-empty` shows nothing to copy, and nothing reaches the stand-in; in `gmail-move-ines`, it keeps all 7 messages | GM-07 | R-118 | |
| C-134 | `gmail-move-imap-ready` lists D28 `small`'s folders at the manifest's counts; `gmail-move-imap-copied` matches the selected ones.<br>• Before the copy the provider stand-in logs nothing<br>• The Gmail stand-in logs reads only, and changes no flag | GM-07, GM-26 | R-33, R-123 | |
| C-135 | No log holds a subject, body, or address canary | GM-07 | R-21 | |
| C-136 | The help says Gmail is not changed, that I can leave the page, and that finished folders stay copied | GM-07 | | walk |
| C-137 | A turned-away message (`refuse-one`, or `append-size` past the limit) shows in a turned-away count; the rest of its folder is copied | GM-07 | R-152, R-154 | |

*Checking the move.*

GM-10, low risk. D32 from `gmail-move-all-copied`, unless a row says otherwise. The file path is in [file.md](file.md).

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-112 | Mail, contacts, and calendars each show Gmail and new counts, both the manifest's<br>• Excluded folders and calendars are counted on neither side<br>• In `gmail-move-skipped-both`, only mail is counted | GM-10 | R-117, R-118 | |
| C-113 | `gmail-move-counts-off` says plainly that mail differs by one.<br>• Retrying from there ends with equal counts and no message doubled<br>• Acknowledging the difference continues to Forwarding | GM-10 | R-116, R-121 | |
| C-114 | After `gmail-move-label-dropped` with no retry, the check shows that folder's messages missing | GM-10 | R-118 | |
| C-115 | In `gmail-move-imap-copied`, mail is counted against D28's folders | GM-10, GM-26 | R-97 | |
| C-116 | The help says what is counted on each side and why the counts can differ | GM-10 | | walk |
