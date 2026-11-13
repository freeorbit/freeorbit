# Downlink test data: wait, rules

The core rules apply, chiefly R-03, R-08, R-21, R-25, R-36, R-37, and R-46 to R-48. Wait's own rules are below.

## Rules

| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-72 | Time | Late fixtures sit on the due date and on the day after; a request is late only from the day after its due date | DR-01, DR-09 | 2026-11-14 |
| R-73 | Time | Pause fixtures record in the manifest the due date after proof: a whole new period from the proof date, by the shipped row, with any earlier extension dropped | DR-11 | 2026-11-14 |
| R-74 | Evidence and citations | Each event in a history fixture has its own date and a note canary numbered in date order, so order and undo are read from the canaries | DR-10 | 2026-11-14 |
| R-75 | Never sent or stored | No Wait screen has a file input; after each proof fixture the canary scan finds no file and no ID-like value in plugin storage | DR-11 | 2026-11-14 |
| R-89 | State | Undo goes back one change only. A second undo in a row is not offered until a new change is recorded | DR-10 | 2026-11-14 |
| R-102 | State | Pause fixtures record in the manifest the status before the ID ask, and assert the request returns to it after proof | DR-11 | 2026-11-14 |
