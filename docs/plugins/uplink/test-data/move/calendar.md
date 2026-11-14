# Move: calendars

GM-09, low risk. D32 from `gmail-move-mail-copied`, unless a row says otherwise.

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-108 | 2 calendars show before the copy; `typical` shows 4: own, shared, subscribed, and birthdays; `gmail-move-ines` 0, with no Calendar folder | GM-09 | R-118 | |
| C-109 | With one calendar excluded, the file holds only the other's events, at the manifest's count<br>• Recurring, all-day, and VTIMEZONE events parse back unchanged<br>• So do those in Sydney's DST change hours | GM-09 | R-51, R-120 | |
| C-110 | With `ro`, a calendar fails and says so; retry succeeds once the folder is writable | GM-09 | | |
| C-111 | The help says how calendars reach the new account, and that I can skip them | GM-09 | | walk |
