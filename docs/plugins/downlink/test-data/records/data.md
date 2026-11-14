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
| Checked in | [export.md](export.md); `export-csv` classes in [formats.md](../formats.md) |

A passing run reads the file back equal to the manifest, with nothing written anywhere else.

### DS-DR-31. Remove

Covers: DR-17
Starts from: `downlink-rec-remove-canaries`, `downlink-gb-closed-set`, `downlink-gb-in-flight`

| Field | Value |
| --- | --- |
| Seed | `4417`, medium profile |
| Data | Quillon Bank with two requests, a canary in each removable field |
| Markers | `DLCANARY-D31-1` to `-12`, listed by field in the manifest |
| Checked in | [remove.md](remove.md) |

A passing run shows exactly what was named going, and everything else unchanged.
