# Dealphabet docs

Dealphabet is a desktop app for leaving a service you depend on, one plugin at a time. The first plugin is De-Google Gmail: a single journey from "my life is on this address" to a new provider, with every linked account updated along the way.

Stories and flows are Step 1. The design frames are Step 2, HTML files in [design/frames](design/frames) rendered to PNGs in [design/review](design/review). Architecture and the tech stack are Step 3. Implementation is Step 4.

## Status

Step 1 is written for the app and for De-Google Gmail. Step 1 was reopened for step help and accepted 2026-10-28: APP-23 makes it an app piece, and every Gmail step says what its help covers. The scan wording was accepted the same day: GM-13 finds an organization from headers, and GM-32 lets the user add a service with no mail left. Ken accepted `gm-accounts-scan` on 2026-10-29. Step 1 was reopened again on 2026-10-29 for categorization and guides, and Ken accepted that wording the same day. APP-24 is a guide document any plugin fills. A catalog hit names a Gmail service and sets its category. Kind rules only suggest a category on a miss. The open service shows the domains and addresses seen in the archive. A guide is sections, or one pasted note. With AI on, a proposal becomes the user's guide only when they save it. Ken accepted the redrawn Accounts frames the same day. Step 2 is reopened: the new [design direction](design/direction.md) is agreed, and the App and Gmail frames are drawn to it. On 2026-10-29 Lunacy was replaced by HTML frames in [design/frames](design/frames), and every frame was redrawn from the Lunacy copies. Ken accepted them the same day. The rendered PNGs are in [design/review](design/review). Step 3 is done for both: Tauri 2, Rust, and React, with built-in plugins behind a plugin API. The Gmail architecture was brought in line with the accepted categorization and guide wording on 2026-10-29, and Ken accepted that refresh's proposed test-data rules the same day. Chunk 11 was built 2026-10-29: status, counts, and filters, the bordered groups that collapse, adding and removing a service by name, and the export in advanced mode. Step 4 is in progress: chunks 1 to 11 are done, and the order of the rest is in [process/build-order.md](process/build-order.md). The live table is in [process/approach.md](process/approach.md).

## Process

| Doc | What it holds |
| --- | --- |
| [process/approach.md](process/approach.md) | The four steps, for the app and for each plugin, the check of stories against frames, and the status table. |
| [process/conventions.md](process/conventions.md) | Story format, flow format, IDs, and where a new note goes. |
| [process/build-order.md](process/build-order.md) | Step 4: the order stories are built in, chunk by chunk, what each chunk leaves for the next, and its status. |
| [process/development.md](process/development.md) | Step 4: prerequisites, running the app, the checks, agent testing, generated bindings, and adding a built-in plugin. |
| [process/test-data.md](process/test-data.md) | How the app and plugins are built and tested with synthetic data only. The tool in `tools/testdata` is the only writer. A stamp says when the spec and the generator were last updated, and a test fails when they drift. |
| [process/troubleshooting.md](process/troubleshooting.md) | Every issue we hit, with the symptom, cause, and fix. Read it before debugging. |
| [decisions.md](decisions.md) | Agreed decisions, with the date and the reason. |
| [design/frames.md](design/frames.md) | The HTML design frames, the shared pieces and shell, one folder per area, and the rendered PNGs. |
| [design/direction.md](design/direction.md) | The design direction: overview dashboard per plugin, shell, pieces, and the frames for the next pass. |
| [design/choices.md](design/choices.md) | How frames are revised, and the rules a screen follows. |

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
| [plugins/degoogle-gmail/design/screens.md](plugins/degoogle-gmail/design/screens.md) | Gmail frames, mapped to `GM-` stories. |

## Adding something

Follow [process/conventions.md](process/conventions.md). A new plugin gets `docs/plugins/<plugin-id>/` with `overview.md`, `user-stories.md`, `user-flows.md`, `open-questions.md`, and `design/screens.md`, plus a frames folder, `docs/design/frames/<plugin-id>/`. It adds `architecture.md`, `test-data-rules.md`, and `test-data.md` when it reaches Step 3. Then add a row in this index and in the status table.
