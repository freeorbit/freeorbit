# Move: mail

GM-07, high risk (outside input); input classes and edge cases in [mail-faults.md](mail-faults.md). D32 from `gmail-move-choosing`, unless a row names D34.

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| The folder list equals the manifest's, with the `move-folders` classes' Archived and unticked Spam and Trash | GM-07 | R-117, R-118 |
| An excluded label sends none of the messages whose only folder it is | GM-07 | R-121 |
| Progress shows the current folder and overall progress, and both reach the manifest's counts | GM-07 | R-118 |
| `gmail-move-copy-paused` shows the same progress after the restart, and resuming ends with each message kept once in each selected folder it is in | GM-07 | R-121 |
| `gmail-move-label-dropped` marks that folder failed and the rest copied<br>• Retry APPENDs only the messages the stand-in lacks<br>• It ends with each kept once in each selected folder it is in<br>• Its log shows none sent twice | GM-07 | R-116, R-121, R-152, R-153 |
| `gmail-move-copy-frozen` shows Inbox copied and the other selected folders copying.<br>• Spam and Trash excluded, and about 62% of the copies<br>• Resumed, it keeps each message once in each selected folder it is in | GM-07 | R-121, R-153, R-160 |
| With `refuse`, the folder is marked failed and the others stay copied | GM-07 | R-116 |
| Each kept message matches its manifest Message-ID, body canary, and date<br>• Across the `message` and `mbox` classes<br>• Copied byte for byte, with the Date header unchanged<br>• Kept once per folder, matched by body canary<br>• So under `message` / Message-ID missing or shared too | GM-07 | R-121, R-153 |
| With `takeout-parts` / All parts present, Move copies every selected message from all parts, once | GM-07 | R-118 |
| After the copy, a retry, and the check, the archive is unchanged | GM-07 | R-119 |
| `gmail-move-empty` shows nothing to copy, and nothing reaches the stand-in | GM-07 | |
| In `gmail-move-ines`, the stand-in keeps all 7 messages | GM-07 | R-118 |
| `gmail-move-imap-copied` matches D28's selected folders; the Gmail stand-in logs no write and changes no flag | GM-07, GM-26 | R-33, R-123 |
| `gmail-move-imap-ready` lists D28 `small`'s folders at the manifest's counts. The provider stand-in logs nothing. The Gmail stand-in logs reads only | GM-07, GM-26 | R-33, R-123 |
| No log holds a subject, body, or address canary | GM-07 | R-21 |
| The help says Gmail is not changed, that I can leave the page, and that finished folders stay copied | GM-07 | |
| All of the above with AI off and no model | GM-07 | R-27 |
| A turned-away message (`refuse-one`, or `append-size` past the limit) shows in a turned-away count; the rest of its folder is copied | GM-07 | R-152, R-154 |
