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

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `backup-passphrase` | Under 12 | empty; 11 characters | Refused, with why | APP-21 | |
| `backup-passphrase` | 12 as typed | 12 letters; 11 and a trailing space; a leading tab and 11 | Accepted, nothing trimmed | APP-21 | |
| `backup-passphrase` | Entries differ | one character apart | Refused, says they differ | APP-21 | |
| `backup-passphrase` | Several code points | `e` + U+0301 six times; 12 family emoji; NFC against NFD | NFC first, then code points: e + U+0301 is one; NFC and NFD match (D-APP-064) | APP-21 | |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| bk-01 | Restore over data here; kill during unpack, at first and last file | The old data whole; the partial unpack removed (D-APP-065); never a mix of the two | APP-21 | R-APP-42 | stored in `app-backup-made`, restore |

## Gaps

None.
