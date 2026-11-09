<!-- From the freeorbit-workflow kit's docs/workflow/efficiency.md. Change this project's parts in place, between their wf:local lines; change the rest in the kit, then run wf docs sync. -->
# Efficiency

Efficiency that leads to our outcome is how we work. It is a hypothesis, so we test it and change it. The short rule is in [AGENTS.md](../../AGENTS.md). This file holds the test.

## Hypothesis

We may not start out efficient. If the people and the model correct each other and themselves, and weigh efficiency across the whole of the work, the work reaches its outcome with less total waste over time.

The whole of the work means our ways of working, test cases, code, process, design, user stories, and thinking. A saving in one area that costs more in another is not a saving.

## What would disprove it

- The same correction has to be made twice or more.
- Rework and tokens per chunk do not fall over several chunks.
- Bugs, gaps, or review findings rise as the work gets cheaper. The work got faster, not better.
- Keeping this log costs more than it saves.

## Signals

Use what the work already leaves behind. Do not add tracking for its own sake.

- **Rework:** work built and then removed or redone, from git history.
- **Tokens:** usage per chunk and per review, from session logs.
- **Quality:** review findings per chunk, and bugs found after a chunk ended.
- **Repeats:** log rows whose change did not hold.

## Spending

- **Label an estimate.** A cost or a time worked out before a run is called an estimate until the run measures it (2026-11-01).
- **Check the limit first.** Before a run that spends a usage limit, such as a long review or a paid model pass, check how much of it is left.

## Parallel work

Run independent work at once when it saves more than it costs. Before you split the work, say what runs at once, the approach, and its cost, then ask. A guideline, not a rule, and part of the hypothesis: drop what does not pay.

<!-- wf:local parallel-costs -->
| Approach | When | Cost here |
| --- | --- | --- |
| Shell, `&` and `wait` | Independent read-only commands, each over about 10 s, such as the review scanners | Mixed output. Write each to its own file |
| Subagents | Independent read-only passes: reviews, research, wide searches | Each starts cold and re-reads its context |
| Sessions, each in its own worktree | Tasks that touch different files and wait on nothing from each other. Docs and tools work suits it best | A cold Rust build: `target/` was 26 GB with 19 GB free (2026-11-04). Run `disk-check` first, or let a Rust task wait its turn |
<!-- /wf:local parallel-costs -->

- **Never two writers in one checkout.** A session can commit another's uncommitted work.
- **Not in parallel:** chained steps such as a release, work that waits on someone's answer, and CI waits.
- **Not before what it reads is settled.** A step that reads what another may still change waits for it. The screen review starts only once the code review's findings are fixed and the app is rebuilt, because a fix can change a screen (decided 2026-11-07).
- **Each role's attention.** Each session asks its own questions, so two sessions double them for whoever holds the role.
<!-- wf:local parallel-measured -->
- **Measured 2026-11-04:** two review passes at once took 87 s, not 108 s. Two Cargo builds on 8 cores mostly slow each other.
<!-- /wf:local parallel-measured -->

## Log

The evidence is in [efficiency-log.md](../log/efficiency-log.md), with its rules for adding a row and for growth.

## Check

Every 5 chunks, or when the owner asks, read the log against the signals, and run `npx wf doc:facts growth` for what the instructions and docs cost to load. Mark what held, drop what did not help, and update the hypothesis or the rule. Keep the check short, because it is held to the same standard.

To shrink AGENTS.md, move out only what fails its Always on test. A rule moved out on 2026-11-05 to save size came back on 2026-11-06, after visual questions went out with no picture.

`npx wf doc:facts status` says when the check is due.

<!-- wf:local check-results -->
| Date | Result |
| --- | --- |
| 2026-11-02 | Early, at Ken's request, 1 chunk in. 5 of 8 changes held in whole or part, 1 failed, and the rest are untested. The failure is the first repeat: a small real test before building, missed again in chunk 20f, at the cost of a 272-line follow-up. Ken's questions and the model's review each caught a real flaw before commit. The hypothesis stands, with too little data to say more. |
| 2026-11-05 | At Ken's request, 15 chunks in, 3 days late: nothing said it was due, so `doc:facts` now does. Of 20 rows before this check, 11 held, 3 held in part, 1 failed, and 5 are untested. The second repeat: work built before anyone asked what it was worth, three times (OpenCode, the SDK hash, chunk 34's scenarios), so chunk start now asks. Found on the way: chunk 28 cut `chunks-done.md` to 2 lines and no check noticed. 48 rows were restored and `doc:check` now fails a row outside the chunk table. AGENTS.md, loaded every turn, grew 24% in 3 days. Tokens per chunk, measured once from session logs, are not falling: chunks 27 to 29 used 48M to 64M each, 30 used 159M, 34 (the frame rework) 136M, and 31 79M. The hypothesis stands for correction, but not yet for cost. |
| 2026-11-08 | Due, 6 chunks in. Of the 8 untested rows, 3 held (formatting, the split `pnpm check`, pictures with visual questions), 1 failed, and 4 are still untested. The failure is the third repeat: the screen review started before the code review, a second time after a written fix, so a guard in `screens.mjs` now refuses it. Found on the way: `scope.mjs` still estimates 4 and 14 minutes, though 8 apps take about 3. No token measure this time. The hypothesis stands for correction. Where a written rule fails twice, a script check replaces it. |
<!-- /wf:local check-results -->
