# Move: mail

GM-07, high risk (outside input); edge cases in [mail-faults.md](mail-faults.md). D32 from `gmail-move-choosing`, unless a row names D34.

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| The folder list equals the manifest's, with Spam and Trash unticked | GM-07 | R-117, R-118 |
| An excluded label sends none of the messages whose only folder it is | GM-07 | R-121 |
| Progress shows the current folder and overall progress, and both reach the manifest's counts | GM-07 | R-118 |
| `gmail-move-copy-paused` shows the same progress after the restart, and resuming ends with each message kept once in each selected folder it is in | GM-07 | R-121 |
| `gmail-move-label-dropped` marks that folder failed and the rest copied; retry ends with each message kept once in each selected folder it is in | GM-07 | R-116, R-121 |
| `gmail-move-copy-frozen` shows Inbox copied and the other selected folders copying.<br>• Spam and Trash excluded, and about 62% of the copies<br>• Resumed, it keeps each message once in each selected folder it is in | GM-07 | R-121, R-153, R-160 |
| With `refuse`, the folder is marked failed and the others stay copied | GM-07 | R-116 |
| Each kept message matches its manifest Message-ID, body canary, and date | GM-07 | R-121 |
| After the copy, a retry, and the check, the archive is unchanged | GM-07 | R-119 |
| `gmail-move-empty` shows nothing to copy, and nothing reaches the stand-in | GM-07 | |
| In `gmail-move-ines`, the stand-in keeps all 7 messages | GM-07 | R-118 |
| `gmail-move-imap-copied` matches D28's selected folders; the Gmail stand-in logs no write and changes no flag | GM-07, GM-26 | R-33, R-123 |
| `gmail-move-imap-ready` lists D28 `small`'s folders at the manifest's counts. The provider stand-in logs nothing. The Gmail stand-in logs reads only | GM-07, GM-26 | R-33, R-123 |
| No log holds a subject, body, or address canary | GM-07 | R-21 |
| The help says Gmail is not changed, that I can leave the page, and that finished folders stay copied | GM-07 | |
| All of the above with AI off and no model | GM-07 | R-27 |
| Retry after `gmail-move-label-dropped` APPENDs only the messages the stand-in lacks; its log shows none sent twice | GM-07 | R-152, R-153 |
| A turned-away message shows in a turned-away count; the rest of its folder is copied | GM-07 | R-152, R-154 |
| Unit: the shipped list's write flag sends Fastmail, Zoho, and Mailfence to the IMAP copy, and Proton and Tuta to the saved file | GM-07 | R-108, R-155 |
