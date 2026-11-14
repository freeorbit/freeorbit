# App test data: backup: checks, input classes, and edge cases

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-91 | Restored on `app-empty`, each journey is at the same phase and item, and the settings are back | APP-21 | | |
| C-92 | After restore, each key is listed by name to reconnect, none restored; the spend record is back | APP-21 | R-37 | |
| C-93 | Restore is offered after the promise and in Settings; with data here it asks to confirm the replace | APP-21 | | |
| C-94 | Restore pauses jobs, unpacks, restarts, then offers resume | APP-21 | | |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `backup-passphrase` | Under 12 | empty; 11 characters | Refused, with why | APP-21 | |
| `backup-passphrase` | 12 as typed | 12 letters; 11 and a trailing space; a leading tab and 11 | Accepted, nothing trimmed | APP-21 | |
| `backup-passphrase` | Entries differ | one character apart | Refused, says they differ | APP-21 | |
| `backup-passphrase` | Several code points | `e` + U+0301 six times; 12 family emoji; NFC against NFD | As G-34 settles | APP-21 | |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| bk-01 | Restore over data here; kill during unpack, at first and last file | As G-35 settles; never a mix of the two | APP-21 | R-42 | stored in `app-backup-made`, restore |
