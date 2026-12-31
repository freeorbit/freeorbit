# Freeorbit docs

Freeorbit is a desktop app for leaving a service you depend on, one plugin at a time. The first plugin is Uplink: a single journey from "my life is on this address" to a new provider, with every linked account updated along the way.

Stories and flows are Step 1. The design frames are Step 2, HTML files in [design/frames](design/frames) rendered to PNGs in [design/review](design/review). Architecture and the tech stack are Step 3. Implementation is Step 4.

## Status

Where each area stands is in [log/build-order.md](log/build-order.md): one row per area in the table under [Areas](log/build-order.md#areas), and each unfinished chunk under [Chunks](log/build-order.md#chunks). `pnpm doc:facts` prints both.

## Words we use

<!-- wf:index words -->
| Word | Meaning |
| --- | --- |
| Area | One part of the product with its own stories, such as the app or a plugin. Each area goes through the four steps on its own. |
| Step | One of the four steps: stories and flows, frames, architecture, implementation. |
| Story | One thing a user wants, with an ID of its area's prefix and a number, and acceptance lines that are the test. |
| Chunk | One small piece of the build in Step 4: a few whole stories, built, tested, reviewed, and committed together, with an id such as CH-01, a title, and a role. |
| Track | How much ceremony a change gets: quick, chunk, or area, from `wf ready` and `wf done`. |
| Journey | One user's path through a plugin, which can be paused for days. |
| Phase | One stage of a plugin's journey, such as Assess in Uplink or Wait in Downlink. |
<!-- /wf:index words -->

## Workflow

The workflow kit's docs, synced by `npx wf docs sync`:

<!-- wf:index workflow -->
| Doc | What it holds |
| --- | --- |
| [workflow/ai-tools.md](workflow/ai-tools.md) | Shared Claude Code and OpenCode instructions, skills, generated agents, command adapters, and local handoffs. |
| [workflow/asking.md](workflow/asking.md) | When an agent asks the role that owns a choice before making it, when it does not, and how it asks. |
| [workflow/branches.md](workflow/branches.md) | Branch names, pull requests, squash merges, and the hooks that keep work off the base branch. |
| [workflow/build-order.md](workflow/build-order.md) | How an area's build order is made and kept: chunks, the rules for their order, and each status word. |
| [workflow/code-standards.md](workflow/code-standards.md) | The rules code is written and reviewed against, and the severity scale. It grows only by findings the reviewer accepts. |
| [workflow/data-standards.md](workflow/data-standards.md) | The data rules for schemas, migrations, and data models: names, keys, types, integrity, lifecycle, and the project's own database's conventions. |
| [workflow/efficiency.md](workflow/efficiency.md) | The efficiency hypothesis and how it is tested. |
| [workflow/four-steps.md](workflow/four-steps.md) | The four steps for each area, the tracks, chunk start and end, and the check of stories against frames. |
| [workflow/ids.md](workflow/ids.md) | Every ID the workflow makes, its pattern, and where it is defined; npx wf id finds one. |
| [workflow/overview.md](workflow/overview.md) | How the plugin and its features, the wf command, the docs, GitHub, the app, and the client board fit together, with diagrams. Start here. |
| [workflow/performance-standards.md](workflow/performance-standards.md) | The performance rules for hot paths: work and data, databases, calls to other services, screens, and shipping, with their sources. |
| [workflow/project-kinds.md](workflow/project-kinds.md) | The project kinds (app, domain product, data pipeline, integration, catalog), Step 0 source analysis, outside registers, and packs. |
| [workflow/releasing.md](workflow/releasing.md) | Release lines, versions, release notes, and tags, from a bump to a published release. |
| [workflow/test-data-formats.md](workflow/test-data-formats.md) | The shapes of an area's test-data folder: page-sized files, the rules table and its categories, risk tiers, edge cases, states, and gaps. |
| [workflow/test-data-process.md](workflow/test-data-process.md) | Building and testing with synthetic data: a blind designer writes the spec, one generator makes it, and a test fails when they drift. |
| [workflow/tools.md](workflow/tools.md) | Every outside program the workflow and the project need, why, what breaks without it, and what an agent does when one is missing. |
| [workflow/writing-docs.md](workflow/writing-docs.md) | Story and flow formats, IDs, table cells, and the files a new area gets. |
| [workflow/config.md](workflow/config.md) | Every setting in .workflow/config.json: what it does, its default, and why. Generated from the kit. |
| [workflow/languages/rust.md](workflow/languages/rust.md) | Rust standards: the rules that sharpen the generic ones, for the files review.languages names. |
| [workflow/languages/typescript.md](workflow/languages/typescript.md) | TypeScript standards: the rules that sharpen the generic ones, for the files review.languages names. |
| [workflow/languages/react.md](workflow/languages/react.md) | React standards: the rules that sharpen the generic ones, for the files review.languages names. |
| [workflow/languages/shell.md](workflow/languages/shell.md) | Shell standards: the rules that sharpen the generic ones, for the files review.languages names. |
<!-- /wf:index workflow -->

This project's own:

| Doc | What it holds |
| --- | --- |
| [workflow/development.md](workflow/development.md) | Step 4: prerequisites, running the app, the checks, agent testing, generated bindings, and adding a built-in plugin. |
| [workflow/testing-by-hand.md](workflow/testing-by-hand.md) | How to open the app yourself at a test scenario with `pnpm try`, and where the test archives and fixtures are. |
| [workflow/test-data-lean.md](workflow/test-data-lean.md) | How much test data Freeorbit keeps and why (D-WF-101): guards only against a leak or a loss; the test-data designer reads it on every run. |
| [design/frames.md](design/frames.md) | The HTML design frames, the shared pieces and shell, one folder per area, the rendered PNGs, and each area's storyboard. |
| [design/design-system.md](design/design-system.md) | The rules for every look: how screens are organized, every window size, tokens, type and color rules, the contrast bar, icons, what each piece holds, states, motion, and accessibility. |
| [design/pieces/controls.md](design/pieces/controls.md) | The ui-kit's controls: Button, Field, SearchField, Select, Choice, Switch, DateField, and FormRow, with their forms, sizes, tokens, and keys. |
| [design/pieces/feedback.md](design/pieces/feedback.md) | Status, Pill, Progress, HelpStrip, ErrorLine, and ConfirmDialog: their forms and tokens. |
| [design/pieces/content.md](design/pieces/content.md) | Icon, the list rows and groups, OverviewBlock, Guide, GuideTabs, Reply, and the small labels. |
| [design/pieces/layout.md](design/pieces/layout.md) | PageHeader, PageTabs, Box, GroupBox, ListDetail, the split panes, PartLayout, and the grids. |
| [design/pieces/shell.md](design/pieces/shell.md) | The sidebar, the status bar, and the assistant button and panel, drawn in the app's shell. |
| [design/states.md](design/states.md) | How each piece is drawn at hover, focus, selected, disabled, and refused, and what moves. |
| [design/spacing.md](design/spacing.md) | Which space token goes between what, each box's padding, and the window's fixed sizes. |
| [design/gaps.md](design/gaps.md) | The gap register: where the design system, the ui-kit, and the frames disagree, and what is not specified. |
| [design/brand.md](design/brand.md) | The name, the plugin family, the app icon, the voice, and what the brand has not decided. |
| [design/icons.md](design/icons.md) | Every icon the app draws, by concept, with its meaning and color: the set, and what is open before it is locked. |
| [design/looks/breeze.md](design/looks/breeze.md) | The Breeze look, the default: its typeface and sizes, theme colors and measured contrast, corners, depth, icons, and how it draws each piece. |
| [design/looks/freeorbit.md](design/looks/freeorbit.md) | The Freeorbit look, Nebula (D-DS-200): colours, the sky, glass panels, contrast, type, shape, icons, and motion. Not built yet: the app and site draw Deep orbit until then. |
| [design/theming.md](design/theming.md) | Looks, themes, and preferences: the token tiers, who reads what, and which values must be tokens. |

## Logs

Append-only records that grow every chunk. Never read one whole: `pnpm doc:find <ID, date, or heading>` prints just that entry, and grep finds a word inside one. `pnpm doc:facts` prints where things stand.

<!-- wf:index logs -->
| Doc | What it holds |
| --- | --- |
| [log/build-order.md](log/build-order.md) | Each area's step status, and the chunks not finished yet, by where they stand. |
| [log/build-order/app.md](log/build-order/app.md) | The app area's chunk notes: what a chunk row holds that its row has no room for. |
| [log/build-order/uplink.md](log/build-order/uplink.md) | The uplink area's chunk notes: what a chunk row holds that its row has no room for. |
| [log/build-order/downlink.md](log/build-order/downlink.md) | The downlink area's chunk notes: what a chunk row holds that its row has no room for. |
| [log/build-order/crosslink.md](log/build-order/crosslink.md) | The crosslink area's chunk notes: what a chunk row holds that its row has no room for. |
| [log/open-questions.md](log/open-questions.md) | Every question not settled yet, under the chunk it blocks. |
| [log/questions-resolved.md](log/questions-resolved.md) | Open questions that are settled, with the date, so the reason behind a chunk is not lost. |
| [log/chunks-done.md](log/chunks-done.md) | Every finished chunk, with what it delivered. |
| [log/review/findings.md](log/review/findings.md) | The review's findings from before v2.36.0. Newer ones are in `log/review/reviews/`, one file per pull request; `npx wf ledger summary` puts all in one page. |
| [log/review/closed.md](log/review/closed.md) | One row per closed review finding, linking to its details in `log/review/closed/`, one file per week; look a finding up by its ID. |
| [log/e2e-runs.md](log/e2e-runs.md) | One row per end-to-end test run, with what it found after replay, to judge whether it earns its cost. |
| [log/troubleshooting.md](log/troubleshooting.md) | Every issue that took real debugging, with the symptom, cause, and fix. Search it before debugging a symptom. |
| [log/efficiency-log.md](log/efficiency-log.md) | Real wasted effort, who corrected it, the change made, and whether it held. |
| [log/decisions/app.md](log/decisions/app.md) | Decisions for the app area, `D-APP-`, newest on top. |
| [log/decisions/uplink.md](log/decisions/uplink.md) | Decisions for the uplink area, `D-GM-`, newest on top. |
| [log/decisions/downlink.md](log/decisions/downlink.md) | Decisions for the downlink area, `D-DR-`, newest on top. |
| [log/decisions/crosslink.md](log/decisions/crosslink.md) | Decisions for the crosslink area, `D-PW-`, newest on top. |
| [log/decisions/stack.md](log/decisions/stack.md) | Decisions about stack, `D-ST-`, newest on top. Superseded ones are in `log/decisions-closed/`. |
| [log/decisions/design.md](log/decisions/design.md) | Decisions about design, `D-DS-`, newest on top. Superseded ones are in `log/decisions-closed/`. |
| [log/decisions/workflow.md](log/decisions/workflow.md) | Decisions about workflow, `D-WF-`, newest on top. Superseded ones are in `log/decisions-closed/`. |
<!-- /wf:index logs -->

The efficiency log's rows whose change held or was dropped are in [log/efficiency-log-archive.md](log/efficiency-log-archive.md), moved there at a check.

## Research

| Doc | What it holds |
| --- | --- |
| [research/deepseek-degoogle-gmail-migration.md](research/deepseek-degoogle-gmail-migration.md) | Raw chat export from 2026-10-27. Do not append to it. |
| [research/service-importance.md](research/service-importance.md) | One real mailbox's scan, counts only: why services fell to Unsorted, and the importance score that orders them (D-GM-186 to D-GM-190). |
| [research/guide-coverage.md](research/guide-coverage.md) | Guide coverage before going public, 2026-12-02: why the guides look empty, services by category and country, safe authoring, and the UI options (D-GM-227 to D-GM-230). |
| [research/icon-colors.md](research/icon-colors.md) | Colors for the row icons, 2026-11-26: KDE Breeze's rule, measured contrast, and four options for CH-43. |
| [research/launch-prep.md](research/launch-prep.md) | Going public, 2026-11-28: licence options, the README, funding platforms and grants, a scripted promo video, and the website and update host. |
| [research/launch-channels.md](research/launch-channels.md) | Launch channels, 2026-12-04: where to show Freeorbit to users and contributors under 2026's AI rules, readiness for contributors, a posting order, and paid options kept for later. |
| [research/launch-direction.md](research/launch-direction.md) | Launch direction, 2026-11-28: how comparable apps' websites and videos show the app, for the website and videos. |
| [research/look-directions.md](research/look-directions.md) | Look directions, 2026-12-05: why Deep orbit read as generated, five space-inspired options declined, and the Nebula refinement Ken approved, with its stylesheet and checks. |
| [research/motion.md](research/motion.md) | Motion, 2026-11-29: what design systems, accessibility rules, and Tauri's webviews say about animation, with patterns and a scale for the Freeorbit look. |
| [research/title-bar.md](research/title-bar.md) | Title bar, 2026-11-29: drawing the app's own title bar in Tauri 2, what Linux, Windows, and macOS keep or lose, and what other apps do. |
| [research/landscape.md](research/landscape.md) | Existing tools and providers, and the gap they leave. |
| [research/naming.md](research/naming.md) | How naming works, why "Freeorbit" should change, name directions with collision checks, and how plugins are named. |
| [research/theming-analysis.md](research/theming-analysis.md) | What a look could not reach in the UI on 2026-11-08, and the suggested token tiers and rules for looks and themes. |
| [research/next-plugin.md](research/next-plugin.md) | Candidate concepts for the second plugin, compared against the vision. |
| [research/passwords-plugin.md](research/passwords-plugin.md) | Moving passwords and two-factor codes out of browsers and vendor apps: export formats, managers, removal, risks, and a proposed name, journey, and pre-Step 1 checklist. |
| [research/macos.md](research/macos.md) | What a macOS release would take, 2026-12-09: what is ready, the build, signing, update feed, local assistant, and Mac-only checks, and its rough size (D-APP-006, Q-154). |
| [research/roadmap.md](research/roadmap.md) | Candidates for the public roadmap, 2026-11-29: shipped, launch, planned, ranked plugin ideas, and what it must not say (CH-68). |
| [research/data-requests.md](research/data-requests.md) | The rights, deadlines, and existing tools behind the Data requests plugin, and the questions they raise for its Step 1. |
| [research/legal-reading.md](research/legal-reading.md) | Legal reading of Downlink, 2026-12-06: its letters, deadline rules, and regulators checked against GDPR, 1182/71, the EDPB, the UK GDPR after the DUAA, and the ICO (Q-079, Q-081). |
| [research/repeated-words.md](research/repeated-words.md) | Words the frames repeat, 2026-11-26: which an icon could carry, which can go, and which keep their words. |
| [research/workflow-kit-project-kinds.md](research/workflow-kit-project-kinds.md) | Suggestions for the workflow kit: project kinds, a three-way split of test-data work, categorised rules, tables for edge cases, and what the Guides tab pilot found. |

## App

| Doc | What it holds |
| --- | --- |
| [app/overview.md](app/overview.md) | What the app shell is, who it is for, its parts, and what comes in from outside; the test-data designer reads it. |
| [app/vision.md](app/vision.md) | Problem, goals, non-goals, principles. |
| [app/ideas.md](app/ideas.md) | Plugin model, optional AI, privacy, platforms, and the later plugin backlog. |
| [app/personas.md](app/personas.md) | The everyday user and the power user. |
| [app/user-stories.md](app/user-stories.md) | `APP-` stories with acceptance criteria. |
| [app/story-changes.md](app/story-changes.md) | When each `APP-` acceptance line was added or changed, and its decision. |
| [app/user-flows.md](app/user-flows.md) | Mermaid flows for the app shell. |
| [app/architecture.md](app/architecture.md) | Step 3: stack, plugin API and manifest, commands and permissions, jobs, data, backup, updates, the optional assistant. |
| [app/data-model.md](app/data-model.md) | Step 3: what core keeps in `app.sqlite`: settings, plugins and what they were allowed, journeys, files and hosts, jobs. |
| [app/threat-model.md](app/threat-model.md) | What is protected, from whom, where trust changes, what is out of scope, and known gaps. |
| [app/hot-paths.md](app/hot-paths.md) | Where the product spends its time: budgets, how large the data gets, each hot path with its files, and known costs. |
| [app/desktop-checklist.md](app/desktop-checklist.md) | The one-time hands-on pass on GNOME and Windows before the first public release, in VMs. |
| [app/media-capture.md](app/media-capture.md) | The capture script: the shot list, the hidden display, and re-shooting media/ for the README, site, and video. |
| [app/launch-direction.md](app/launch-direction.md) | What the README, website, and videos say and show: the headline, the landing page's sections, and the hero loop's and explainer's scenes, each picture named in media/shots.json. |
| [app/website.md](app/website.md) | freeorbit.org: where its source lives, its pages, its rules, and how a merge builds and publishes it beside the update feed. |
| [app/roadmap.md](app/roadmap.md) | The public roadmap, with no dates: Done, Now, Next, Later, and Ideas, which freeorbit.org shows as written, and their sources (D-APP-136). |
| [app/app-testing.md](app/app-testing.md) | Freeorbit's part of agent app testing: checks, build, scenarios, test services, and stubs, read by the kit's `app-testing` skill. |
| [app/project-structure.md](app/project-structure.md) | Step 3: the repo layout level by level, and the dependency rules between levels. |
| [app/test-data/README.md](app/test-data/README.md) | Step 3: the App test-data folder, written blind from the overview, stories, and flows, with the index of its flow areas. |
| [app/test-data/core.md](app/test-data/core.md) | App test-data rules every area shares: never sent or stored, data markers, stand-ins, state, time, workspaces, trust, and shipping. |
| [app/test-data/formats.md](app/test-data/formats.md) | App test-data rules for the input and output formats and the stand-ins' public shapes. |
| [app/test-data/shared/README.md](app/test-data/shared/README.md) | App test data every flow area shares: sources, personas, and size profiles. |
| [app/test-data/glossary.md](app/test-data/glossary.md) | Plain meanings of the words the App test-data rows use, shown at the top of the owner's review page. |
| [app/test-data/launch.md](app/test-data/launch.md) | App test data for first run and resuming a paused journey: DS-APP-1. |
| [app/test-data/plugins.md](app/test-data/plugins.md) | App test data for the plugin catalog: browse, install, turn off, uninstall, delete data: DS-APP-2. |
| [app/test-data/workspace.md](app/test-data/workspace.md) | App test data for the plugin workspace: step help, guides, and hand-overs: DS-APP-3. |
| [app/test-data/ai-setup.md](app/test-data/ai-setup.md) | App test data for turning AI on: local models and cloud models: DS-APP-5. |
| [app/test-data/assistant.md](app/test-data/assistant.md) | App test data for the assistant beside a plugin: context and model choice: DS-APP-6. |
| [app/test-data/tools.md](app/test-data/tools.md) | App test data for tool servers and a plugin's tool lines: DS-APP-7. |
| [app/test-data/updates.md](app/test-data/updates.md) | App test data for app and plugin updates: DS-APP-8. |
| [app/test-data/backup.md](app/test-data/backup.md) | App test data for backup and restore: DS-APP-9. |
| [app/test-data/settings.md](app/test-data/settings.md) | App test data for the storage location and Advanced settings: DS-APP-10. |
| [app/test-data/appearance.md](app/test-data/appearance.md) | App test data for appearance and window fit: DS-APP-11. |
| [app/test-data/release.md](app/test-data/release.md) | App test data for building, signing, staging, and publishing a release: DS-APP-12. |
| [app/test-data/coverage.toml](app/test-data/coverage.toml) | Each story's acceptance hash when the spec last covered it.<br>• A story that no longer matches is stale until the next chunk start<br>• Written by the tool, not by hand |
| [app/design/screens.md](app/design/screens.md) | App frames, mapped to `APP-` stories. |

## Plugins

| Doc | What it holds |
| --- | --- |
| [plugins/uplink/overview.md](plugins/uplink/overview.md) | Purpose, phases, scope, and what is explicitly later. |
| [plugins/uplink/user-stories.md](plugins/uplink/user-stories.md) | `GM-` stories, grouped by phase. |
| [plugins/uplink/story-changes.md](plugins/uplink/story-changes.md) | When each `GM-` acceptance line was added or changed, and its decision. |
| [plugins/uplink/user-flows.md](plugins/uplink/user-flows.md) | Mermaid flows per phase. |
| [plugins/uplink/architecture.md](plugins/uplink/architecture.md) | Step 3: Takeout and IMAP, writing to each provider, scan, catalog, monitor. |
| [plugins/uplink/data-model.md](plugins/uplink/data-model.md) | Step 3: what Uplink keeps in its `plugin.sqlite`: its eight parts, indexes, sensitive fields, and what deletes each. |
| [plugins/uplink/data-model/journey-and-provider.md](plugins/uplink/data-model/journey-and-provider.md) | Uplink's model, Journey and provider part: the journey row, the provider picked, the new address. |
| [plugins/uplink/data-model/archive-read.md](plugins/uplink/data-model/archive-read.md) | Uplink's model, Archive read part: the Takeout files chosen and what reading them found. |
| [plugins/uplink/data-model/gmail-imap.md](plugins/uplink/data-model/gmail-imap.md) | Uplink's model, Gmail over IMAP part: the login, its folders, and each message's labels. |
| [plugins/uplink/data-model/checklist.md](plugins/uplink/data-model/checklist.md) | Uplink's model, Checklist part: the service root, its scan facts, and what the user set. |
| [plugins/uplink/data-model/guides.md](plugins/uplink/data-model/guides.md) | Uplink's model, Guides part: guide runs, found and checked guides, flags, and ticks. |
| [plugins/uplink/data-model/move.md](plugins/uplink/data-model/move.md) | Uplink's model, Move part: saves, the IMAP copy, counts checked, and the review. |
| [plugins/uplink/data-model/tell.md](plugins/uplink/data-model/tell.md) | Uplink's model, Tell part: who to tell, the message, and each result. |
| [plugins/uplink/data-model/finish.md](plugins/uplink/data-model/finish.md) | Uplink's model, Finish part: the mailbox watch, the final backup, and Gmail's retirement. |
| [plugins/uplink/test-data/README.md](plugins/uplink/test-data/README.md) | Step 3: the Uplink test-data folder, written blind from stories and flows.<br>• One file per flow area: rules, datasets, fixtures, journey states, gaps<br>• `core.md` holds shared rules and personas; the README indexes the areas |
| [plugins/uplink/test-data/core.md](plugins/uplink/test-data/core.md) | Uplink test-data rules every area shares, and the sources, personas, and size profiles. |
| [plugins/uplink/test-data/shared/README.md](plugins/uplink/test-data/shared/README.md) | Uplink test data every flow area shares: sources, personas, size profiles, the new-provider stand-ins (DS-GM-39), and shared journey states. |
| [plugins/uplink/test-data/formats.md](plugins/uplink/test-data/formats.md) | Uplink test-data rules for the input and output formats. |
| [plugins/uplink/test-data/assess/README.md](plugins/uplink/test-data/assess/README.md) | Uplink test data for Assess and Advanced options (own domain, the IMAP door): DS-GM-27 and DS-GM-28, a folder of one-screen files. |
| [plugins/uplink/test-data/assistant.md](plugins/uplink/test-data/assistant.md) | Uplink test data for Optional assistant: DS-GM-24 and the Claude path, one file. |
| [plugins/uplink/test-data/suggest.md](plugins/uplink/test-data/suggest.md) | Uplink test data for Suggest categories (GM-42): its rule, scripts, classes, fixtures, and states. |
| [plugins/uplink/test-data/discover/README.md](plugins/uplink/test-data/discover/README.md) | Uplink test data for Discover and categorize: the scan, categories, the score, and one row per company, in a folder with data.md and cases.md. |
| [plugins/uplink/test-data/notify.md](plugins/uplink/test-data/notify.md) | Uplink test data for Notify contacts: DS-GM-36 and its states. |
| [plugins/uplink/test-data/forwarding.md](plugins/uplink/test-data/forwarding.md) | Uplink test data for Forwarding and filters: DS-GM-35, a folder of one-screen files. |
| [plugins/uplink/test-data/updates/README.md](plugins/uplink/test-data/updates/README.md) | Uplink test data for Guided account updates: the checklist, task tabs, own guides, the export, and Send to Downlink (DS-GM-23), a folder of one-screen files. |
| [plugins/uplink/test-data/guides-tab/](plugins/uplink/test-data/guides-tab/README.md) | Uplink test data for the Guides tab (Find guides in bulk) and the Shipping list (GM-41). |
| [plugins/uplink/test-data/move/README.md](plugins/uplink/test-data/move/README.md) | Uplink test data for Move mail, contacts, and calendar: DS-GM-32, a folder of one-screen files. |
| [plugins/uplink/test-data/provider.md](plugins/uplink/test-data/provider.md) | Uplink test data for Choose a provider and Set up: DS-GM-30. |
| [plugins/uplink/test-data/retire/README.md](plugins/uplink/test-data/retire/README.md) | Uplink test data for Monitor stragglers and Retire Gmail, a folder of one-screen files. |
| [plugins/uplink/test-data/coverage.toml](plugins/uplink/test-data/coverage.toml) | Each story's acceptance hash when the spec last covered it.<br>• A story that no longer matches is stale until the next chunk start<br>• Written by the tool, not by hand |
| [plugins/uplink/design/screens.md](plugins/uplink/design/screens.md) | Gmail frames, mapped to `GM-` stories. |
| [plugins/downlink/overview.md](plugins/downlink/overview.md) | Downlink, the data requests plugin: purpose, phases, the overview, what it keeps, scope, and what is later. |
| [plugins/downlink/user-stories.md](plugins/downlink/user-stories.md) | `DR-` stories, grouped by block. |
| [plugins/downlink/story-changes.md](plugins/downlink/story-changes.md) | When each `DR-` acceptance line was added or changed, and its decision. |
| [plugins/downlink/user-flows.md](plugins/downlink/user-flows.md) | Mermaid flows per block, and the hand-over from Uplink. |
| [plugins/downlink/data-model.md](plugins/downlink/data-model.md) | Step 3: what Downlink keeps in its `plugin.sqlite`: residence, companies and their domains, requests with their rights and events. |
| [plugins/downlink/design/screens.md](plugins/downlink/design/screens.md) | Downlink frames, mapped to `DR-` stories. |
| [plugins/downlink/architecture.md](plugins/downlink/architecture.md) | Step 3: storage, dates and deadlines, law data, the company list, sending without sending, the hand-over. |
| [plugins/downlink/test-data/README.md](plugins/downlink/test-data/README.md) | Step 3: the Downlink test-data folder, written blind from stories and flows.<br>• One file per flow area: rules, datasets, fixtures, journey states, gaps<br>• `core.md` holds shared rules and personas; the README indexes the areas |
| [plugins/downlink/test-data/core.md](plugins/downlink/test-data/core.md) | Downlink test-data rules every area shares: never sent or stored, data markers, stand-ins, and time. |
| [plugins/downlink/test-data/shared/README.md](plugins/downlink/test-data/shared/README.md) | Downlink test data every flow area shares: the rest of the shared rules, sources, personas, the test company list, size profiles, and shared states. |
| [plugins/downlink/test-data/formats.md](plugins/downlink/test-data/formats.md) | Downlink test-data rules for the input and output formats. |
| [plugins/downlink/test-data/overview.md](plugins/downlink/test-data/overview.md) | Downlink test data for Overview: DS-DR-17, a folder of one-screen files. |
| [plugins/downlink/test-data/prepare.md](plugins/downlink/test-data/prepare.md) | Downlink test data for Prepare: DS-DR-19, one file. |
| [plugins/downlink/test-data/hand-over.md](plugins/downlink/test-data/hand-over.md) | Downlink test data for Hand-over from Uplink: DS-DR-22, a folder of one-screen files. |
| [plugins/downlink/test-data/ask.md](plugins/downlink/test-data/ask.md) | Downlink test data for Ask: DS-DR-23, one file. |
| [plugins/downlink/test-data/wait.md](plugins/downlink/test-data/wait.md) | Downlink test data for Wait: DS-DR-25. |
| [plugins/downlink/test-data/follow-up.md](plugins/downlink/test-data/follow-up.md) | Downlink test data for Follow up: DS-DR-28, one file. |
| [plugins/downlink/test-data/records.md](plugins/downlink/test-data/records.md) | Downlink test data for Records: DS-DR-30, one file. |
| [plugins/downlink/test-data/optional-ai/README.md](plugins/downlink/test-data/optional-ai/README.md) | Downlink test data for Optional AI: DS-DR-32, a folder of one-screen files. |
| [plugins/downlink/test-data/coverage.toml](plugins/downlink/test-data/coverage.toml) | Each story's acceptance hash when the spec last covered it.<br>• A story that no longer matches is stale until the next chunk start<br>• Written by the tool, not by hand |
| [plugins/crosslink/overview.md](plugins/crosslink/overview.md) | Crosslink, the passwords and two-factor plugin: purpose, phases, the overview, what it keeps, scope, and what is later. |
| [plugins/crosslink/user-stories.md](plugins/crosslink/user-stories.md) | `PW-` stories, grouped by block. |
| [plugins/crosslink/story-changes.md](plugins/crosslink/story-changes.md) | When each `PW-` acceptance line was added or changed, and its decision. |
| [plugins/crosslink/user-flows.md](plugins/crosslink/user-flows.md) | Mermaid flows per block: a browser's move, two-factor codes, clean up, and Strengthen. |
| [plugins/crosslink/design/screens.md](plugins/crosslink/design/screens.md) | Crosslink frames, mapped to `PW-` stories, from Step 2. |
| [plugins/crosslink/architecture.md](plugins/crosslink/architecture.md) | Step 3: sources and gates, reading an export without keeping a password, deleting it, shipped data, Strengthen, the hand-over. |
| [plugins/crosslink/data-model.md](plugins/crosslink/data-model.md) | Step 3: what Crosslink keeps in its `plugin.sqlite`: sources and steps, code accounts, sites, groups, and tasks. |
| [plugins/crosslink/test-data/README.md](plugins/crosslink/test-data/README.md) | Step 3: the Crosslink test-data folder, written blind from stories and flows; the README indexes its flow areas. |
| [plugins/crosslink/test-data/core.md](plugins/crosslink/test-data/core.md) | Crosslink test-data rules every area shares, with sources, personas, and size profiles. |
| [plugins/crosslink/test-data/formats.md](plugins/crosslink/test-data/formats.md) | Crosslink test-data rules for the export formats, and their input classes. |
| [plugins/crosslink/test-data/glossary.md](plugins/crosslink/test-data/glossary.md) | Plain meanings of the Crosslink test-data words. |
| [plugins/crosslink/test-data/prepare.md](plugins/crosslink/test-data/prepare.md) | Crosslink test data for Overview and Prepare: fixtures, journey states, gaps. |
| [plugins/crosslink/test-data/move.md](plugins/crosslink/test-data/move.md) | Crosslink test data for a browser's move: DS-PW-01, fixtures, journey states, gaps. |
| [plugins/crosslink/test-data/codes.md](plugins/crosslink/test-data/codes.md) | Crosslink test data for two-factor codes: journey states. |

## Adding something

Follow [workflow/writing-docs.md](workflow/writing-docs.md) for a new plugin's files. Then add a row in this index, a row in the build order's Areas table, and the area's own file in `log/build-order/`. Do not retell the change here.
