# Move: checking the move

GM-10, low risk. D32 from `gmail-move-all-copied`, unless a row says otherwise. The file path is in [file.md](file.md).

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| Mail, contacts, and calendars each show a Gmail count and a new count, both equal to the manifest | GM-10 | R-118 |
| Excluded folders and calendars are counted on neither side | GM-10 | R-117 |
| In `gmail-move-skipped-both`, only mail is counted | GM-10 | |
| `gmail-move-counts-off` says plainly that mail differs by one | GM-10 | R-116 |
| Retrying from there ends with equal counts and no message doubled | GM-10 | R-121 |
| Acknowledging the difference continues to Forwarding | GM-10 | |
| After `gmail-move-label-dropped` with no retry, the check shows that folder's messages missing | GM-10 | R-118 |
| In `gmail-move-imap-copied`, mail is counted against D28's folders | GM-10, GM-26 | R-97 |
| The check changes neither the archive nor the stand-in | GM-10 | R-119 |
| The help says what is counted on each side and why the counts can differ | GM-10 | |
| All of the above with AI off and no model | GM-10 | R-27 |
