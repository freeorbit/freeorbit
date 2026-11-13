# Downlink test data

Written blind from the overview, stories, flows, and the rules in [core.md](core.md) and [formats.md](formats.md). Redrawn in chunk 38f as one folder per flow area, on top of [shared/](shared/README.md). Process: [test-data-process.md](../../../workflow/test-data-process.md).

Updated: 2026-11-14

Status: drawn fresh in 38f; D17 to D34 are built, and 38f2 retired the old D1 to D16.

## Areas

Each folder holds one flow area's rules, datasets, states, topic files with checks and edge cases, and gaps. The rules every area shares are in [core.md](core.md) and [formats.md](formats.md), and the shared spec in [shared/](shared/README.md).

<!-- areas -->
| File | Flows | Datasets | Stories |
| --- | --- | --- | --- |
| [core.md](core.md) | Every area | none | none |
| [formats.md](formats.md) | Every area | none | none |
| [ask/](ask/README.md) | Ask | D23, D24 | DR-02, DR-06, DR-07, DR-08, DR-10 |
| [follow-up/](follow-up/README.md) | Follow up | D28, D29 | DR-02, DR-07, DR-12, DR-13, DR-14, DR-15 |
| [hand-over/](hand-over/README.md) | Hand-over from Uplink | D22 | APP-37, DR-03, DR-04, DR-05, DR-17, GM-33 |
| [optional-ai/](optional-ai/README.md) | Optional AI | D32, D33, D34 | DR-07, DR-18, DR-19, DR-20 |
| [overview/](overview/README.md) | Overview | D17, D18 | DR-01, DR-02, DR-03, DR-15 |
| [prepare/](prepare/README.md) | Prepare | D19, D20, D21 | DR-02, DR-03, DR-04, DR-05, DR-07, DR-08, DR-13, DR-17 |
| [records/](records/README.md) | Records | D30, D31 | DR-01, DR-02, DR-05, DR-10, DR-15, DR-16, DR-17 |
| [shared/](shared/README.md) | none of its own; every flow area starts from it | none | DR-01, DR-02, DR-03, DR-04, DR-05, DR-06, DR-07, DR-08, DR-09, DR-10, DR-11, DR-12, DR-13, DR-14, DR-15, DR-16, DR-17, DR-18, DR-19, DR-20 |
| [wait/](wait/README.md) | Wait | D25, D26, D27 | DR-09, DR-10, DR-11 |
<!-- /areas -->

## Refresh history

Newest first. One line per refresh: the day, what changed, and the stories it was for.

- **2026-11-14.** Fixture prune to kit v0.58's input classes and budget: all seven flow areas go from 112 fixture rows to 30, with one merged Input classes section in formats.md (D-DR-051 to D-DR-055), for DR-02 to DR-20.
- **2026-11-14.** Chunk 38f2: eight states the frames draw (D-DR-049), and plain details in states frames open on (D-DR-050), for DR-02, DR-07, DR-09, DR-10, DR-14, DR-15, DR-18 to DR-20.
- **2026-11-14.** Chunk 38f: rules redrawn as tables, R-01 to R-58 (D-DR-038), and the spec drawn fresh as `shared/` and seven flow folders, D17 to D34, for DR-01 to DR-20.
- **2026-11-05 to 2026-11-06.** Changed with chunks 27 to 30 and 26, and the second E2E run's findings (E2E-003 to E2E-021). The changes are in the git history of the old `test-data.md`.
- **2026-11-04.** The first draft.
