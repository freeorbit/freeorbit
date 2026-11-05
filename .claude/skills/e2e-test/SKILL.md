---
name: e2e-test
description: >-
  Tests the Freeorbit app or one plugin end to end, as a person would: a blind
  tester agent walks each test-data journey through the running app on its
  synthetic scenario, checks every story's acceptance lines on screen, and
  opens the files the app writes. Each draft is replayed before it counts,
  then goes into the review ledger as an E2E- finding for Ken's verdict.
  Journeys that need a real outside service are deferred only on Ken's yes.
  Manual only: use when Ken asks for an end-to-end, E2E, or integration test,
  or to test a plugin or the app as a user would.
disable-model-invocation: true
---

# End-to-end test

Unit tests check the code, and `screen-review` checks how each screen looks. This walks the journeys through the running app, the way a person would, and finds what neither sees. It is a hypothesis under test: the run log in [e2e-runs.md](../../../docs/log/e2e-runs.md) says whether it earns its cost.

The tester is the `e2e-tester` agent. It reads no code, so it tests what the stories promise, not what the code meant. Only this skill writes the ledger and the run log.

## 1. Scope

Ken names the area: `app` or a plugin id. Ask once, with the structured question tool, unless he said:

- **Which journeys:** all of the area's, or those covering one chunk's stories (from its row in `chunks-done.md` or `build-order.md`). Recommend one chunk's stories unless the area's last chunk is done.

Then list, without asking:

- **The journeys.** Each `### D<n>.` section in `docs/plugins/<id>/test-data.md` (for the app, the journeys in `docs/app/test-data.md`, if it has them), with its `Covers:` line.
- **Uncovered lines.** Every acceptance line in the area's `user-stories.md` that no journey's `Covers:` names. Each is walked from the stories alone, or put to Ken in step 2.
- **Starts and fixtures.** `cargo run -p freeorbit-testdata -- journeys <id> [--chunks <n>]` prints each journey's `Starts from:` states with the scenario that holds each, and each fixture's `Reach`. Note every state or stored fixture with "no scenario", and every "not set". Typed and date fixtures go to the tester.
- **Outside services.** A journey that needs a real provider, a real account, real data, a downloaded model, or a network service with no local stand-in. `open-questions.md` under "Testing with real providers (deferred)" lists the known ones. GreenMail and the link and picker stubs are local stand-ins, so a journey that uses them is not deferred.

## 2. Ask Ken once

In one batch, with the structured question tool:

- Each journey that needs an outside service: defer it, or say what stand-in to use. Recommend defer. A deferred journey goes under "Testing with real providers (deferred)" in `open-questions.md` if it is not there.
- Each uncovered acceptance line: walk it from the story alone, or ask the `design-test-data` skill for a journey later. Recommend walk it.
- Each journey state or stored fixture with no scenario: build the scenario first with the `design-test-data` skill, walk on the closest scenario and list what it cannot check, or defer. Recommend building it first when it is one or two; more is a session of its own.
- "Not set" starts or reaches: ask the designer to fill them in the next refresh, and walk on the closest scenario now. Recommend that.

Do not walk a journey that waits on an answer.

## 3. Prepare

```bash
env -u CARGO_TARGET_DIR cargo build -p freeorbit-desktop   # the app runs this binary as it is
E=$PWD/.cache/e2e/$(date +%F)-<area>   # absolute, for the picker stub
rm -rf $E && mkdir -p $E
```

An old binary shows a newer database as "could not update its saved data" (troubleshooting.md). `$E` is inside the repo, so the agent can read what the app writes there, and it is gitignored.

## 4. Walk

Run the `e2e-tester` agent with only these lines. Do not add what you expect it to find, or anything about the code:

```text
Area: <area>
Journeys: <D-ids, and each uncovered line to walk from the story>
Scenarios: <for each journey, the scenario to start from, from the journeys report>
Fixtures: <for each journey, its typed and date fixture IDs>
Deferred: <D-ids, or none>
Files: <$E>
```

One app window runs at a time, so journeys run in one agent, one after another. With more than about eight journeys, split them across agents run one after the other, so no one context grows too large. In Claude Code, pass `model: sonnet`; in OpenCode, use the session model.

## 5. Replay

Each draft must reproduce before it counts. Replay its `Replay:` steps yourself:

```bash
S=.claude/skills/app-testing/scripts/app.mjs
node $S start --fresh --scenario <scenario>
node $S run '<step>' '<step>' 'lines <text from the evidence>'
node $S stop
```

- **Reproduces:** keep it.
- **Does not reproduce, or the steps fail before the fault:** drop it, and keep its title and reason for the summary.
- **An Info draft about the story itself:** keep it without a replay. It is a question for Ken, not a fault.

Read each kept draft against its story before it goes on. A draft that the story does not support, such as a wish beyond its acceptance lines, becomes Info with that said in its note.

## 6. Ledger

Write the kept drafts to `.cache/e2e/findings.json` and add them with the review ledger's tool, so they live with every other finding:

```bash
L="python3 -I .claude/skills/code-review-ledger/scripts/ledger.py"
$L add .cache/e2e/findings.json        # prints each new E2E- ID
$L check
```

Do not touch `Last reviewed` or `Deep reviewed`. An E2E run is not a code review.

## 7. Ask Ken

Ask once, with the structured question tool, in batches of about five: one question per new E2E- finding, with its ID, severity, title, and the evidence in a line. Options: Accept, fix now; Accept, fix later; Defer; Reject. Recommend one and say why. Write each answer with `$L set <ID> --status <accepted|deferred|rejected> --decision "<answer>, <date>."`.

Accepted findings are work. Fix the small ones now if Ken agrees, and replay their steps to show the fix. A larger one is proposed as a session of its own. A fixed one becomes `fixed` with the commit in its note, and the next code review or E2E run confirms it.

## 8. Log the run

Add one row to [e2e-runs.md](../../../docs/log/e2e-runs.md): the date, the area and journeys, drafts, kept after replay, accepted, how many a unit test or the screen review would also have caught, and the run's tokens if they can be read. The row is what shows whether this is worth keeping.

## Do not

- Do not let the tester read code, the ledger, or this chat's reasoning.
- Do not use `--real`, real personal data, or a real outside service. Every file comes from `tools/testdata`.
- Do not count a draft that did not replay.
- Do not run it unasked: it costs about as much as building a chunk.
