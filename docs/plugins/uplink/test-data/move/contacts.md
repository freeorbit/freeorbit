# Move: contacts

GM-08, low risk. D32 from `gmail-move-mail-copied`, unless a row says otherwise.

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| 60 contacts show before the copy | GM-08 | R-118 |
| The written vCard parses to 60 cards with the 7 persona names intact, and keeps every email and the preferred mark | GM-08 | R-50, R-120 |
| With `ro`, the copy fails and says so; after the folder is writable again, retry succeeds | GM-08 | |
| A file already written before a failed retry is neither removed nor emptied | GM-08 | R-122 |
| Skipping contacts lets Move and the journey go on (`gmail-move-skipped-both`) | GM-08 | |
| `gmail-move-ines` shows 0 contacts | GM-08 | |
| In `gmail-move-imap-ready` and `gmail-move-imap-copied`, the step says contacts need a Takeout archive and can be skipped | GM-08, GM-26 | |
| `gmail-move-file-contacts-saved` shows the save folder whole and 60.<br>• The file parses to 60 cards, and no stand-in starts<br>• Save again asks for the path again; the same path replaces the file | GM-08 | R-120, R-122 |
| The archive is unchanged | GM-08 | R-119 |
| No log holds the contact-name canary | GM-08 | R-21 |
| The help says how contacts reach the new account, and that I can skip them | GM-08 | |
| All of the above with AI off and no model | GM-08 | R-27 |
