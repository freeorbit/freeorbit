# Downlink test data: records

Flows: Records
Covers: DR-16, DR-17

Both are high risk (privacy, irreversible). One-input cases are input classes; three edge-case fixtures remain. Every dataset runs with AI off and no model (R-DR-29).

| File | Holds |
| --- | --- |
| [data.md](data.md) | DS-DR-30 and DS-DR-31; records' own journey states |
| [checks.md](checks.md) | Exporting my requests: checks, `records-export-path` classes, and one fixture; removing a company or a request: checks, classes, and two fixtures |

## Rules

The core rules apply, chiefly R-DR-08, R-DR-35, R-DR-38 to R-DR-40, R-DR-55, and R-DR-56. Records' own rules are below.


| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-DR-79 | Never sent or stored | The export reaches only the path the fake save dialog returns; the canary scan finds export text nowhere else, temp files included | DR-16 | 2026-11-14 |
| R-DR-80 | Input shape | Export fixtures are read back with an RFC 4180 parser and compared field by field with the manifest | DR-16 | 2026-11-14 |
| R-DR-81 | State | Remove fixtures run on the medium profile and assert that every canary of what was not removed is still there | DR-17 | 2026-11-14 |
| R-DR-138 | Stand-ins | The fake save dialog returns one of four, and records which:<br>• A path in the test's temp folder, or a cancel<br>• A read-only folder, or a volume that fills after 1 KB | DR-16 | 2026-11-14 |

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-104 or D-DR-051 to D-DR-054).
