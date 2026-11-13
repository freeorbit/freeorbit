# Guides tab: picking

GM-36 is high risk (money). Starts from `gmail-gtab-first`.

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| Rows follow the checklist's order, including a reorder; each shows name, category, why listed, and estimate | GM-36 | |
| Rows are grouped by category; a row, a category, or all can be ticked; done, skipped, and delete-instead rows start unticked and say why | GM-36 | |
| The first open ticks down the order by the `run-cap` classes; changed ticks survive a restart until a run uses them | GM-36 | R-72, R-82 |
| Tasks follow the category; Newsletters are not listed except for an added task; Delete account can be added on a row | GM-36 | |
| S2's Change email, which is mine, is not listed for that task | GM-36 | |
| The footer gives the ticked count, the total, and the cap, and says the total is an estimate | GM-36 | R-80 |
| Search by name, by the `service-search` classes, and the category filter narrow the list | GM-36 | R-71 |
| In `gmail-gtab-typical`, Tick all ticks about 150 rows, and the total is their sum | GM-36 | R-80, R-88 |
| The Claude stub logs nothing before Fetch | GM-36 | R-32 |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `run-cap` | Total at the cap | Ticked total equal to the cap | The last one stays ticked | GM-36 | R-82 |
| `run-cap` | One cent over | The next service passes the cap by 1 cent; cheaper ones follow | Ticking stops there; no later service is ticked | GM-36 | R-82 |
| `run-cap` | Nothing fits | The first service alone is over the cap; the last cap used was $0.00 | Nothing ticked | GM-36 | R-82 |
| `run-cap` | Typed at the field's edges | The largest cap the field takes, and one past it; 0.001 | The largest is taken as typed; past it and below a cent: G-01 | GM-37 | R-82 |
| `service-search` | Blanks at the edges, every script | A name in each persona script, with leading and trailing blanks | Trimmed; the matching row shows | GM-36 | R-71 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `tick-reordered` | The checklist was reordered before the first open | Ticks follow that order | GM-36 | | typed at `gmail-gtab-first`, open Find new |
