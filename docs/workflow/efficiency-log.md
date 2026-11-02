# Efficiency log

Real wasted effort and the change it led to, oldest row first. The hypothesis and its test are in [efficiency.md](efficiency.md).

Add a row when something wasted real effort. No waste, no row. Ken or the model can add one at any time. Read this file at the check, not at every task.

Held? is `Not yet tested`, `Yes`, `No`, or `Dropped`. A `No` row names the row that replaced its change.

When this file passes about 50 rows, the check moves rows marked `Yes` or `Dropped` to `efficiency-log-archive.md`, oldest first. A row whose change is still in use keeps its lesson in the rule or doc that holds that change.

| Date | Area | What happened | Who corrected | Change | Held? |
| --- | --- | --- | --- | --- | --- |
| 2026-11-01 | Process | Reviews were deferred because the two blind passes on Opus used most of a review's tokens. Measuring past runs showed this. | Ken raised it, the model measured it | Deep and light runs | Yes for cost: about 75% less by estimate on a similar size. Unproven for quality until the next deep run |
| 2026-11-01 | Ways of working | The OpenCode route was built, then removed the same day. | Ken | Test the riskiest assumption on a small sample before building around it | No: chunk 20f repeated it. Replaced by the 2026-11-02 row |
| 2026-11-01 | Thinking | The replay changed the model and the reading method together, so its result could not say which caused the misses. | Model | Change one thing per test | Not yet tested |
| 2026-11-01 | Thinking | A GLM pass was estimated at $0.72 and took about $2.70, and the model proposed another run with the 5-hour window at 95%. | Ken | Label estimates, and check the limit before a run that spends it | Yes |
| 2026-11-01 | Ways of working | A question call failed because the rules asked for 5–6 questions and the tool takes 4. | Model | The batch size now gives way to the tool's limit | Yes |
| 2026-11-01 | Process | Every review pass could read all 63 KB of `decisions.md`, and the test-data designer read all of `test-data-process.md` for guardrails its own prompt repeats. | Model | The reviewer searches decisions, and the designer no longer reads the process file | Yes for the reviewer. The designer has not run since |
| 2026-11-01 | Test cases | The app checks ran the whole workspace after any code change. | Model | Run what covers the change while working, and all checks before handing back | Yes |
| 2026-11-02 | Test cases | Chunk 20f passed against a stand-in that accepted what the app sent, so a real service failed on its first question. Ken found it. | Ken | Before building on an outside service, make one real call. A chunk start now says so, and failures say why | Not yet tested |
| 2026-11-02 | Test cases | Testing the cloud flow took four runs, because the app test tool could not click a list option or take a spaced script in `run`. | Model | `click` finds list options, and the skill says to quote a script | Not yet tested |
| 2026-11-02 | Process | A one-off ledger edit matched `## Fixed` inside `### Fixed`, so 22 findings' details went into the summary and their rows were lost. Nothing noticed until a new check was tried. | Model | `ledger.py` is the only way to change the ledger, and its check runs after each change | Not yet tested |
| 2026-11-02 | Process | Check commands and ledger edits were written by hand about 45 and 42 times in one session. | Ken | Script what repeats, on the third time | Not yet tested |
