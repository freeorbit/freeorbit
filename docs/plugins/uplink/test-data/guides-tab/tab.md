# Guides tab: the tab and its views

Part of [D22](data.md). Starts from `gmail-guides-tab-ready` unless a row says otherwise. Rule IDs are in [rules.md](rules.md).

## Checks

What a passing run shows. Wording, dates, and currency format are not asserted.

| Check | Stories | Rules |
| --- | --- | --- |
| The tab sits between Checklist and Tell your contacts; its number equals Find new's count | GM-35 | |
| First open: Find new opens and says services with our guide have one. Check existing 0 (every D20 date is within 12 months). Review 0. Each view shows its count | GM-35, GM-39 | R-13 |
| Listing matches the manifest, by category in checklist order. Each row: name, category, reason, estimate, no `dlph-addr-` address. The added task can be ticked; City Permits also asks Delete account | GM-36 | R-04 |
| AI off hides the tab and the no-guide line only; found guides, marks, and switches stay | GM-35, GM-38 | |
| After a restart, every found guide and its mark are unchanged | GM-38 | |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `bulk-no-claude` | Claude not connected (`gmail-guides-tab-no-claude`) | Says so, Settings button, no ticks, no stub request | GM-35 | R-01 | stored in `gmail-guides-tab-no-claude`, open the Guides tab |
| `bulk-ai-off` | AI off, from `gmail-guides-run-done` | No tab or no-guide line; found guides, marks, switches stay | GM-35, GM-38, GM-39 | — | stored in `gmail-guides-run-done`, turn AI off |
| `bulk-hide-lines` | Hide the no-guide line and the help strip, restart | Both stay hidden | GM-35 | — | typed at `gmail-guides-tab-ready` |
| `bulk-add-remove-service` | Add `Ferro Lantern` by name, then remove it | Appears under Unsorted, then leaves; count follows | GM-35 | — | typed at `gmail-guides-tab-ready` |
| `bulk-open-order` | Find new empty; then Review empty too (`gmail-guides-review-two-runs`) | Opens on Review; then on Check existing | GM-35 | — | stored in `gmail-guides-review-two-runs`, untick and discard until Find new is empty |
| `bulk-search-filter` | Search `city`, `CITY`, `Cerrar`, a missing name; filter Government, then an empty category | Matching rows only; ticks unchanged | GM-36 | — | typed at `gmail-guides-tab-ready` |
