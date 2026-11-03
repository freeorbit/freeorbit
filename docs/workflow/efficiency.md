# Efficiency

Efficiency that leads to our outcome is how we work. It is a hypothesis, so we test it and change it. The short rule is in [AGENTS.md](../../AGENTS.md). This file holds the test.

## Hypothesis

We may not start out efficient. If Ken and the model correct each other and themselves, and weigh efficiency across the whole of the work, the work reaches its outcome with less total waste over time.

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

## Log

The evidence is in [efficiency-log.md](../log/efficiency-log.md), with its rules for adding a row and for growth.

## Check

Every 5 chunks, or when Ken asks, read the log against the signals, and run `pnpm doc:facts growth` for what the instructions and docs cost to load. Mark what held, drop what did not help, and update the hypothesis or the rule. Keep the check short, because it is held to the same standard.

| Date | Result |
| --- | --- |
| 2026-11-02 | Early, at Ken's request, 1 chunk in. 5 of 8 changes held in whole or part, 1 failed, and the rest are untested. The failure is the first repeat: a small real test before building, missed again in chunk 20f, at the cost of a 272-line follow-up. Ken's questions and the model's review each caught a real flaw before commit. The hypothesis stands, with too little data to say more. |
