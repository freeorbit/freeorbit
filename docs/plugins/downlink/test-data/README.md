# Downlink test data

Written blind from the overview, stories, flows, and [the rules](core.md) on 2026-11-04. Process: [test-data-process.md](../../../workflow/test-data-process.md).

Updated: 2026-11-06

## Areas

Each area file holds its own rules, datasets, fixtures, journey states, and gaps. The rules and spec every area shares are in [core.md](core.md), and the format rules in [formats.md](formats.md). A story's files are the ones that name it, in a `Covers` line, a rule tag, or a row.

<!-- areas -->
| File | Flows | Datasets | Stories |
| --- | --- | --- | --- |
| [core.md](core.md) | Every area | none | none |
| [formats.md](formats.md) | Every area | none | none |
| [ask.md](ask.md) | Ask | D6, D7 | DR-06, DR-07, DR-08, DR-16 |
| [assistant.md](assistant.md) | Optional AI | D15, D16 | DR-18, DR-19, DR-20 |
| [follow-up.md](follow-up.md) | Follow up | D10, D11 | DR-12, DR-13, DR-14, DR-15 |
| [prepare.md](prepare.md) | Prepare, Hand-over from Uplink | D1, D2, D3, D4, D5 | APP-37, DR-01, DR-02, DR-03, DR-04, DR-05, DR-07, DR-13, DR-16, GM-33 |
| [records.md](records.md) | Records | D13, D14 | DR-04, DR-16, DR-17 |
| [wait.md](wait.md) | Overview, Wait | D8, D9, D12 | DR-01, DR-08, DR-09, DR-10, DR-11 |
<!-- /areas -->

## Refresh history

Newest first. One line per refresh: the day, what changed, and the stories it was for.

- **2026-11-05 to 2026-11-06.** Changed with chunks 27 to 30 and 26, and the second E2E run's findings (E2E-003 to E2E-021). The changes are in the git history of the old `test-data.md`.
- **2026-11-04.** The first draft.
