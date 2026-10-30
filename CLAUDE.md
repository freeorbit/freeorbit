# Dealphabet

The workflow docs are in [docs/workflow](docs/workflow). Every doc is indexed in [docs/README.md](docs/README.md).

## Rules

- **Four steps.** Follow [four-steps.md](docs/workflow/four-steps.md), for the app and for each plugin. A later step can send the work back to design. Do not pick a stack or architecture before Step 3. Log an early idea under "Open questions" in [build-order.md](docs/workflow/build-order.md#open-questions).
- **Chunks.** Run the [chunk-start](docs/workflow/four-steps.md#chunk-start) and [chunk-end](docs/workflow/four-steps.md#chunk-end) steps. Ask Ken once at the start, and do not build the part that depends on an answer. Chunk end runs the `code-review-ledger` skill before the commit proposal.
- **No real personal data.** Development and tests use only the synthetic data from `tools/testdata`, following [test-data-process.md](docs/workflow/test-data-process.md).
- **Code** follows [code-standards.md](docs/workflow/code-standards.md).
- **Design.** Frames and UI code follow [design-system.md](docs/design/design-system.md). Draw and render frames with the `design-frames` skill.
- **Commits** follow the `commit` skill. It overrides "Ask before commit or push" in the global CLAUDE.md for commits in this repo. Pushes and pull requests still need their own yes.
- **Issues.** An issue that took real debugging gets an entry in [troubleshooting.md](docs/workflow/troubleshooting.md) in the same change, including one fixed by a workaround or left open. Read the log before debugging a symptom that looks familiar.
- **Docs.** One topic per file. [writing-docs.md](docs/workflow/writing-docs.md) has the formats. After adding a doc, add its row to `docs/README.md`. When a step starts or finishes, update the area's Steps line in `build-order.md`.

## Where a note goes

| Kind | File |
| --- | --- |
| Agreed decision | `docs/workflow/decisions.md` |
| Unresolved question | "Open questions" in `docs/workflow/build-order.md`, under the chunk it blocks |
| App story or flow | `docs/app/user-stories.md`, `docs/app/user-flows.md` |
| Plugin work | `docs/plugins/<plugin-id>/` |
| App architecture and repo layout | `docs/app/architecture.md`, `docs/app/project-structure.md` |
| Plugin architecture | `docs/plugins/<plugin-id>/architecture.md` |
| Raw research | a new file under `docs/research/` |
| An issue we hit, with its cause and fix | `docs/workflow/troubleshooting.md` |
| Synthetic test data for a plugin | `docs/plugins/<plugin-id>/test-data.md`, its rules in `test-data-rules.md`, process in `docs/workflow/test-data-process.md` |
