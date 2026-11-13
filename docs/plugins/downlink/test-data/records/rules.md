# Downlink test data: records, rules

The core rules apply, chiefly R-08, R-35, R-38 to R-40, R-55, and R-56. None of Records' own rules is accepted yet.

## Rules

| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-79 | Never sent or stored | The export reaches only the path the fake save dialog returns; the canary scan finds export text nowhere else, temp files included | DR-16 | 2026-11-14 |
| R-80 | Input shape | Export fixtures are read back with an RFC 4180 parser and compared field by field with the manifest | DR-16 | 2026-11-14 |
| R-81 | State | Remove fixtures run on the medium profile and assert that every canary of what was not removed is still there | DR-17 | 2026-11-14 |
