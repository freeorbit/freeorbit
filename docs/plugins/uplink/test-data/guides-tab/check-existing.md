# Guides tab: check existing and flags

Part of [D22](data.md). Starts from `gmail-guides-stale`, today 2026-11-13 unless a row says otherwise. Rule IDs are in [rules.md](rules.md).

## Checks

What a passing run shows. Wording, dates, and currency format are not asserted.

| Check | Stories | Rules |
| --- | --- | --- |
| Listed: First Harbor Bank's Change email (ours, checked 2025-11-12), its Other emails (ours, flagged), City Permits' Other emails (found, checked 2025-11-10) | GM-39 | R-13 |
| Not listed: Greenleaf's Change email (checked 2025-11-14) and row C's own guide | GM-39 | R-13 |
| The estimate says a check costs less | GM-39 | R-09 |
| Each request holds the name, seen domains, task, current sections, and old or flagged; never `DLPH-FLAG-1` or the reason's words | GM-39 | R-06, R-07 |
| Still matches: the tab keeps its sections, its date and sources change, no "updated" note, it leaves the list, and its flag clears (D-GM-079) | GM-39 | |
| Steps changed: the tab opens on Found, not checked, with the switch; Ours keeps `-v1-10` and `DLPH-SOURCE-7`; the flag clears | GM-39, GM-38 | R-15 |
| No status changes; with AI off each stale guide still shows its date | GM-39 | |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `bulk-stale-edges` | Checked 2025-11-12, -11-14, -11-13 (unit); leap-day variant | First listed, second not, same day not asserted | GM-39 | R-13, R-14 | unit |
| `bulk-flag-reason` | Flag with `DLPH-FLAG-2 \| "moved", =1+1`, then with no reason (`gmail-guides-run-done`) | Both listed; reason survives restart, reaches no stub, export, or file | GM-39, GM-27, GM-41 | R-07 | typed at `gmail-guides-run-done`, on Greenleaf's Change email tab |
| `bulk-review-beside-ours` | Run the check, open First Harbor Bank's Other emails in Review | Found beside ours, each with its sources | GM-40 | — | stored in `gmail-guides-stale`, run the check, then open Review |
