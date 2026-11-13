# Guides tab: the run and its errors

Part of [D22](data.md). Starts from `gmail-guides-tab-ready` unless a row says otherwise. Rule IDs are in [rules.md](rules.md).

## Checks

What a passing run shows. Wording, dates, and currency format are not asserted.

| Check | Stories | Rules |
| --- | --- | --- |
| Each service shows waiting, searching, done, left out, or failed, as the stub scripts it; spend shows beside the cap | GM-37 | |
| After step 6 the run went on, and the status bar showed it | GM-37 | |
| Summary: found count matches the manifest, Lumen Ferry left out with a reason, spend shown | GM-37 | |
| Lumen Ferry stays in Find new, unticked, with no second request. City Permits and Greenleaf leave Find new for Other emails | GM-37 | |
| Review lists each found guide under one run, dated 2026-11-13, with its spend | GM-40 | R-14 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `bulk-claude-refuses` | Wrong key `…-302`; variant: no credit. Error text holds the key | Run stops; message shown without the key; no later request | GM-37 | R-02, R-04 | stored in `gmail-guides-tab-ready`, with this stub error, then Fetch |
| `bulk-service-failed` | One timeout, one overload | Each fails with reason, stays in Find new; run goes on; no retry | GM-37 | — | stored in `gmail-guides-tab-ready`, with these stub errors, then Fetch |
