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
- **Not before what it reads is settled.** A step that reads what another may still change waits for it. The screen review starts only once the code review's findings are fixed and the app is rebuilt, because a fix can change a screen.
- **Each role's attention.** Each session asks its own questions, so two sessions double them for whoever holds the role.
<!-- wf:local parallel-measured -->
- **Measured 2026-11-04:** two review passes at once took 87 s, not 108 s. Two Cargo builds on 8 cores mostly slow each other.
<!-- /wf:local parallel-measured -->

## Log

The evidence is in [efficiency-log.md](../log/efficiency-log.md), with its rules for adding a row and for growth.

## Check

Every `efficiency.checkEvery` chunks, 5 by default, or when the owner asks, read the log against the signals, and run `npx wf doc:facts growth` for what the instructions and docs cost to load. Mark what held, drop what did not help, and update the hypothesis or the rule. Keep the check short, because it is held to the same standard.

Record it as a row that starts with its date, `| 2026-12-07 | ... |`, in this section's part below; `npx wf doc:facts status` counts chunks from the last one.

To shrink AGENTS.md, move out only what fails the test in [writing-docs.md](writing-docs.md#what-stays-in-agentsmd).

`npx wf doc:facts status` says when the check is due.

<!-- wf:local check-results -->
| Date | Result |
| --- | --- |
| 2026-11-02 | Early, at Ken's request, 1 chunk in.<br>• 5 of 8 changes held in whole or part, 1 failed, the rest untested<br>• First repeat: a small real test missed again in 20f, costing a 272-line follow-up<br>• Ken's questions and the review each caught a real flaw before commit<br>• The hypothesis stands, with too little data to say more |
| 2026-11-05 | At Ken's request, 15 chunks in, 3 days late; `doc:facts` now says when due.<br>• Of 20 rows: 11 held, 3 in part, 1 failed, 5 untested<br>• Second repeat: work built before its worth was asked, three times<br>• Chunk 28 cut `chunks-done.md` to 2 lines; `doc:check` now catches that<br>• AGENTS.md, loaded every turn, grew 24% in 3 days<br>• Tokens per chunk are not falling: 48M to 64M, then 159M, 136M, 79M<br>• The hypothesis stands for correction, not yet for cost |
| 2026-11-08 | Due, 6 chunks in.<br>• Of 8 untested rows: 3 held, 1 failed, 4 still untested<br>• Third repeat: the screen review began before the code review; now a guard refuses<br>• `scope.mjs` still estimates 4 and 14 minutes, though 8 apps take 3<br>• No token measure this time<br>• Where a written rule fails twice, a script check replaces it |
| 2026-11-16 | Due, 15 chunks in.<br>• Of 10 untested rows: 5 held, 5 still untested, 1 new on watch<br>• No repeat of a corrected mistake<br>• 186 findings sat fixed and unverified, so a deep review ran at once<br>• The token signal is dropped for Freeorbit: no check measured it (Ken) |
| 2026-11-22 | 32 chunks in, late though `doc:facts` said due; no nudge added (Ken).<br>• Of 13 rows: 6 held, 3 failed and replaced, 5 untested<br>• The written rebuild-before-screens step failed three times; the kit's rebuild has held since<br>• Second time a rule that failed twice held once it became a tool<br>• Kit asked for a pre-merge ID check<br>• And for `delta` to fail an empty return<br>• Always loaded: about 2,700 tokens |
| 2026-11-26 | Due, 10 chunks in, run after 39i at Ken's ask.<br>• Of 9 open rows: 6 held, 1 in part, 2 not yet tested<br>• No corrected mistake repeated; 39h added two new rows<br>• Pixel and hash compares now do most screen reading<br>• 39i read 13 of 28; 39h matched 81 of 87 to what Ken approved<br>• The live-markup frame capture ran three times, kept only in a scratchpad<br>• A reboot cleared it, so it was written again<br>• Always loaded: about 2,740 tokens, flat; two READMEs off the loose list<br>• Kit note: growth counts long blocks, not long table cells<br>• Ken chose the capture as a repo tool, `pnpm design:capture` |
| 2026-11-29 | Due, 18 chunks in (CH-47 to CH-68).<br>• Of 9 open rows: 3 held, 1 in part, 5 not yet tested<br>• No corrected mistake repeated; no new row (Ken)<br>• Review findings stay low: 9 in CH-51's deep review, 1 in CH-65's light one<br>• The log passed 50 rows: 32 settled rows moved to the archive<br>• The deep screen run, deferred three times with 396 due, runs at CH-52's end<br>• Always loaded: about 2,741 tokens, flat<br>• Growth calls two loose docs clean, but their table cells are long |
| 2026-12-09 | Due, 22 chunks in, at CH-89's end (Ken).<br>• Of 15 open rows: 2 held, 13 not yet tested<br>• Held: named runs go virtual; wf done runs before the commit<br>• No corrected mistake repeated; 2 new rows<br>• A tool said none for every CH- chunk<br>• … so chunk starts skipped refreshes silently since the rename<br>• Q-169: the targeted list missed 1 of 70 changed screens<br>• … through a file the trace named untraced<br>• Deep review: 27 findings across 8 commits, 20 fixed in the chunk<br>• Always loaded: about 2,764 tokens, flat |
<!-- /wf:local check-results -->
