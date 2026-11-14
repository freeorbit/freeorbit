# Move: contacts

GM-08, low risk. D32 from `gmail-move-mail-copied`, unless a row says otherwise.

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-117 | 60 contacts show before the copy; `gmail-move-ines` shows 0 | GM-08 | R-118 | |
| C-118 | The written vCard parses to 60 cards with the 7 persona names intact, and keeps every email and the preferred mark | GM-08 | R-50, R-120 | |
| C-119 | With `ro`, the copy fails and says so; once writable again, retry succeeds<br>• A file already written before a failed retry is neither removed nor emptied | GM-08 | R-122 | |
| C-120 | Skipping contacts, or calendars, or both (`gmail-move-skipped-both`), lets Move and the journey go on | GM-08, GM-09 | | |
| C-121 | `gmail-move-file-contacts-saved` shows the save folder whole and 60.<br>• The file parses to 60 cards, and no stand-in starts<br>• Save again asks for the path again; the same path replaces the file | GM-08 | R-120, R-122 | |
| C-122 | No log holds the contact-name canary | GM-08 | R-21 | |
| C-123 | The help says how contacts reach the new account, and that I can skip them | GM-08 | | walk |
