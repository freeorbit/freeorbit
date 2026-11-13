# Guides tab: Add to shipped catalog

Part of [D22](data.md). Starts from `gmail-guides-dev-build` unless a row says otherwise. Rule IDs are in [rules.md](rules.md).

## Checks

What a passing run shows. Wording, dates, and currency format are not asserted.

| Check | Stories | Rules |
| --- | --- | --- |
| The preview shows City Permits' new file beside the one it replaces | GM-41 | |
| Confirming writes into the temporary copy only; its git shows a change and no commit; the working repo is untouched | GM-41 | R-17 |
| The file holds the name, domains, Government, the tasks, the 2xx sources, and 2026-11-13; no address, canary, key, own-guide, proposal, chat, or flag marker, unsubscribe value, count, mail date, or kind | GM-41 | R-04, R-07, R-18 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `bulk-ship-still-matches` | Checked guide equal to v1's Change email, new sources and date | File differs only in date and sources; no "updated" note after | GM-41, GM-31 | R-17 | stored in `gmail-guides-dev-build`, Add to shipped catalog on that guide |
| `bulk-ship-new-file` | Row B, which has no file | Preview beside nothing; new file in the temp copy | GM-41 | R-17, R-18 | stored in `gmail-guides-dev-build`, on row B's checked guide |
| `bulk-ship-everyday-build` | Everyday build (unit) | No Add control or text anywhere | GM-41 | — | unit |
| `bulk-ship-delete-account` | City Permits with a checked found Delete account guide | Delete account left out of the file; preview says it stays local. Added by the main session from D-GM-078; the next refresh confirms it | GM-41, GM-16 | R-17 | stored in `gmail-guides-dev-build`, on City Permits' checked Delete account guide |
