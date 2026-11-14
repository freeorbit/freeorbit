# App test data: backup

Flows: Back up and restore
Covers: APP-21, high risk.
It relies on the `backup-file` classes in [formats.md](formats.md#input-classes). Shared rules used: R-APP-02, R-APP-37, R-APP-40, R-APP-41, R-APP-42.

## Datasets

### DS-APP-9. Backups

Covers: APP-21
Starts from: `app-empty`, `app-medium`, `app-backup-made`

| | |
| --- | --- |
| Seed and size | `1114`; medium, and large for timing |
| Stand-ins | The keychain stand-in with two keys; a Claude spend record of 3 months |
| Markers | Passphrase `APPCANARY-pass-0201`; keys `APPCANARY-key-0001`, `-0002` |

## Journey states

| State | What is already done |
| --- | --- |
| `app-backup-made` | `app-medium`, backed up with DS-APP-9's passphrase |

## Checks

| ID | Check | Setup | Stories | Rules | Level | By |
| --- | --- | --- | --- | --- | --- | --- |
| C-APP-91 | Restored on a fresh install, each journey is at the same phase and item, and the settings are back | `app-empty`, `app-backup-made` | APP-21 | | core+harm | |
| C-APP-92 | After restore, each key is listed by name to reconnect, none restored; the spend record is back | `app-backup-made` | APP-21 | R-APP-37 | core+harm | |
| C-APP-93 | Restore is offered after the promise and in Settings; with data here it asks to confirm the replace | | APP-21 | | likely | |
| C-APP-94 | Restore pauses jobs, unpacks, restarts, then offers resume | | APP-21 | | likely | |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `backup-passphrase` | Under 12 | empty; 11 characters | Refused, with why | APP-21 | |
| `backup-passphrase` | 12 as typed | 12 letters; 11 and a trailing space; a leading tab and 11 | Accepted, nothing trimmed | APP-21 | |
| `backup-passphrase` | Entries differ | one character apart | Refused, says they differ | APP-21 | |
| `backup-passphrase` | Several code points | `e` + U+0301 six times; 12 family emoji; NFC against NFD | As G-APP-34 settles | APP-21 | |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| bk-01 | Restore over data here; kill during unpack, at first and last file | As G-APP-35 settles; never a mix of the two | APP-21 | R-APP-42 | stored in `app-backup-made`, restore |

## Gaps

| ID | Kind | Category | Question | Stories |
| --- | --- | --- | --- | --- |
| G-APP-34 | gap | Input shape | Does e plus a combining mark count as one character or two, and an emoji of several code points? Do NFC and NFD of the same text match? | APP-21 |
| G-APP-35 | gap | State | If the app quits during a restore that replaces data, which data opens next? | APP-21 |
| G-APP-36 | gap | State | Does a restore bring back the old data folder location, or keep the current one? | APP-18, APP-21 |
