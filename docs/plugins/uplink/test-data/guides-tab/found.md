# Guides tab: found guides on their services

Part of [D22](data.md). Starts from `gmail-guides-tab-ready`, then `gmail-guides-run-done` unless a row says otherwise. Rule IDs are in [rules.md](rules.md).

## Checks

What a passing run shows. Wording, dates, and currency format are not asserted.

| Check | Stories | Rules |
| --- | --- | --- |
| Each tab from step 7 shows its `DLPH-FOUND-` markers and the mark "Found by the assistant on <date>. Not checked yet." | GM-38, GM-16 | R-15 |
| Its two `DLPH-SOURCE-2xx` addresses and the checked date sit under the last section | GM-38 | R-15 |
| City Permits' Other emails has no Ours switch, since we have no guide there | GM-38 | |
| No status changes; each row's suggested task and first tab stay; the added task is never suggested | GM-38, GM-34 | |
| From `gmail-guides-run-done`: Mark checked changes the mark and the guide leaves Review | GM-38, GM-40 | |
| Edit and Save on Greenleaf's Other emails makes it the user's own guide, with its sources, and the found copy goes; Cancel changes nothing (D-GM-078) | GM-38, GM-31 | R-04 |
| Discard asks first; Keep leaves it; Discard removes it and the tab shows its gap again | GM-38 | |
| Markdown and CSV exports hold every kept found marker and its sources, marked as from the assistant; no unsubscribe value, key, or flag text | GM-38, GM-27 | R-04, R-07 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `bulk-found-with-mine` | Write an own guide on Greenleaf's Other emails | Mine first; switch shows Mine, Ours, Found where each exists | GM-38, GM-31 | R-15 | typed at `gmail-guides-run-done`, on Greenleaf's Other emails tab |
| `bulk-update-brings-ours` | Plugin update to v2 covering City Permits' Other emails, checked before the run; variant: after | Found kept, "updated" note; opens Found; variant opens Ours | GM-38, GM-31, GM-16 | R-14 | stored in `gmail-guides-run-done`, then update the plugin to the variant |
