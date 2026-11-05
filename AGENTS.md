# Ask when the choice is Ken's

On this machine, decide what you can from the repo, these rules, and the chat. When you cannot, ask Ken before you commit to the choice. This applies in every chat, including planning and implementation.

Look first. Ask before writing the plan or the code that depends on the answer when any of these is unresolved:

- Divergent plans: more than one valid plan, and picking one changes the work.
- Missing information: a fact you need is not in the repo, the rules, or the chat, and guessing it would send the work the wrong way.
- Design: UI, API shape, data model, or interaction, when the repo does not already decide it.
- Architecture: where code lives, new boundaries, or a structure different from the one already in the project.
- Approach: a different algorithm, library, or strategy, beyond a small reversible default.
- Scope: the request is broad, and what is in or out changes the work.
- Irreversible or expensive: deletes, migrations, breaking a public API, or a large rewrite.
- New project libraries or services: adding one to the project is a choice. Ask before adding it.
- Product, UX, or public naming, when the repo does not already decide it.
- Security, privacy, auth, or what data is kept and for how long.
- Conflict: the request fights an existing pattern, a rule, or an earlier decision in this chat.

## Missing packages

The person at this computer installs system packages themself. Do not install them. Ken's computer runs Arch Linux.

- **Not allowed:** sudo, a system package manager, npm -g, pip outside a project, cargo install, or a download-and-unpack into a system folder or the home directory. A temporary install under `/tmp` is not a substitute for asking.
- **Allowed:** checking whether a tool exists (`which`, `--version`, `pnpm check:tools`).
- **Where:** what the project uses, and how to install it on each system, is in [tools.md](docs/workflow/tools.md).

- **Required.** The task cannot be done without a missing program (a CLI, a library, a browser, a font, a language runtime). Stop.
  - Name what is missing and why, and give the exact install command. On Arch, prefer `sudo pacman -S <pkg>`.
  - If it is not in the official repos, say so and give the AUR or `npm install -g` command.
  - Wait until they say it is installed, then continue.
- **Easier, not required.** The job can be done without it, but a missing dependency would make it clearly easier. Ask if it can be installed.
  - Name the package, why it helps, and the install command. Recommend it when the gain is real.
  - If no, continue without it. If yes, wait until it is installed. Do not install it either way.
  - A tool the project keeps gets a row in [tools.md](docs/workflow/tools.md).

## When not to ask

- If a sensible default exists and changing it later is cheap, take it, say what you assumed, and keep going.
- The exception: a missing dependency that would make the job easier. Ask, even though the job can proceed without it.
- Do not ask what the repo, the rules, or this chat already answers. Do not re-ask a question Ken already answered.


## How to ask

- Ask at the fork, before the dependent work. Ask in batches of about 5–6 questions, or the question tool's limit if that is fewer; if more remain, ask the next batch after Ken answers.
- Recommend one option and say why.
- Use the structured question tool when it is available. Otherwise ask in the message.
- **Show what a visual question is about.** A question about a frame, a screen, or an image comes with its picture.
  - Send the picture to Ken just before the question, so it stays in view while the question is open.
  - A comparison is one labelled picture, such as the frame on the left and the app on the right. Several questions share one labelled sheet.
  - Each question says where to look. Option previews hold text only, so a layout choice can add a rough text sketch.
- Stop only the work that depends on the answer. Unrelated work can continue.
- Ken's answer in a later message is the decision. An unstated assumption is not.


# Freeorbit

The workflow docs are in [docs/workflow](docs/workflow), and the append-only logs in [docs/log](docs/log). Every doc is indexed in [docs/README.md](docs/README.md).

## Efficiency

Efficiency that leads to our outcome is how we work, in every chat and every task, without being asked. It is a hypothesis under test, in [efficiency.md](docs/workflow/efficiency.md).

- **Outcome first.** The goal is the outcome for the least total waste, not the fewest tokens or steps. It never overrides a rule here, such as test data, security, or review.
- **Weigh the whole.** Consider ways of working, test cases, code, process, design, user stories, and thinking together. A saving in one area that costs more in another is not a saving.
- **Correct each other.** When a request or plan looks wasteful, tell Ken, with the cost and a cheaper way to the same outcome. Then do what he decides. When Ken corrects you, fix the cause, not just the instance.
- **Script what repeats.** On the third time, make a small script.
  - It reads the repo's shape and no one feature, needs no new dependency, and reports facts for a person or model to judge.
  - A script others rely on has a test. One that needs changing with each feature does not belong, and the efficiency check removes one nobody uses.
- **Parallel work.** When parts of the work are independent, propose running them at once, and ask Ken first. A guideline, not a rule. The approaches and their costs are in [efficiency.md](docs/workflow/efficiency.md#parallel-work).
  - Never put two writers in one checkout. Each writing session gets its own worktree.
- **Correct yourself.** Measure before you optimize, test the riskiest assumption small before building on it, and stop when the evidence turns, whatever has already been spent.

## Rules

- **Four steps.** Follow [four-steps.md](docs/workflow/four-steps.md), for the app and for each plugin. A later step can send the work back to design. Do not pick a stack or architecture before Step 3. Log an early idea in [open-questions.md](docs/log/open-questions.md).
- **Chunks.** Run the [chunk-start](docs/workflow/four-steps.md#chunk-start) and [chunk-end](docs/workflow/four-steps.md#chunk-end) steps. Ask Ken once at the start, and do not build the part that depends on an answer. Chunk end runs the `code-review-ledger` skill before the commit proposal.
- **No real personal data.** Development and tests use only the synthetic data from `tools/testdata`, following [test-data-process.md](docs/workflow/test-data-process.md).
- **Code** follows [code-standards.md](docs/workflow/code-standards.md).
- **Design.** Frames and UI code follow [design-system.md](docs/design/design-system.md). Draw and render frames with the `design-frames` skill.
- **Branches.** Nothing is committed or pushed to `main`. Work goes on an `<area>/<slug>` branch and lands by pull request, as in [branches.md](docs/workflow/branches.md).
- **Commits** follow the `commit` skill, and pull requests the `pull-request` skill. Pushes, pull requests, and merges need their own yes.
- **Issues.** An issue that took real debugging gets an entry in [troubleshooting.md](docs/log/troubleshooting.md) in the same change, including one fixed by a workaround or left open. Search the log before debugging a symptom that looks familiar.
- **Search before you read.** Find the entry, then read only that.
  - `pnpm doc:find <ID, date, or heading> [path]` prints each section, row, or bullet that starts with it. Grep for a word inside an entry.
  - A log in `docs/log/`: never read one whole.
  - Any other doc: read it whole when you need how it fits together (a review, a design change, a debug that crosses sections), or you would search it three or more times. Above about 50 KB, read by section.
  - For where the work stands, run `pnpm doc:facts`.
- **Docs.** One topic per file. [writing-docs.md](docs/workflow/writing-docs.md) has the formats. After adding a doc, add its row to `docs/README.md`. When a step starts or finishes, update the area's row in the Areas table in `build-order.md`, and add a line to its History.
- **Agent configuration.** Claude Code and OpenCode share the instructions, skills, and agent prompts in this repo. Follow [ai-tools.md](docs/workflow/ai-tools.md) when changing them or switching tools mid-task.

## Where a note goes

| Kind | File |
| --- | --- |
| Agreed decision | `docs/log/decisions.md` |
| Unresolved question | `docs/log/open-questions.md`, under the chunk it blocks |
| App story or flow | `docs/app/user-stories.md`, `docs/app/user-flows.md` |
| Plugin work | `docs/plugins/<plugin-id>/` |
| App architecture and repo layout | `docs/app/architecture.md`, `docs/app/project-structure.md` |
| Plugin architecture | `docs/plugins/<plugin-id>/architecture.md` |
| Raw research | a new file under `docs/research/` |
| An issue we hit, with its cause and fix | `docs/log/troubleshooting.md` |
| Real wasted effort, and the change it led to | `docs/log/efficiency-log.md` |
| Synthetic test data for a plugin | `docs/plugins/<plugin-id>/test-data.md`, its rules in `test-data-rules.md`, process in `docs/workflow/test-data-process.md` |
