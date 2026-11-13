# Move: calendars

GM-09, low risk. D32 from `gmail-move-mail-copied`, unless a row says otherwise.

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| 2 calendars show before the copy; `typical` shows 4: own, shared, subscribed, and birthdays | GM-09 | R-118 |
| With one calendar excluded, the iCalendar file holds only the other's events, as many as the manifest says | GM-09 | R-120 |
| Recurring, all-day, and VTIMEZONE events, and those in Sydney's DST change hours, parse back unchanged | GM-09 | R-51, R-120 |
| With `ro`, a calendar fails and says so; retry succeeds once the folder is writable | GM-09 | |
| Skipping calendars lets the journey go on | GM-09 | |
| `gmail-move-ines` shows 0 calendars, since the archive has no Calendar folder | GM-09 | |
| In `gmail-move-imap-copied`, the step says calendars need a Takeout archive and can be skipped | GM-09, GM-26 | |
| The archive is unchanged after the copy and the retry | GM-09 | R-119 |
| The help says how calendars reach the new account, and that I can skip them | GM-09 | |
| All of the above with AI off and no model | GM-09 | R-27 |
