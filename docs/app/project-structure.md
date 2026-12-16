# Project structure

The repo layout Step 4 builds, level by level: what lives at each level, what it may depend on, and what it must not do. The architecture behind it is in [architecture.md](architecture.md).

The skeleton was built in Step 4, chunk 1. The JavaScript workspace tool is pnpm. How to run and check it is in [development.md](../workflow/development.md).

## Tree

```text
freeorbit/
  Cargo.toml              Rust workspace: lists every crate
  package.json            Root scripts: dev, build, typecheck, tauri, try, ai:sync, ai:check
  pnpm-workspace.yaml     JS workspace: apps/*, packages/*, plugins/*/ui, site
  tsconfig.base.json      TypeScript settings every UI package extends
  deny.toml               Licences and sources cargo-deny allows
  rustfmt.toml            Rust formatting
  README.md
  CHANGELOG.md            Release notes for users, one section per version
  LICENSE                 The GPL-3.0 text, for most of the code
  LICENSES/               Each licence's text, and the plugin exception
  COPYING.md              Which licence each folder is under; REUSE.toml says the same for tools
  CONTRIBUTING.md         How to contribute, and the DCO sign-off
  TRADEMARK.md            How the Freeorbit name may be used
  SECURITY.md             How to report a vulnerability
  CODE_OF_CONDUCT.md      The Contributor Covenant, and where to report
  .github/workflows/      Release build on a tag, the sign-and-stage run started by hand, publishing, the site's build, and the DCO check on fork pull requests
  .github/ISSUE_TEMPLATE/ Bug, idea, and data issue forms
  .github/FUNDING.yml     The donation platforms
  docs/                   Steps 1 to 3: stories, flows, design, architecture
  media/                  Shots and clips of the real app for the README, site, and video, and shots.json, their list
  site/                   freeorbit.org's source, in Astro: pages, the Freeorbit look's tokens, and the site's one script; it reads the app's own lists (D-APP-132)
  AGENTS.md               Shared Claude Code and OpenCode rules for this repo
  CLAUDE.md               Imports AGENTS.md for Claude Code
  .claude/                Canonical agent skills and subagents for this repo
  .opencode/              Generated OpenCode agents and selected command adapters
  apps/
    desktop/
      src-tauri/          Tauri entry: window, config, capabilities, command wiring
      src/                React shell: sidebar, catalog, settings, status bar, assistant panel
  crates/
    core/                 Storage, permissions, jobs, secrets, backup, updates, model runner
      migrations/         The app database's schema, one NNNN-name.sql per step
    build-lists/          What a build.rs uses to put a folder's files into the binary
    builtin-plugins/      The one list of built-in plugin backends, for the shell and the test data
    plugin-api/           Plugin trait, manifest types, steps, the context a plugin is given
  packages/
    ui-kit/               Shared React pieces by role (controls, layout, content, feedback) and the design tokens
    plugin-client/        Generated command types and calls, and what every page repeats
  plugins/
    uplink/
      manifest.toml       Hosts, accounts, storage, optional AI actions, story prefix
      backend/            Rust crate, grouped by job (see below)
        migrations/       The plugin database's schema, one NNNN-name.sql per step
      ui/                 React package, with pages grouped by journey part
      data/               Provider list, and one catalog file per service
      testdata/           Uplink's test data, never shipped (D-APP-184)
        generator/        Rust crate: the seeded generator, model script, and scenarios
        fixtures/         Committed edge fixtures the generator writes. Data only, no code
        scenario-tests/   Test-only Rust crate: Uplink's behaviour tests on its test data
    downlink/
      testdata/           Downlink's test data, in the same three parts
      tools/companies/    Imports datarequests.org's records into the company list. Not shipped
    crosslink/            In debug builds only until CH-103 (D-PW-037)
      data/               The managers, the authenticators, and one file per guide
      testdata/           Crosslink's test data: its generator and scenarios
  testdata/               Test data shared by the app and every plugin, never shipped (D-APP-187)
    base/                 Rust crate: the stand-ins, GreenMail, the scenario cache, and the shared types
    app/                  Rust crate: the app's own states, the shell scenarios, and the list of every plugin's test data
  tools/                  Tools for the whole repo
    site/                 Puts the built site into the site repo, keeping CNAME and the update feed
    testdata-cli/         Rust crate: the freeorbit-testdata tool, its wf hooks, and the scenario picker
    design/               Renders the design frames, checks them, and writes the icon sheet
    release/              Version bump and check, and the update feed writer
    capture/              Shoots media/ from the real app on a hidden display, and joins it into the videos
    check/                Scripts the checks run, such as the touched packages' Rust tests
    workflow/             Updates the workflow kit to a new tag
    searxng/              A web search tool server in Docker for testing by hand, started by pnpm dev
  fuzz/                   Fuzz targets for the readers that take outside files, in a workspace of their own
```

## Each level

### Repo root

Workspace files, the README, `docs/`, `AGENTS.md`, the `CLAUDE.md` shim, `.claude/`, and `.opencode/`. No app code lives at the root. `Cargo.toml` lists the Rust crates and pins their versions. `pnpm-workspace.yaml` lists the UI packages, and `package.json` holds the root scripts. `.gitleaks.toml` and `.gitleaksignore` let the secret scan pass the synthetic `DLPH-*-CANARY-*` test values. The shared agent configuration is described in [ai-tools.md](../workflow/ai-tools.md).

### `apps/desktop`

The one program the user installs.

- `src-tauri` is the Tauri entry. It stays thin. No migration logic lives here.
  - It opens the window, loads config and Tauri capabilities, and opens the core with the built-in plugins from `crates/builtin-plugins`.
  - It maps each Tauri command in `src/commands/` to a core or plugin call: `app.rs` for settings, plugins, and jobs, `data.rs` for backup and the data folder, `update.rs` for app updates, and `assistant.rs` for the panel.
  - Each plugin has one folder there, with a file per journey part.
  - One exception holds its own rules: `app_menu.rs` writes the AppImage's menu entry (APP-48). It reads the AppImage's environment and touches only the desktop, so it stays out of core (ARCH-016).
- `src` is the React shell. It draws the app frames in `docs/design/frames/app`: first run, catalog, settings, the sidebar, the status bar, and the assistant button and panel. Routes are in `src/router.tsx` (TanStack Router). It hosts plugin pages but does not know what is inside them. `src/plugins.ts` lists the built-in plugin UIs. Its folders (D-APP-038), with multi-word names in kebab-case:

  | Path | Holds |
  | --- | --- |
  | `main.tsx`, `startupErrors.ts` | The entry and the early error hook. `index.html` loads both, so they stay at the root |
  | `router.tsx`, `plugins.ts` | The route table, and the built-in plugin UIs |
  | `app/` | App-wide state and boot: `appState`, `ErrorBoundary`, `resumeOffer`. Its CSS counts for every screen in the screen review |
  | `shell/` | The frame around every page: `Shell`, `AppLogo`, the hand-over dialog. `shell/assistant/` holds the assistant panel and its pieces |
  | `parts/` | Pieces several pages or the shell use, such as the backup and restore dialogs and their dialog text |
  | `gallery/` | The samples of every ui-kit piece, for the design gallery and its debug-only screen ([frames.md](../design/frames.md#the-gallery)) |
  | `routes/<page>/` | One folder per page, with its own logic beside it: `catalog/`, `first-run/`, `folder-missing/`, `resume/`, `plugin/`, `settings/` |

### `crates/core`

The services every plugin shares.

- Storage: one SQLite file for the app and one per plugin. The app's schema is in `crates/core/migrations/`, and `storage/` opens a file, runs its migrations, and holds all of core's SQL, one store module per data-model part (D-APP-091).
- Permissions: every plugin call is checked against the manifest the user approved.
- Jobs: long work with checkpoints, so it resumes after a quit or a reboot.
- Secrets: keychain entries, scoped per plugin.
- Backup and restore, and moving the data folder.
- The approved permission lines and the update settings. The update check itself is in `src-tauri`, because the Tauri updater runs there.
- Plugin steps and periodic turns: core carries out what a plugin decides (`plugin_host/ticks.rs`).
- The assistant setting, the link to an Ollama server, the vetted model list, downloads, the model runner, and chat.

Folders group what belongs together (D-APP-037). Each module carries its own `impl Core` methods (MOD-150). The rest sit at the top: `lib.rs` (the `Core` handle), `error.rs`, `net.rs`, `updates.rs`, `changes.rs` (tells pages when data changed), and `real_path.rs` (the path a chosen file is kept and shown under).

| Folder | Holds |
| --- | --- |
| `storage/` | Opening a database and running its migrations:<br>• `paths.rs`: where each file is<br>• `sizes.rs`: folder sizes, and how a size reads<br>• One store per part of [the data model](data-model.md): `settings.rs`, `plugins.rs`, `journeys.rs`, `files.rs`, `jobs.rs` |
| `plugin_host/` | What core does for a plugin: permissions, lifecycle, ticks, its journey place, hand-overs, hidden help, and the files the user picked |
| `app/` | The user's own app state: their look, the secret store, and the yearly support card (APP-47); `settings` is re-exported from `storage/` |
| `ai/` | The assistant |
| `data_folder/` | Backup, restore, and moving the folder |
| `jobs/` | The job thread in `mod.rs`, its rows in `storage/jobs.rs`; `control.rs` for starting, pausing, resuming, and dropping jobs |

Core knows nothing about Gmail or any other plugin.

### `crates/plugin-api`

The contract between core and a plugin.

- The plugin trait a plugin backend implements, with its periodic turn and the instructions for its helper.
- The steps a plugin returns for core to carry out.
- The manifest types.
- The context a plugin receives: its storage, its secrets, the servers the user approved, the files the user picked, its save targets, and job progress. It gets no file path. A built-in plugin opens its own IMAP or SMTP connection to the server the context gives it.

- The size cap on tar records, in `tar_records.rs`. Core's backup and a plugin's archive reader both need it, and this is the one crate they share.

This crate is small and changes rarely. It is the boundary a sandboxed community format would replace later.

### `crates/build-lists`

What a `build.rs` uses to put a folder's files into the binary, so a new file needs no list edit (CS-LIST). It has no dependencies, and the app's crates take it only as a build dependency (D-APP-036).

- `write_migrations` lists `migrations/` in number order and stops the build on a gap, a repeat, or a file with no name after its number.
- `write_named_files` lists a data folder as name and text pairs, such as Uplink's `data/services/` and Downlink's `data/laws/`.

### `crates/builtin-plugins`

The one list of built-in plugin backends (D-APP-185). The shell opens the core with `plugins()`, and `testdata/base` opens every scenario with the same list, so a new plugin is added here once. It depends on `plugin-api` and each plugin backend, and nothing else.

### Migrations

A migration is one schema step for one SQLite file (D-APP-035). Each crate that owns a file keeps its steps in its own `migrations/` folder (D-APP-030, D-APP-031).

- A file is `NNNN-name.sql`, numbered from `0001` with no gap. The name says what the step adds.
- `rusqlite_migration` runs them in order and records how many ran in SQLite's `user_version`. It never reads a step's text again, so a released step never changes: a change is a new file at the end.
- Each crate's `released_migrations` test holds that rule. It compares every step's bytes against its `RELEASED` list, through `assert_released_migrations` in `plugin-api`. A new step adds its fingerprint there, which the failing test prints.
- `.gitattributes` keeps `*.sql` at LF on every checkout, so the bytes match. An editor that adds a final newline changes them too, and the test says so.

### `packages/ui-kit`

Shared React components that match the frames. The shell and every plugin UI use it, so the screens look the same.

- **Pieces:** shell pieces, overview blocks, rows, dialogs, status chips, buttons, the dropdown (`Select`, since a native dropdown ignores the theme), the error line, the step help strip (APP-23), and the guide document (APP-24).
- **Tokens:** the colors, type sizes, radii, and spacing are CSS variables in `src/tokens.css`, read from the frames. Components use CSS Modules on top of them.
- **Folders** (D-APP-033, CS-FOLDER-UI). Each piece has a folder of its own, under its role. `src/index.ts` is the one entry, and `tokens.css` and `looks/` stay at the `src` root, because the frames and the design checks read those paths.

  | Folder | Holds |
  | --- | --- |
  | `controls/` | What the user changes. Each piece is in [controls.md](../design/pieces/controls.md) |
  | `layout/` | How a page is laid out. Each piece is in [layout.md](../design/pieces/layout.md) |
  | `content/` | What a page shows. Each piece is in [content.md](../design/pieces/content.md) |
  | `feedback/` | State and answers. Each piece is in [feedback.md](../design/pieces/feedback.md) |
  | `text/` | Pure text helpers several pieces and pages use: `format`, `dayText`, exported as `@freeorbit/ui-kit/format` |
  | `hooks/` | Shared React hooks<br>• `useCloseOnOutside`<br>• `useScrollFade`: fades a scroll area with more below<br>• `useRowWindow`: the rows in view of a long list (D-DS-138) |

### `packages/plugin-client`

The TypeScript side of plugin commands. It is the only package that imports `@tauri-apps`, so a plugin UI does not depend on Tauri.

- `src/bindings.ts` is generated by tauri-specta from the Rust command types, so the UI and the backend cannot drift apart. It is committed, so the UI type-checks without a Rust build.
- `src/ui.ts` defines `PluginUi`, the shape every plugin UI package exports.
- What every page repeats: `useLive` (a refetch on each change event, D-APP-081, and a `reload` for Try again), `useAction`, the small text helpers in `src/format.ts`, and, in `src/desktop.ts`, the file pickers and opening a web address.

### `plugins/<plugin-id>`

Everything one plugin needs, in one folder.

- `manifest.toml` is what the permission prompt shows.
- `backend/migrations/` holds the plugin database's schema, as in [Migrations](#migrations).
- `backend` is a Rust crate that implements the plugin trait. A module with child modules is a folder with its `mod.rs` (RS-MODFILE). `shell.rs` holds what the app's commands call. Uplink groups the rest by job:

  | Folder | Job |
  | --- | --- |
  | `mail/` | Reads messages, and holds the size limits |
  | `takeout/` | Reads the archive |
  | `gmail_imap/` | Reads Gmail over IMAP |
  | `provider/` | The choice and setup |
  | `moving/` | The guided move, the IMAP copy, and the review |
  | `services/` | The scan, catalog, checklist, guides, and export |
  | `finish/` | The watch and retire |

- `ui` is a React package with the plugin's pages, in the same shape for every plugin (D-APP-038):
  - `src/index.ts` and `src/plugin.ts` export its `PluginUi`.
  - `src/parts/` holds pieces only this plugin draws that several of its pages use, such as `StepHelp` and Uplink's `ConnectForm`.
  - `src/text/` holds the plugin's text helpers that several pages use, such as Uplink's `format` and Downlink's `dates` and `today`.
  - `src/pages/<part>/` has one folder per journey part, with `overview/` first. Uplink has `prepare/`, `move/`, `accounts/`, and `finish/`, and Downlink has `prepare/` and `requests/`.
- `data` holds what ships with the plugin: the helper's instructions in `assistant.md`, the provider list in one file, and the service catalog as one TOML file per service, in `data/services/`.
- `tools` holds the plugin's own maintainer tools, each a Rust crate, such as Downlink's `tools/companies`. A maintainer tool writes files under `data/`. The app does not ship them, and the plugin does not depend on them. A tool for the whole repo goes in the root `tools/` instead.
- `testdata` is the plugin's test data and the tests that run on it, as below. It is not a tool (D-APP-187).

A new plugin copies this shape. Its id matches `docs/plugins/<plugin-id>/` and its frames folder in `docs/design/frames/`.

### Test data: `testdata/`, each plugin's `testdata/`, and the tool

Synthetic test data, so development never uses real personal data. The process is in [test-data-process.md](../workflow/test-data-process.md). Each plugin owns its own, as a third-party plugin would (D-APP-075). Test data is kept apart from tools (D-APP-187), and the shipped app depends on none of it, which a check holds (D-APP-186).

Each plugin's `plugins/<plugin-id>/testdata/` has three parts, kept apart (D-APP-184):

- **`generator/`** is the crate `freeorbit-testdata-<plugin-id>`. Its own tests check only the generator, such as the same seed writing the same bytes and the committed fixtures matching a fresh write.
  - Its seeded generator: the same seed gives the same bytes. Profiles, named mailboxes, and edge fixtures all come from here.
  - Its journey scenarios, and `testkit.rs`, which finds and builds them for its tests and the plugin's scenario tests.
  - `model.toml`, the stand-in model's answers for its screens.
  - `lib.rs` holds its stamp, which records when its spec and generator were last updated, and its one `TestDataPlugin`: id and name, profiles, the generate, fixtures, and shape-report entry points, its scenarios and their mail-server hints, and what it seeds on the mail server.
- **`fixtures/`** is the committed data: edge fixtures, rewritten by the fixtures command when the generator changes. It holds no code. The plugin's backend tests read a file from it by path.
- **`scenario-tests/`** is a test-only crate, `freeorbit-<plugin-id>-scenario-tests`, with the plugin's behaviour tests on a real core, built from the generator's scenarios and stand-ins. Every dependency is a dev dependency, so a normal build of it holds nothing.

The shared parts are in the root `testdata/`:

- **`testdata/base`** is what every plugin's generator shares: `rng.rs`, the stand-ins, GreenMail, the `Scenario` and `TestDataPlugin` types, the scenario cache, and `testkit.rs`, which each plugin's own `testkit.rs` calls with its plugin.
  - The stand-in model and GreenMail serve the plugins registered in the process. The tool registers every plugin; a plugin's tests register their own.
- **`testdata/app`** is `freeorbit-testdata-app`: the app's own states in `app/`, the shell scenarios in `scenarios.rs`, and `test_data_plugins()`, which lists each plugin's generator so the tool, `scenarios.rs`, and `try-hooks.mjs` stay free of plugin names.
  - Scenarios: a data folder set to a journey point, built through core and plugin calls. Shell states that need no plugin are in `scenarios.rs`. Plugin states, and app states built on a plugin's data, are in that plugin's generator, and the list in `scenarios.rs` takes them from `test_data_plugins()`.
  - The App spec's own states install both built-ins (D-APP-052). They are in `app/`, listed as "The app, with Uplink and Downlink".
  - Each registry row says which of its scenarios turn the assistant on.

The tool is in `tools/testdata-cli`:

- **`tools/testdata-cli`** is the tool, `freeorbit-testdata`, which selects a plugin before generating profiles, fixtures, or a shape report, and writes a scenario for the app-testing skill. It holds no data of its own.
  - It also holds the stamp check, the spec coverage and journey routing, and the e2e files.
  - `app-hooks.mjs` is the workflow kit's `wf app` and `wf try` hooks: it builds a scenario before a start and stops the stand-in and GreenMail after, as in [app-testing.md](app-testing.md).
  - `try-hooks.mjs` is what `wf try` adds: the scenarios from `list --tsv`, grouped by `picker.mjs` like the storyboard, and each plugin's archive question from `profiles <plugin> --tsv` and its fixtures.

- **Dependencies.** The app never depends on these crates. They depend on `core` and on the plugin backends, like `src-tauri` does, so a plugin backend does not depend on them. A plugin's generator depends on the base; `testdata/app` depends on every plugin's generator, and the tool on `testdata/app`.
- **Tests.** Plugin tests open the fixture files. Tests that build a profile live in the generator; tests of the plugin's behaviour on that data live in its scenario tests.
- **Inline data.** A very small parser string may stay inline in a plugin test: a few lines for one parsing rule, or the few lines around a cap test's filler. A mailbox, a contact file, a calendar, or an archive may not.

### `tools/design`

Freeorbit's own design scripts. The app does not use them.

- `icons.mjs` writes the icon sheet, and `app-icon.mjs` the app icons.
- `controls.mjs` checks that screens use the pieces, and `theme-audit.mjs` the look values.
- `kit-css.mjs` writes `kit.css` and `pages.css` from the app's styles, and `frame-check.mjs` checks that frames draw only from them.
- `spec-reminder.mjs` is the edit hook that names a file's spec.
- `kit-pieces.mjs` writes the gallery from the real components, with `gallery-build.mjs` and `browser.mjs`. `frame-markup.mjs` is the stale-frame check, and `snapshots.mjs`, with `png.mjs`, the gallery's picture check.
- `frame-capture.mjs` (`pnpm design:capture <screen>`) redraws a frame from the app's markup on its Reach, with the frames' class names.
- `screen-scope.mjs` gives the screen review's light and deep lists from Freeorbit's import graph.
- `screen-trace.mjs` narrows a shared file's change for the targeted run: custom properties through the rules that read them, CSS-module classes through the code that uses them, and changed declarations through the exported names that use them. A change in no named thing leaves the file untraced.
- Rendering, the frame checker, storyboards, and question sheets are the workflow kit's `wf design` commands, run as `pnpm design:render`, `design:check`, `design:storyboard`, and `design:annotate`. The screen review is its `wf screens`, run as `pnpm screens`.

### The checks

None of these knows any feature.

- `pnpm check` is the kit's `wf check`, running the steps in `check.steps` in `.workflow/config.json`, with one line each. Of the Rust tests it runs only those of the packages the branch changes, through `tools/check/rust-changed.mjs` (CS-TEST, fast first). `pnpm check --all` runs the whole suite instead.
- Both Rust test steps run test binaries side by side, through `tools/check/rust-tests.mjs` (D-APP-076). `rust-binaries.mjs` lists the binaries and launches them as cargo does, for it, `rust-changed.mjs`, and `test-times.mjs`.
  - It builds once with `cargo test --workspace --no-run`, then runs up to 4 binaries at once, slowest first by the last `pnpm test:times`, and prints each one's output whole when it ends. `FREEORBIT_TEST_JOBS` sets another limit.
  - `rust tests` runs every binary, and `rust-changed.mjs` the changed packages' and their dependents'.
  - Each test binary serves its own stand-in model on a free port, so binaries keep apart; the `freeorbit-testdata` tool keeps the fixed port the app reaches.
  - No doc-tests run, as the workspace has none; `cargo test --workspace --doc` runs one if it is written. Plain `cargo test --workspace` still runs everything, one binary after another.
- The `sql schema` step runs `tools/check/sql-schema.mjs` (FREE-SQL, D-APP-088), in about a second.
  - For each crate with `migrations/` beside `src/`, it runs the migrations into an in-memory SQLite through Node's own `node:sqlite`.
  - It prepares every SQL string literal in `src/` outside test modules, so a table or column the schema lacks fails, even in code no test runs.
  - A `format!` template has each `{NAME}` filled from the file's string constants, then is prepared too. One with `{}` is counted, not checked, and a name that is not a constant warns until 38v, then fails (D-APP-090).
- `pnpm test:times` runs each Rust test binary through `tools/check/test-times.mjs`, writes every test's time to `.cache/test-times.json`, prints the slowest ten, and names a test over 5 s without failing (D-APP-074). It sets `RUSTC_BOOTSTRAP=1` for that run only, for libtest's per-test times. It is not a `pnpm check` step.
- `pnpm kit:bump [vX.Y.Z]` runs `tools/workflow/kit-bump.mjs`, which moves the kit to its latest tag, or the one named, starting a `workflow/kit-vX-Y-Z` branch when on `main`.
  - It pins the tag in `package.json` and `.claude/settings.json`, installs, syncs the docs and OpenCode, and updates Claude Code's kit plugins, keeping the settings file's key order.
  - It runs `wf doctor`, `doc:check`, and `ai:check`, and commits nothing. It ends with each new version's heading from the kit's CHANGELOG and every "To upgrade" line.
- `pnpm check:tools` is `wf tools`, and the branch hooks are the kit's `wf hooks`, installed by `prepare`.
- `pnpm doc:check`, `doc:facts`, and `doc:find` run the workflow kit's `wf` commands, as in [ai-tools.md](../workflow/ai-tools.md#the-workflow-kit). The kit reads `.workflow/config.json`.
- The frame checks (each frame's row, picture, and storyboard) and the Screens status line are the kit's design plugin's, inside `wf doc:check` and `wf doc:facts`.

### `tools/release`

The workflows in `.github/workflows` run these, and none knows any feature. The steps are in [architecture.md](architecture.md#releases).

- `version.mjs` sets the version from the workspace `Cargo.toml` in every copy, and checks they agree with each other and with a tag.
- `feed.mjs` stages signed installers for a draft. `signature.mjs` checks each against the public key, and `notes.mjs` takes the version's section of the changelog. A final version gets the updater's `latest.json`.

### `fuzz`

`pnpm fuzz <target> -- -max_total_time=60` runs one target, `mbox` or `archive`. The plugin's `fuzz` module is its way in. The crate keeps its own lockfile, so the app never builds it. It runs on the system's stable Rust through `RUSTC_BOOTSTRAP`. The review runs both targets in full mode.

### Uplink's service files

The Guides tab finds and checks the guides, and a developer build's Add to shipped catalog writes a checked one into `plugins/uplink/data/services/` in the repository copy (GM-41, D-GM-074). The catalog tool that did this before was removed in 37d (D-GM-064).

- `pnpm dev` turns on the desktop's `dev-catalog` feature and the UI's `__DEV_CATALOG__` flag together. A release build refuses the feature, and an everyday bundle has none of its code or text, as `tools/check/dev-catalog.test.mjs` checks (D-GM-136).
- Its commands are typed in `packages/plugin-client/src/dev-bindings.ts`, never in `bindings.ts`. `cargo test -p freeorbit-desktop --features dev-catalog` rewrites the file, and a `pnpm dev` launch does too.

## Dependency rules

```mermaid
flowchart TD
  desktopSrc[apps/desktop/src] --> uiKit[packages/ui-kit]
  desktopSrc --> pluginClient[packages/plugin-client]
  desktopSrc --> pluginUi[plugins/id/ui]
  pluginUi --> uiKit
  pluginUi --> pluginClient
  srcTauri[apps/desktop/src-tauri] --> core[crates/core]
  srcTauri --> pluginBackend[plugins/id/backend]
  srcTauri --> pluginApi[crates/plugin-api]
  core -.->|"build"| buildLists[crates/build-lists]
  pluginBackend -.->|"build"| buildLists
  srcTauri --> builtin[crates/builtin-plugins]
  builtin --> pluginBackend
  testdataCli[tools/testdata-cli] --> testdataApp[testdata/app]
  testdataApp --> pluginTestdata[plugins/id/testdata/generator]
  pluginTestdata --> testdataBase[testdata/base]
  scenarioTests[plugins/id/testdata/scenario-tests] -.->|"tests only"| pluginTestdata
  testdataBase --> core
  testdataBase --> builtin
  testdataBase --> pluginApi
  core --> pluginApi
  pluginBackend --> pluginApi
  pluginBackend -.->|"tests only"| core
  site[site] -.->|"reads at build"| later[apps/desktop/src/routes/catalog/later.ts]
  site -.->|"reads at build"| pluginData[plugins/id/manifest.toml, data/providers.toml]
```

- A plugin backend depends only on `plugin-api`. A plugin UI depends only on `ui-kit` and `plugin-client`, with React as a peer dependency. A plugin never depends on `core`, on the shell, or on another plugin. A plugin's tests may use `core` as a dev dependency, which is the dotted line above.
- The shell depends on each plugin UI, because it hosts them. `src-tauri` and the test-data crates depend on `plugin-api` as well as on `core`, for the plugin trait and the job types.
- `build-lists` is a build dependency only, of `core` and each plugin backend. It depends on nothing, so it adds no path between them.
- `plugin-client` is the only UI package with Tauri dependencies. `ui-kit` depends on nothing of ours, and takes React as a peer dependency.
- `core` never names a plugin. Two files list which plugins are built in: `crates/builtin-plugins/src/lib.rs` for the backends, which the shell and the test data both use (D-APP-185), and `apps/desktop/src/plugins.ts` for the UIs.
- The UI reaches files and the network only through plugin commands.
- The site reads the app's own lists at build, never its code (D-APP-132): each plugin's `manifest.toml`, Uplink's `data/providers.toml`, and the catalog's `later.ts`. `later.ts` holds plain data and imports nothing, so the site can read it (ARCH-015).

## Words

Each word has one meaning in code, docs, and screens (CS-NAME).

| Word | Means | Not |
| --- | --- | --- |
| Plugin | A journey the app hosts, such as Uplink | A tool, or a tool server |
| Migration | One schema step for a SQLite file, in a `migrations/` folder | A user's move, which is a move or a journey |
| Uplink | The built-in email plugin, id `uplink`, and its `uplink_*` commands | Gmail, which is only the mail it moves from, as in `gmail_imap` |
| Action | What a plugin offers the assistant, started by a control the user pressed | A tool |
| Tool | What the user's own tool server offers, called in a plugin's fixed steps | An action |
| Topic | What the panel is about, set by an action | A conversation |
| Model request | One question on its way to a model | An ask, which is a plugin's `ProposalAsk` or a tool question to the user |
| Proposal | A structured reply the user may save | A guide, until saved |
| Guide | Steps for one service: ours ships with the plugin, and theirs is the user's own | A help strip |
| Source | A page a guide came from | A link button |
| Service | One organization on the checklist | "Cloud service", a fixed phrase for a model at an address |
| Job | Long work with progress that can pause | A task, or a chunk |
| Task | One thing to do at a service, a tab of its guide, such as Change email or one the user added | A job, or a web task |
| Web task | One fixed request to Claude with its web tools, such as one service's search in a Guides run; code names it `web_task` | A task, which is a guide's tab |
| Downlink | The built-in data requests plugin, id `downlink`, and its `downlink_*` commands | A download |
| Crosslink | The built-in passwords and two-factor codes plugin, id `crosslink`, and its `crosslink_*` commands | A link between two things |
| Source | In Crosslink, one browser profile, phone, or authenticator app that holds sign-ins | A guide's source page |
| Company | One organization a Downlink user asks, from the shipped list, their own entry, or Uplink | A service, which is Uplink's word |
| Request | One letter to a company asking for access, erasure, an end to marketing, or a correction | A model request |
| Residence | Where the user lives, which picks the law, the deadline rule, and the regulator | A journey place, which is where the user is in a journey |
| Country choice | One country in Where you live's picker, with its law and regulator | A residence, which is the saved pick |
| Regulator | The data protection authority a complaint goes to | A company |
