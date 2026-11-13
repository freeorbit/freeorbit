# Guides tab: picking

GM-36 is high risk (money). Starts from `gmail-gtab-first`.

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| Rows follow the checklist's order, including a reorder; each shows name, category, why listed, and estimate | GM-36 | |
| Rows are grouped by category; a row, a category, or all can be ticked; done, skipped, and delete-instead rows start unticked and say why | GM-36 | |
| The first open ticks down the order up to the cap; changed ticks survive a restart until a run uses them | GM-36 | R-72 |
| Tasks follow the category; Newsletters are not listed except for an added task; Delete account can be added on a row | GM-36 | |
| S2's Change email, which is mine, is not listed for that task | GM-36 | |
| The footer gives the ticked count, the total, and the cap, and says the total is an estimate | GM-36 | R-80 |
| Search by name and the category filter narrow the list | GM-36 | |
| The Claude stub logs nothing before Fetch | GM-36 | R-32 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `tick-equals-cap` | Ticked total exactly the cap | The last one stays ticked | GM-36 | R-82 | stored in `gmail-gtab-first`, open Find new |
| `tick-one-cent-over` | The next service would go 1 cent over; cheaper ones follow | Ticking stops there; no later service ticked | GM-36 | R-82 | stored in `gmail-gtab-first`, open Find new |
| `tick-first-over` | The first service alone is over the cap | Nothing ticked | GM-36 | R-82 | stored in `gmail-gtab-first`, open Find new |
| `tick-cap-zero` | The last cap used was $0.00 | Nothing ticked | GM-36 | R-82 | stored in `gmail-gtab-two-runs`, open Find new |
| `tick-reordered` | The checklist was reordered before the first open | Ticks follow that order | GM-36 | | typed at `gmail-gtab-first`, open Find new |
| `tick-name-scripts` | Searches in every persona script, with edge blanks | The matching row shows | GM-36 | R-71 | typed at `gmail-gtab-first`, search |
| `tick-typical-all` | Tick all on about 150 rows | All ticked; the total is the sum | GM-36 | R-80, R-88 | stored in `gmail-gtab-typical`, tick all |
