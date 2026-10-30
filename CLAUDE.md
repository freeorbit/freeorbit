# Project docs

Follow the four steps in [docs/process/approach.md](docs/process/approach.md), for the app and for each plugin. Do not treat Step 2 as finished for good. A later step can send the work back to design, then through architecture and implementation again. Do not pick a tech stack or architecture before Step 3. If an idea shows up early, log it under "Open questions" in [build-order.md](docs/process/build-order.md#open-questions).

## Chunk start

At the start of each chunk, check the stories against the frames both ways, run the test-data stale check for this chunk and the next, and put any new or changed story into the build order. Then ask Ken once: each drift with the story ID, the frame name, and one suggested fix, plus any test-data spec edits, proposed rules, and build-order changes. Do not build the part that depends on an answer. Check the frames again while building a screen. A story edit on its own does not start the test-data designer. The steps are in [approach.md](docs/process/approach.md#chunk-start).

## Where a note goes

| Kind | File |
| --- | --- |
| Agreed decision | `docs/decisions.md` |
| Unresolved question | "Open questions" in `docs/process/build-order.md`, under the chunk it blocks |
| App story or flow | `docs/app/user-stories.md`, `docs/app/user-flows.md` |
| Plugin work | `docs/plugins/<plugin-id>/` |
| App architecture and repo layout | `docs/app/architecture.md`, `docs/app/project-structure.md` |
| Plugin architecture | `docs/plugins/<plugin-id>/architecture.md` |
| Raw research | a new file under `docs/research/` |
| An issue we hit, with its cause and fix | `docs/process/troubleshooting.md` |
| Synthetic test data for a plugin | `docs/plugins/<plugin-id>/test-data.md`, its rules in `test-data-rules.md`, process in `docs/process/test-data.md` |

One topic per file. Do not append to raw research exports. How a story, a flow, and a new plugin folder are written is in [conventions.md](docs/process/conventions.md).

Development and tests never use real personal data. Use the synthetic data from `tools/testdata/`, following [docs/process/test-data.md](docs/process/test-data.md).

Design frames are in [docs/design/frames.md](docs/design/frames.md). Draw and render them with the `design-frames` skill. Frames and UI code follow [docs/design/conventions.md](docs/design/conventions.md).

Code follows [docs/process/code-standards.md](docs/process/code-standards.md). At chunk end, before the commit proposal, run the `code-review-ledger` skill. Its findings and Ken's verdicts are in [docs/reviews/findings.md](docs/reviews/findings.md).

After adding a doc, add its row to [docs/README.md](docs/README.md). When a step starts or finishes, update its cell in the status table. Do not retell the change in the index.

# Commits

Commits follow this project's `commit` skill in `.claude/skills/commit/`. When Ken asks to commit, it commits without a proposal; when the agent wants to commit on its own, it proposes first. This overrides "Ask before commit or push" in the global CLAUDE.md for commits in this repo. Pushes and pull requests still need their own yes.

# Log issues

When an issue takes real debugging (a failed build, a crash, a blank screen, a tool that misbehaves, a sandbox or machine quirk), add an entry to [docs/process/troubleshooting.md](docs/process/troubleshooting.md) in the same change that fixes it. That includes issues fixed by a workaround and issues left open.

Each entry gets a short title, the date, and a status (Fixed, Workaround, Open, Harmless, or Avoid). Then it has the symptom as the user or the agent saw it, with the exact error text, the cause, and the fix or workaround. Put it under the matching group, or start a new group.

Read the log before debugging a symptom that looks familiar. Do not delete old entries. Mark an outdated one instead.

A typo, or a compile error fixed on the first try, does not need an entry.
