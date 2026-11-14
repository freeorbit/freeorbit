# Downlink test data: records, datasets

### DS-DR-30. Export

Covers: DR-16
Starts from: `downlink-gb-closed-set`, `downlink-rec-long-letters`, `downlink-ch-hand-kept`, `downlink-large-mix`

| Field | Value |
| --- | --- |
| Seed | `4417`, small profile; large for size |
| Data | Every kept field across the closed set (R-DR-55); 36,000 characters of letters on one request; names and notes from `sh-names`, formula starts included |
| Stand-ins | The fake save dialog, per R-DR-138 |
| Markers | `DLCANARY-D30-1` and up, in notes and letter edits |
| Checked in | [export.md](checks.md); `export-csv` classes in [formats.md](../formats.md) |

A passing run reads the file back equal to the manifest, with nothing written anywhere else.

### DS-DR-31. Remove

Covers: DR-17
Starts from: `downlink-rec-remove-canaries`, `downlink-gb-closed-set`, `downlink-gb-in-flight`

| Field | Value |
| --- | --- |
| Seed | `4417`, medium profile |
| Data | Quillon Bank with two requests, a canary in each removable field |
| Markers | `DLCANARY-D31-1` to `-12`, listed by field in the manifest |
| Checked in | [remove.md](checks.md) |

A passing run shows exactly what was named going, and everything else unchanged.

## Journey states

On today `2026-05-14`, `Europe/Berlin`.

| State | What is already done |
| --- | --- |
| `downlink-rec-long-letters` | From `downlink-gb-in-flight`: Bright Kettle's letter as sent is 20,000 characters, and two reminders of 8,000 each were sent, 36,000 in all |
| `downlink-rec-remove-canaries` | From `downlink-medium-mix`: Quillon Bank holds an access answered in part and an erasure sent.<br>• a canary sits in its details and its reference<br>• and in each letter as sent, each note, and each date note |
