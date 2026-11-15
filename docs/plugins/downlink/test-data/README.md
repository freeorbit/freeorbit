# Downlink test data

Written blind from the overview, stories, flows, and the rules in [core.md](core.md) and [formats.md](formats.md). Redrawn in chunk 38f as one folder per flow area, on top of [shared/](shared/README.md). Process: [test-data-process.md](../../../workflow/test-data-process.md).

Updated: 2026-11-16

Status: drawn fresh in 38f; DS-DR-17 to DS-DR-34 are built, and 38f2 retired the old DS-DR-1 to DS-DR-16.

## Areas

Each folder holds one flow area's rules, datasets, states, topic files with input classes and edge cases, and gaps. The rules every area shares are in [core.md](core.md) and [formats.md](formats.md), and the shared spec in [shared/](shared/README.md).

<!-- areas -->
| File | Flows | Datasets | Stories |
| --- | --- | --- | --- |
| [core.md](core.md) | Every area | none | none |
| [formats.md](formats.md) | Every area | none | none |
| [ask.md](ask.md) | Ask | DS-DR-23, DS-DR-24 | DR-02, DR-06, DR-07, DR-08, DR-10 |
| [follow-up.md](follow-up.md) | Follow up | DS-DR-28, DS-DR-29 | DR-02, DR-12, DR-13, DR-14, DR-15 |
| [hand-over.md](hand-over.md) | Hand-over from Uplink | DS-DR-22 | APP-37, DR-05, DR-17, GM-33 |
| [optional-ai/](optional-ai/README.md) | Optional AI | DS-DR-32, DS-DR-33, DS-DR-34 | DR-18, DR-19, DR-20 |
| [overview.md](overview.md) | Overview | DS-DR-17, DS-DR-18 | DR-01, DR-02 |
| [prepare.md](prepare.md) | Prepare | DS-DR-19, DS-DR-20, DS-DR-21 | DR-02, DR-03, DR-04, DR-07, DR-08, DR-17 |
| [records.md](records.md) | Records | DS-DR-30, DS-DR-31 | DR-10, DR-16, DR-17 |
| [shared/](shared/README.md) | none of its own; every flow area starts from it | none | DR-01, DR-02, DR-03, DR-04, DR-05, DR-06, DR-07, DR-08, DR-09, DR-10, DR-11, DR-12, DR-13, DR-14, DR-15, DR-16, DR-17, DR-18, DR-19, DR-20 |
| [wait/](wait/README.md) | Wait | DS-DR-25, DS-DR-26, DS-DR-27 | DR-09, DR-10, DR-11 |
<!-- /areas -->

## Proof

Acceptance lines no test can prove, as [test-data-formats.md](../../../workflow/test-data-formats.md#acceptance-lines-and-what-proves-them) says. `walk` is a walk through the app by hand, on the sign-off page of the next chunk that names the story.

| Line | By |
| --- | --- |
| DR-01.7 | walk |
| DR-02.5 | walked 38h2 |
| DR-02.6 | walked 38h2 |
| DR-03.9 | walk |
| DR-04.5 | walk |
| DR-07.6 | walked 38h2 |
| DR-07.7 | walked 38h2 |
| DR-07.10 | walked 38h2 |
| DR-07.12 | walked 38h2 |
| DR-08.7 | walk |
| DR-09.6 | walk |
| DR-11.6 | walk |
| DR-12.5 | walk |
| DR-13.6 | walk |
| DR-15.5 | walk |
| DR-18.6 | walked 38h3 |

## Refresh history

Newest first. One line per refresh: the day, what changed, and the stories it was for.

- **2026-11-14.** Fixture prune to kit v0.58's input classes and budget: all seven flow areas go from 112 fixture rows to 30, with one merged Input classes section in formats.md (D-DR-051 to D-DR-055), for DR-02 to DR-20.
- **2026-11-14.** Chunk 38f2: eight states the frames draw (D-DR-049), and plain details in states frames open on (D-DR-050), for DR-02, DR-07, DR-09, DR-10, DR-14, DR-15, DR-18 to DR-20.
- **2026-11-14.** Chunk 38f: rules redrawn as tables, R-DR-01 to R-DR-58 (D-DR-038), and the spec drawn fresh as `shared/` and seven flow folders, DS-DR-17 to DS-DR-34, for DR-01 to DR-20.
- **2026-11-05 to 2026-11-06.** Changed with chunks 27 to 30 and 26, and the second E2E run's findings (E2E-003 to E2E-021). The changes are in the git history of the old `test-data.md`.
- **2026-11-04.** The first draft.
