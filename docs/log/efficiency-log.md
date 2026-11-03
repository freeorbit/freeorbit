# Efficiency log

Real wasted effort and the change it led to, oldest row first. The hypothesis and its test are in [efficiency.md](../workflow/efficiency.md).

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
| 2026-11-02 | Process | A one-off ledger edit matched `## Fixed` inside `### Fixed`, so 22 findings' details went into the summary and their rows were lost. Nothing noticed until a new check was tried. | Model | `ledger.py` is the only way to change the ledger, and its check runs after each change | Partly: the 2026-11-03 migration repeated the slip, and the check caught it at once |
| 2026-11-02 | Process | Check commands and ledger edits were written by hand about 45 and 42 times in one session. | Ken | Script what repeats, on the third time | Not yet tested |
| 2026-11-03 | Process | Every reviewer pass read the ledger Summary, 23 KB, and 17 KB of it was closed rows. The logs sat beside the rules, and status took several reads of the logs to find. | Ken raised it, the model measured it | Closed rows live in the closed file, so the Summary is 5.7 KB, about 4,300 fewer tokens a pass. The logs are in `docs/log/`, AGENTS.md says to grep a log and never read it whole, and `pnpm doc:facts` prints status and growth | Not yet tested for the reviewer. A status-and-lookup task, run twice per setup in fresh sessions, showed no token change and answered correctly each time. Old: 10 and 10 turns, $0.53 and $0.35. New: 6 and 11 turns, $0.56 and $0.39. Run-to-run spread is larger than any effect |
| 2026-11-03 | Process | A one-off script that moved the closed rows matched `## Open` inside `### Open`. It was the same slip as the 2026-11-02 row. `ledger.py check` caught it, and the files were restored from git. | Model | A script that cuts a doc matches a heading as a whole line. This is now in writing-docs.md | Not yet tested |
| 2026-11-03 | Research | Ownstead was recorded as the app name after one standard web search found nothing. Ken's own search found two software products using it, and deeper searches showed the rest of that shortlist was taken too. | Ken | A name check runs one extended search per name, never one search for several names joined with OR, plus DNS on five domains, `whois`, and GitHub, and Ken searches the finalist himself before it is recorded. The method is in [naming.md](../research/naming.md#how-a-name-is-checked). | Not yet tested |
