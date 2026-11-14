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

*Calendars.*

GM-09, low risk. D32 from `gmail-move-mail-copied`, unless a row says otherwise.

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-108 | 2 calendars show before the copy; `typical` shows 4: own, shared, subscribed, and birthdays; `gmail-move-ines` 0, with no Calendar folder | GM-09 | R-118 | |
| C-109 | With one calendar excluded, the file holds only the other's events, at the manifest's count<br>• Recurring, all-day, and VTIMEZONE events parse back unchanged<br>• So do those in Sydney's DST change hours | GM-09 | R-51, R-120 | |
| C-110 | With `ro`, a calendar fails and says so; retry succeeds once the folder is writable | GM-09 | | |
| C-111 | The help says how calendars reach the new account, and that I can skip them | GM-09 | | walk |
