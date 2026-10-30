# Dealphabet docs

Dealphabet is a desktop app for leaving a service you depend on, one plugin at a time. The first plugin is De-Google Gmail: a single journey from "my life is on this address" to a new provider, with every linked account updated along the way.

Stories and flows are Step 1. The design frames are Step 2, HTML files in [design/frames](design/frames) rendered to PNGs in [design/review](design/review). Architecture and the tech stack are Step 3. Implementation is Step 4.

## Status

The live status is the table in [process/approach.md](process/approach.md). Each cell is the current state of one step, its date, and a link.

## Process

| Doc | What it holds |
| --- | --- |
| [process/approach.md](process/approach.md) | The four steps, for the app and for each plugin, the check of stories against frames, and the status table. |
| [process/conventions.md](process/conventions.md) | Story format, flow format, IDs, and where a new note goes. |
| [process/build-order.md](process/build-order.md) | Step 4: the order stories are built in, chunk by chunk, what each chunk leaves for the next, and its status. |
| [process/development.md](process/development.md) | Step 4: prerequisites, running the app, the checks, agent testing, generated bindings, and adding a built-in plugin. |
| [process/test-data.md](process/test-data.md) | How the app and plugins are built and tested with synthetic data only. The tool in `tools/testdata` is the only writer. A stamp says when the spec and the generator were last updated, and a test fails when they drift. |
| [process/testing-by-hand.md](process/testing-by-hand.md) | How to open the app yourself at a test scenario with `pnpm try`, and where the test archives and fixtures are. |
| [process/code-standards.md](process/code-standards.md) | The rules code is written and reviewed against: structure, naming, comments, size, security, and the severity scale. It grows only by findings Ken accepts. |
| [reviews/findings.md](reviews/findings.md) | The code reviewer's findings, each with evidence, a rule, and Ken's verdict. Written by the `code-review-ledger` skill. |
| [process/troubleshooting.md](process/troubleshooting.md) | Every issue we hit, with the symptom, cause, and fix. Read it before debugging. |
| [decisions.md](decisions.md) | Agreed decisions, with the date and the reason. |
| [design/frames.md](design/frames.md) | The HTML design frames, the shared pieces and shell, one folder per area, and the rendered PNGs. |
| [design/direction.md](design/direction.md) | The design direction: overview dashboard per plugin, shell, pieces, and the frames for the next pass. |
| [design/choices.md](design/choices.md) | How frames are revised, and the rules a screen follows. |
| [design/conventions.md](design/conventions.md) | The visual system and best practices: tokens, type, color and contrast, icons, depth, states, motion, and accessibility. |
| [design/explore](design/explore) | Throwaway comparisons: the Gmail overview in six styles and three icon sets (`style-options.html`), the blue accent on two sets of greys, and the overview and Settings checked against Dolphin and System Settings. |

## Research

| Doc | What it holds |
| --- | --- |
| [research/deepseek-degoogle-gmail-migration.md](research/deepseek-degoogle-gmail-migration.md) | Raw chat export from 2026-10-27. Do not append to it. |
| [research/landscape.md](research/landscape.md) | Existing tools and providers, and the gap they leave. |

## App

| Doc | What it holds |
| --- | --- |
| [app/vision.md](app/vision.md) | Problem, goals, non-goals, principles. |
| [app/ideas.md](app/ideas.md) | Plugin model, optional AI, privacy, platforms, and the later plugin backlog. |
| [app/personas.md](app/personas.md) | The everyday user and the power user. |
| [app/user-stories.md](app/user-stories.md) | `APP-` stories with acceptance criteria. |
| [app/user-flows.md](app/user-flows.md) | Mermaid flows for the app shell. |
| [app/open-questions.md](app/open-questions.md) | App questions: which Step 3 answered, and which are still open and why. |
| [app/architecture.md](app/architecture.md) | Step 3: stack, plugin API and manifest, commands and permissions, jobs, data, backup, updates, the optional assistant. |
| [app/project-structure.md](app/project-structure.md) | Step 3: the repo layout level by level, and the dependency rules between levels. |
| [app/design/screens.md](app/design/screens.md) | App frames, mapped to `APP-` stories. |

## Plugins

| Doc | What it holds |
| --- | --- |
| [plugins/degoogle-gmail/overview.md](plugins/degoogle-gmail/overview.md) | Purpose, phases, scope, and what is explicitly later. |
| [plugins/degoogle-gmail/user-stories.md](plugins/degoogle-gmail/user-stories.md) | `GM-` stories, grouped by phase. |
| [plugins/degoogle-gmail/user-flows.md](plugins/degoogle-gmail/user-flows.md) | Mermaid flows per phase. |
| [plugins/degoogle-gmail/open-questions.md](plugins/degoogle-gmail/open-questions.md) | Gmail-plugin questions: which Step 3 answered, which are still open, and the story rewrite for the Takeout path. |
| [plugins/degoogle-gmail/architecture.md](plugins/degoogle-gmail/architecture.md) | Step 3: Takeout and IMAP, writing to each provider, scan, catalog, monitor. |
| [plugins/degoogle-gmail/test-data-rules.md](plugins/degoogle-gmail/test-data-rules.md) | Step 3: the Gmail-specific rules for synthetic data: placeholders, allowed real names, formats, and what never appears. |
| [plugins/degoogle-gmail/test-data.md](plugins/degoogle-gmail/test-data.md) | Step 3: synthetic personas, datasets, and edge cases by story, written blind from the stories and flows. |
| [plugins/degoogle-gmail/test-data-coverage.toml](plugins/degoogle-gmail/test-data-coverage.toml) | The acceptance hash each story had when the test-data spec last covered it. A story that no longer matches is stale until the next chunk start. Written by the tool, not by hand. |
| [plugins/degoogle-gmail/design/screens.md](plugins/degoogle-gmail/design/screens.md) | Gmail frames, mapped to `GM-` stories. |

## Adding something

Follow [process/conventions.md](process/conventions.md) for a new plugin's files. Then add a row in this index and a row in the status table. Do not retell the change here.
