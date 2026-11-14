# Downlink test data: records, rules

The core rules apply, chiefly R-DR-08, R-DR-35, R-DR-38 to R-DR-40, R-DR-55, and R-DR-56. Records' own rules are below.

## Rules

| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-DR-79 | Never sent or stored | The export reaches only the path the fake save dialog returns; the canary scan finds export text nowhere else, temp files included | DR-16 | 2026-11-14 |
| R-DR-80 | Input shape | Export fixtures are read back with an RFC 4180 parser and compared field by field with the manifest | DR-16 | 2026-11-14 |
| R-DR-81 | State | Remove fixtures run on the medium profile and assert that every canary of what was not removed is still there | DR-17 | 2026-11-14 |
| R-DR-138 | Stand-ins | The fake save dialog returns one of four, and records which:<br>• A path in the test's temp folder, or a cancel<br>• A read-only folder, or a volume that fills after 1 KB | DR-16 | 2026-11-14 |
