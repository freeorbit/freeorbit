# Freeorbit docs

Freeorbit is a desktop app for leaving a service you depend on, one plugin at a time. The first plugin is Uplink: a single journey from "my life is on this address" to a new provider, with every linked account updated along the way.

Stories and flows are Step 1. The design frames are Step 2, HTML files in [design/frames](design/frames) rendered to PNGs in [design/review](design/review). Architecture and the tech stack are Step 3. Implementation is Step 4.

## Status

Where each area stands is in [log/build-order.md](log/build-order.md): one row per area in the table under [Areas](log/build-order.md#areas), and each unfinished chunk under [Chunks](log/build-order.md#chunks). `pnpm doc:facts` prints both.

## Words we use

| Word | Meaning |
| --- | --- |
| Area | The app, or one plugin. Each area goes through the four steps on its own. |
| Step | One of the [four steps](workflow/four-steps.md): stories, frames, architecture, implementation. |
| Story | One thing a user wants, with an ID such as APP-04, GM-17, or DR-05, and acceptance lines that are the test. |
| Chunk | One small piece of the build in Step 4: a few whole stories, built, tested, reviewed, and committed together. Each has a number and a title, such as "19h. Pin the build downloads". |
| Journey | One user's path through a plugin, which can be paused for days. |
| Phase | One stage of a plugin's journey, such as Assess in Uplink or Wait in Downlink. |

## Workflow

| Doc | What it holds |
| --- | --- |
| [workflow/four-steps.md](workflow/four-steps.md) | The four steps, for the app and for each plugin, chunk start and end, and the check of stories against frames. |
| [workflow/writing-docs.md](workflow/writing-docs.md) | Story format, flow format, IDs, and a new plugin's folder. |
| [workflow/development.md](workflow/development.md) | Step 4: prerequisites, running the app, the checks, agent testing, generated bindings, and adding a built-in plugin. |
| [workflow/ai-tools.md](workflow/ai-tools.md) | Shared Claude Code and OpenCode instructions, skills, generated agents, command adapters, and local handoffs. |
| [workflow/test-data-process.md](workflow/test-data-process.md) | How the app and plugins are built and tested with synthetic data only. The tool in `tools/testdata` is the only writer. A stamp says when the spec and the generator were last updated, and a test fails when they drift. |
| [workflow/tools.md](workflow/tools.md) | Every outside tool the project needs, why, what breaks without it, what an agent does when one is missing, how to install it on each system, and what only works on Linux. |
| [workflow/branches.md](workflow/branches.md) | Branch names, pull requests, squash merges, and the hooks that keep work off `main`. |
| [workflow/releasing.md](workflow/releasing.md) | Release lines, the version bump, the changelog, tags, and the build workflow, from a bump to the installers. |
| [workflow/testing-by-hand.md](workflow/testing-by-hand.md) | How to open the app yourself at a test scenario with `pnpm try`, and where the test archives and fixtures are. |
| [workflow/code-standards.md](workflow/code-standards.md) | The rules code is written and reviewed against: structure, naming, comments, size, security, and the severity scale. It grows only by findings Ken accepts. |
| [workflow/efficiency.md](workflow/efficiency.md) | The efficiency hypothesis and how it is tested. |
| [workflow/asking.md](workflow/asking.md) | When an agent asks Ken before choosing, when it does not, and how it asks. |
| [design/frames.md](design/frames.md) | The HTML design frames, the shared pieces and shell, one folder per area, the rendered PNGs, and each area's storyboard. |
| [design/design-system.md](design/design-system.md) | The rules for every look: how screens are organized, every window size, tokens, type and color rules, the contrast bar, icons, what each piece holds, states, motion, and accessibility. |
| [design/looks/breeze.md](design/looks/breeze.md) | The Breeze look, the default: its typeface and sizes, theme colors and measured contrast, corners, depth, icons, and how it draws each piece. |
| [design/theming.md](design/theming.md) | Looks, themes, and preferences: the token tiers, who reads what, and which values must be tokens. |

## Logs

Append-only records that grow every chunk. Never read one whole: `pnpm doc:find <ID, date, or heading>` prints just that entry, and grep finds a word inside one. `pnpm doc:facts` prints where things stand.

| Doc | What it holds |
| --- | --- |
| [log/build-order.md](log/build-order.md) | Made at Step 3, used in Step 4: how a build order is made, each area's step status, and the chunks not finished yet, by where they stand. |
| [log/build-order/app.md](log/build-order/app.md) | The app's build order: why its chunks come in this order, its map, and its History. |
| [log/build-order/uplink.md](log/build-order/uplink.md) | Uplink's build order: why its chunks come in this order, its map, and its History. |
| [log/build-order/downlink.md](log/build-order/downlink.md) | Downlink's build order: why its chunks come in this order, its map, and its History. |
| [log/open-questions.md](log/open-questions.md) | Every question the app and its plugins have not settled, under the chunk it blocks. |
| [log/questions-resolved.md](log/questions-resolved.md) | Open questions that are settled, with the date, kept so the reason behind a chunk is not lost. |
| [log/chunks-done.md](log/chunks-done.md) | Every finished chunk, with what it delivered. |
| [log/review-findings-closed.md](log/review-findings-closed.md) | The full record of each closed review finding, looked up by ID. Written by the `code-review-ledger` skill. |
| [log/review-findings.md](log/review-findings.md) | The code reviewer's findings, and the end-to-end tester's as `E2E-`, each with evidence, a rule, and Ken's verdict. Written by the `code-review-ledger` and `e2e-test` skills. |
| [log/e2e-runs.md](log/e2e-runs.md) | One row per end-to-end test run, with what it found after replay, to judge whether the `e2e-test` skill earns its cost. |
| [log/troubleshooting.md](log/troubleshooting.md) | Every issue we hit, with the symptom, cause, and fix. Search it for the symptom before debugging. |
| [log/efficiency-log.md](log/efficiency-log.md) | Real wasted effort, who corrected it, the change made, and whether it held. |
| [log/decisions/app.md](log/decisions/app.md) | Decisions for the app shell, `D-APP-`, newest on top. |
| [log/decisions/uplink.md](log/decisions/uplink.md) | Decisions for Uplink, `D-GM-`. |
| [log/decisions/downlink.md](log/decisions/downlink.md) | Decisions for Downlink, `D-DR-`. |
| [log/decisions/stack.md](log/decisions/stack.md) | Stack and architecture decisions, `D-ST-`. |
| [log/decisions/design.md](log/decisions/design.md) | Design decisions, `D-DS-`. |
| [log/decisions/workflow.md](log/decisions/workflow.md) | Workflow decisions, `D-WF-`. Superseded ones are in `log/decisions-closed/`. |

## Research

| Doc | What it holds |
| --- | --- |
| [research/deepseek-degoogle-gmail-migration.md](research/deepseek-degoogle-gmail-migration.md) | Raw chat export from 2026-10-27. Do not append to it. |
| [research/landscape.md](research/landscape.md) | Existing tools and providers, and the gap they leave. |
| [research/naming.md](research/naming.md) | How naming works, why "Freeorbit" should change, name directions with collision checks, and how plugins are named. |
| [research/theming-analysis.md](research/theming-analysis.md) | What a look could not reach in the UI on 2026-11-08, and the suggested token tiers and rules for looks and themes. |
| [research/next-plugin.md](research/next-plugin.md) | Candidate concepts for the second plugin, compared against the vision. |
| [research/data-requests.md](research/data-requests.md) | The rights, deadlines, and existing tools behind the Data requests plugin, and the questions they raise for its Step 1. |
| [research/security-review-coverage.md](research/security-review-coverage.md) | Why the security pass went quiet, the SEC- rules against OWASP ASVS 5.0 and the LLM Top 10, and options to close the gaps. |
| [research/workflow-kit.md](research/workflow-kit.md) | Proposal: the agent workflow as installable plugin modules with a project config, roles, tracks, MCP slots, hooks, an init interview, and a migration plan. |
| [research/workflow-audit.md](research/workflow-audit.md) | Audit of every workflow rule, skill, and agent before the kit: duplicates, conflicts, solo-only parts, missing standard practice, grouped into themes for verdicts. |

## App

| Doc | What it holds |
| --- | --- |
| [app/vision.md](app/vision.md) | Problem, goals, non-goals, principles. |
| [app/ideas.md](app/ideas.md) | Plugin model, optional AI, privacy, platforms, and the later plugin backlog. |
| [app/personas.md](app/personas.md) | The everyday user and the power user. |
| [app/user-stories.md](app/user-stories.md) | `APP-` stories with acceptance criteria. |
| [app/user-flows.md](app/user-flows.md) | Mermaid flows for the app shell. |
| [app/architecture.md](app/architecture.md) | Step 3: stack, plugin API and manifest, commands and permissions, jobs, data, backup, updates, the optional assistant. |
| [app/threat-model.md](app/threat-model.md) | What is protected, from whom, where trust changes, what is out of scope, and known gaps. |
| [app/app-testing.md](app/app-testing.md) | Freeorbit's part of agent app testing: checks, build, scenarios, test services, and stubs, read by the kit's `app-testing` skill. |
| [app/project-structure.md](app/project-structure.md) | Step 3: the repo layout level by level, and the dependency rules between levels. |
| [app/design/screens.md](app/design/screens.md) | App frames, mapped to `APP-` stories. |

## Plugins

| Doc | What it holds |
| --- | --- |
| [plugins/uplink/overview.md](plugins/uplink/overview.md) | Purpose, phases, scope, and what is explicitly later. |
| [plugins/uplink/user-stories.md](plugins/uplink/user-stories.md) | `GM-` stories, grouped by phase. |
| [plugins/uplink/user-flows.md](plugins/uplink/user-flows.md) | Mermaid flows per phase. |
| [plugins/uplink/architecture.md](plugins/uplink/architecture.md) | Step 3: Takeout and IMAP, writing to each provider, scan, catalog, monitor. |
| [plugins/uplink/catalog-tool.md](plugins/uplink/catalog-tool.md) | The plan for `plugins/uplink/tools/catalog`: drafting service guides, and sending only the missing and outdated ones. |
| [plugins/uplink/test-data/README.md](plugins/uplink/test-data/README.md) | Step 3: the Uplink test-data folder, written blind from the stories and flows. One file per flow area holds its rules, datasets, fixtures, journey states, and gaps; `core.md` holds the shared rules and personas, and the README the area index. |
| [plugins/uplink/test-data/core.md](plugins/uplink/test-data/core.md) | Uplink test-data rules every area shares, and the sources, personas, and size profiles. |
| [plugins/uplink/test-data/formats.md](plugins/uplink/test-data/formats.md) | Uplink test-data rules for the input and output formats. |
| [plugins/uplink/test-data/assess.md](plugins/uplink/test-data/assess.md) | Uplink test data for Assess, Advanced options (the IMAP door): D01, D02, D03, D14, with their rules, fixtures, and states. |
| [plugins/uplink/test-data/assistant.md](plugins/uplink/test-data/assistant.md) | Uplink test data for Optional assistant: D16, with their rules, fixtures, and states. |
| [plugins/uplink/test-data/catalog.md](plugins/uplink/test-data/catalog.md) | Uplink test data for Discover and categorize: D04, D17, D18, with their rules, fixtures, and states. |
| [plugins/uplink/test-data/contacts.md](plugins/uplink/test-data/contacts.md) | Uplink test data for Notify contacts: D11, with their rules, fixtures, and states. |
| [plugins/uplink/test-data/forwarding.md](plugins/uplink/test-data/forwarding.md) | Uplink test data for Forwarding and filters, Monitor stragglers: D09, with their rules, fixtures, and states. |
| [plugins/uplink/test-data/checklist.md](plugins/uplink/test-data/checklist.md) | Uplink test data for Guided account updates (the checklist, its export, and Send to Downlink): D19, D21, D10, with their rules, fixtures, and states. |
| [plugins/uplink/test-data/guides.md](plugins/uplink/test-data/guides.md) | Uplink test data for Guided account updates (the service guides and their tasks): D20, with their rules, fixtures, and states. |
| [plugins/uplink/test-data/move.md](plugins/uplink/test-data/move.md) | Uplink test data for Move mail, contacts, and calendar: D05, D06, D07, D08, with their rules, fixtures, and states. |
| [plugins/uplink/test-data/provider.md](plugins/uplink/test-data/provider.md) | Uplink test data for Choose a provider, Set up the new account: D12, D13, with their rules, fixtures, and states. |
| [plugins/uplink/test-data/retire.md](plugins/uplink/test-data/retire.md) | Uplink test data for Retire Gmail: D15, with their rules, fixtures, and states. |
| [plugins/uplink/test-data/coverage.toml](plugins/uplink/test-data/coverage.toml) | The acceptance hash each story had when the test-data spec last covered it. A story that no longer matches is stale until the next chunk start. Written by the tool, not by hand. |
| [plugins/uplink/design/screens.md](plugins/uplink/design/screens.md) | Gmail frames, mapped to `GM-` stories. |
| [plugins/downlink/overview.md](plugins/downlink/overview.md) | Downlink, the data requests plugin: purpose, phases, the overview, what it keeps, scope, and what is later. |
| [plugins/downlink/user-stories.md](plugins/downlink/user-stories.md) | `DR-` stories, grouped by block. |
| [plugins/downlink/user-flows.md](plugins/downlink/user-flows.md) | Mermaid flows per block, and the hand-over from Uplink. |
| [plugins/downlink/design/screens.md](plugins/downlink/design/screens.md) | Downlink frames, mapped to `DR-` stories. |
| [plugins/downlink/architecture.md](plugins/downlink/architecture.md) | Step 3: storage, dates and deadlines, law data, the company list, sending without sending, the hand-over. |
| [plugins/downlink/test-data/README.md](plugins/downlink/test-data/README.md) | Step 3: the Downlink test-data folder, written blind from the stories and flows. One file per flow area holds its rules, datasets, fixtures, journey states, and gaps; `core.md` holds the shared rules and personas, and the README the area index. |
| [plugins/downlink/test-data/core.md](plugins/downlink/test-data/core.md) | Downlink test-data rules every area shares, and the sources, personas, and size profiles. |
| [plugins/downlink/test-data/formats.md](plugins/downlink/test-data/formats.md) | Downlink test-data rules for the input and output formats. |
| [plugins/downlink/test-data/ask.md](plugins/downlink/test-data/ask.md) | Downlink test data for Ask: D6, D7, with their rules, fixtures, and states. |
| [plugins/downlink/test-data/assistant.md](plugins/downlink/test-data/assistant.md) | Downlink test data for Optional AI: D15, D16, with their rules, fixtures, and states. |
| [plugins/downlink/test-data/follow-up.md](plugins/downlink/test-data/follow-up.md) | Downlink test data for Follow up: D10, D11, with their rules, fixtures, and states. |
| [plugins/downlink/test-data/prepare.md](plugins/downlink/test-data/prepare.md) | Downlink test data for Prepare, Hand-over from Uplink: D1, D2, D3, D4, D5, with their rules, fixtures, and states. |
| [plugins/downlink/test-data/records.md](plugins/downlink/test-data/records.md) | Downlink test data for Records: D13, D14, with their rules, fixtures, and states. |
| [plugins/downlink/test-data/wait.md](plugins/downlink/test-data/wait.md) | Downlink test data for Overview, Wait: D8, D9, D12, with their rules, fixtures, and states. |
| [plugins/downlink/test-data/coverage.toml](plugins/downlink/test-data/coverage.toml) | The acceptance hash each story had when the test-data spec last covered it. A story that no longer matches is stale until the next chunk start. Written by the tool, not by hand. |

## Adding something

Follow [workflow/writing-docs.md](workflow/writing-docs.md) for a new plugin's files. Then add a row in this index, a row in the build order's Areas table, and the area's own file in `log/build-order/`. Do not retell the change here.
