# Move: checking the move

GM-10, low risk. D32 from `gmail-move-all-copied`, unless a row says otherwise. The file path is in [file.md](file.md).

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-112 | Mail, contacts, and calendars each show Gmail and new counts, both the manifest's<br>• Excluded folders and calendars are counted on neither side<br>• In `gmail-move-skipped-both`, only mail is counted | GM-10 | R-117, R-118 | |
| C-113 | `gmail-move-counts-off` says plainly that mail differs by one.<br>• Retrying from there ends with equal counts and no message doubled<br>• Acknowledging the difference continues to Forwarding | GM-10 | R-116, R-121 | |
| C-114 | After `gmail-move-label-dropped` with no retry, the check shows that folder's messages missing | GM-10 | R-118 | |
| C-115 | In `gmail-move-imap-copied`, mail is counted against D28's folders | GM-10, GM-26 | R-97 | |
| C-116 | The help says what is counted on each side and why the counts can differ | GM-10 | | walk |
