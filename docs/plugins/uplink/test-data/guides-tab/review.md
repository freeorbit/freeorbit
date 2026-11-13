# Guides tab: Review

Part of [D22](data.md). Starts from `gmail-guides-review-two-runs` unless a row says otherwise. Rule IDs are in [rules.md](rules.md).

## Checks

What a passing run shows. Wording, dates, and currency format are not asserted.

| Check | Stories | Rules |
| --- | --- | --- |
| Two groups, the 2026-11-14 run first, each with date and spend | GM-40 | R-14 |
| Rows show service, task, step and source counts; only the manifest's warning row warns | GM-40 | |
| Opening a row shows the guide and sources without opening the checklist | GM-40 | |
| Bulk Discard on the 2026-11-14 run asks and says 2; Keep removes nothing; Discard removes both and row B returns to Find new | GM-40 | |
| Bulk Mark checked marks the ticked rows and they leave | GM-40 | |
| Edit on three: Save and next saves the first as the user's own and opens the second; Skip opens the third; Back opens the second; Stop editing returns, second and third unchecked | GM-40 | |
| An empty Review says there is nothing to check | GM-40 | |
