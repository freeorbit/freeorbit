# Structure audit, 2026-11-11

An audit of the repo layout outside `docs/`. It covers the frontend, the Rust backend, the databases, `tools/`, `fuzz/`, and the root. Nothing has moved yet. Ken's answers to the six layout choices are logged as decisions (D-APP-030 to D-APP-035). The choices still open are Q-097 and Q-098.

## What Ken asked for

- From the top, the layout does not say what each part holds, and it does not group like with like.
- Files ended up wherever they landed.
- The DB migrations are hard to find.

## Current state

### Where each concern lives

| Concern | Where it is now |
| --- | --- |
| App schema | `crates/core/src/storage.rs`, `APP_MIGRATIONS`: 10 SQL strings, in the same file as the data paths, byte formatting, folder size, and the file-name check |
| Uplink schema | `plugins/uplink/backend/src/migrations.rs`, `MIGRATIONS`: SQL strings, 257 lines. Its released-fingerprint test is in `lib.rs`, not beside the strings |
| Downlink schema | `plugins/downlink/backend/src/migrations.rs`, 71 lines, with **no** released-fingerprint test |
| Migration runner | `crates/core/src/storage.rs` `open_with`, which uses `rusqlite_migration` and records progress in SQLite's `user_version` |
| Migration type | `crates/plugin-api/src/lib.rs`: `type Migration = &'static str` and `Plugin::migrations()` |
| Fingerprint helper | Copied twice, in the core and Uplink tests |
| Tauri commands | `apps/desktop/src-tauri/src/commands/`, with one folder per plugin |
| Plugin integration tests | `tools/testdata/src/<plugin>/plugin_tests/`, kept out of the plugin to avoid a dev-dependency cycle |
| Fixtures | `tools/testdata/fixtures/<plugin>/` |
| Shipped data | `plugins/<id>/data/`, listed into the binary by each backend's `build.rs` |
| UI pieces | `packages/ui-kit/src/`: one flat folder of 75 files, with 37 components, their CSS, and 4 pure-logic files |

### One plugin lives in five places, plus docs

`plugins/<id>/`, `apps/desktop/src-tauri/src/commands/<id>/`, `tools/testdata/src/<id>/`, `tools/testdata/fixtures/<id>/`, and `fuzz/` (Uplink only). The dependency rules cause this: a plugin may depend on neither Tauri nor testdata. No doc lists the five places.

## Problems, ranked

1. **The migrations are hidden in Rust strings, and their guard is uneven.** No folder or file name says "schema" for the app's tables, which sit in `storage.rs` among unrelated helpers. Downlink has no released-fingerprint test, so a released Downlink migration could be edited without anything failing. The guard is written three times, two copies of it and one place with none (CS-MOD).
2. **The module tree is not visible from the folders.** Uplink mixes `moving.rs` + `moving/` with `finish/mod.rs`, and `lib.rs` declares `mod mail { … }`, `mod provider { … }`, and `mod services { … }` inline. A folder listing does not show what a module holds.
3. **Flat folders past CS-FOLDER, with no grouping.**
   - `packages/ui-kit/src`: 75 files.
   - `crates/core/src`: 16 top-level modules, and `lib.rs` is 552 lines, near CS-SIZE's 600.
   - `apps/desktop/src`: 11 loose files, and `routes/` holds non-route logic (`catalogParts`, `toolLines`, `useCatalogActions`).
   - Uplink backend root: 10 loose modules.
   - `tools/testdata/src/uplink`: 42 files.
4. **No map of a plugin's spread.** A new plugin has to find its five places by reading `lib.rs`, `plugins.ts`, and testdata (CS-ADD).
5. **`storage.rs` does more than storage.** `format_bytes`, `dir_size`, and `plain_file_name` sit beside the schema, against CS-NAME.
6. **"Migration" has two meanings.** `project-structure.md` says "Everything one migration needs" for a user's move, and the code uses the word for a schema step (CS-NAME).
7. **`tools/` hides the test harness.** `tools/testdata` is a Rust crate holding the generator, the stand-in servers, plugin integration tests, and fixtures. Beside it are the Node scripts for design and release. The name "tools" undersells it (Q-098).
8. **`tools:test` in the root `package.json` lists 10 test files by hand,** so a new tool test is missed unless someone edits the root (CS-LIST). `ui:test` uses globs.
9. **Folder names differ from package names.** `crates/core` is `freeorbit-core`, and `plugins/uplink/backend` is `freeorbit-uplink`. matklad's advice is to make them match (Q-097). Low.
10. **The plugin UIs differ in shape.** Uplink has `ConnectForm` and `format.ts` at its `src/` root. Downlink has logic files at its `pages/` root.

What is already right: the virtual root manifest with `[workspace.dependencies]`, the flat `crates/`, `apps/` + `packages/` in pnpm, `fuzz/` in its own workspace, `build.rs` listing data folders (CS-LIST), generated bindings in one package, and the dependency rules.

## What best practice says

- **Cargo workspace.** Use a virtual root manifest and a flat `crates/` folder, with folder names equal to package names, for projects of roughly 10k to 1M lines. Grouping by layer is advised only past about 25 crates [matklad; Microsoft].
- **Tauri v2.** `src-tauri/` is a normal crate that can be a workspace member. Its `capabilities/`, `icons/`, `build.rs`, and `lib.rs` hold the code, and `main.rs` stays a one-line entry [Tauri].
- **pnpm.** `apps/*` holds what ships and `packages/*` what is shared, with no nested globs [Turborepo]. Freeorbit's third glob, `plugins/*/ui`, is fine, since it is not nested under another glob.
- **React.** Group by feature: an `app/` layer for boot and routes, and features that keep their logic, UI, and types together. Shared pieces go up into a shared package [Bulletproof React].
- **Migrations in Rust.** The common convention is a `migrations/` folder beside each crate's `Cargo.toml`, embedded at compile time.
  - sqlx's `migrate!` and diesel's `embed_migrations!` resolve the path from the crate's manifest folder [sqlx; diesel]. sqlx notes that a new file may not rebuild without a `build.rs`.
  - `rusqlite_migration` has an optional `from-directory` feature, with `NNNN-name/up.sql` folders, ids from 1, and no gaps allowed. It records progress in `user_version`, so the text of a migration is never checked at runtime [rusqlite_migration].
- **What this means here.** Each crate owns its own SQLite file, and core must never name a plugin. So the migrations belong per crate, not in a top-level `migrations/`.

## Decided (2026-11-11, Ken)

| ID | Choice |
| --- | --- |
| D-APP-030 | Migrations go in `migrations/` per crate: `crates/core/migrations/` and `plugins/<id>/backend/migrations/` |
| D-APP-031 | They are embedded through a `build.rs` list into `include_str!`, using `NNNN-name.sql` files. No new dependency, and `Migration` stays `&'static str` |
| D-APP-032 | A plugin's spread stays, and `project-structure.md` gets a "where a plugin's files live" table |
| D-APP-033 | The frontend is grouped by role (ui-kit) and by route (app), with one folder per component. CS-FOLDER's "like items stay flat" is amended for the ui-kit |
| D-APP-034 | Rust modules use `folder/mod.rs` only, enforced by `clippy::self_named_module_files`, with no inline `mod x { }` blocks |
| D-APP-035 | "Migration" means a schema step. A user's move is a "move" or a "journey" |

## Target tree

Only what changes, or what needs a line, is shown. `docs/` and the root agent files stay as they are.

```text
freeorbit/
  Cargo.toml                      Virtual workspace; every crate and pinned version
  package.json                    Root scripts; tools:test by glob, not by list
  pnpm-workspace.yaml             apps/*, packages/*, plugins/*/ui
  .gitattributes                  + *.sql text eol=lf, so migration bytes match on every OS
  apps/desktop/
    index.html                    Loads src/main.tsx and src/startupErrors.ts (paths kept)
    src/
      main.tsx                    Entry; stays at the root for index.html
      startupErrors.ts            Early error hook; stays at the root for index.html
      router.tsx                  Route table
      plugins.ts                  The built-in plugin UIs, the one list
      app/                        Boot and app-wide state: appState, ErrorBoundary, resumeOffer, permissionLines
      shell/                      Frame around every page: sidebar, status bar, assistant panel
      routes/
        catalog/                  Catalog page, its dialogs, catalogParts, useCatalogActions, catalogCopy
        first-run/                First run
        folder-missing/           Data folder missing
        resume/                   Resume
        plugin/                   PluginDetail, PluginOverview, PluginPart
        tool-uses/                ToolUses and toolLines
        settings/                 Settings groups (as now)
    src-tauri/
      src/lib.rs                  Window, config, the built-in plugin backends
      src/commands/               One file per app area; one folder per plugin
      capabilities/ icons/        Tauri defaults
  crates/
    core/
      migrations/                 The app database's schema: 0001-settings.sql ... in order, never edited once released
      build.rs                    Lists migrations/ into include_str! and refuses a gap
      src/
        storage/                  mod.rs: open and migrate; paths.rs: data and plugin paths
        data_folder/              Backup, restore, moving the folder (as now)
        ai/                       Assistant, models, runner, chat (as now)
        plugin_host/              What core does for a plugin: permissions, lifecycle, ticks, journey, handover, help, files
        jobs.rs net.rs secrets.rs settings.rs updates.rs look.rs error.rs   One service each
        sizes.rs                  format_bytes and dir_size, out of storage
      tests/                      Integration tests, with the stand-ins
    plugin-api/                   The plugin contract; + the released-migrations check every crate shares
  packages/
    ui-kit/src/
      index.ts                    The only entry; exports every piece
      tokens.css looks/           Stay at the src root: frames, theme-audit, and screen-scope read these paths
      controls/                   Button, Choice, Field, DateField, Select, Switch, FormRow; one folder each with .tsx + .module.css
      layout/                     PageHeader, PageTabs, PartLayout, PartHeader, ListDetail, BlockGrid, Box, GroupBox, PinnedFoot
      content/                    Guide, GuideTabs, InfoList, ListGroup, SelectableRow, OverviewBlock, Reply, SectionLabel, StepNumber, Icon
      feedback/                   Status, Pill, Progress, ErrorLine, HelpStrip, ConfirmDialog
      text/                       Pure logic: format, dayText, replyBlocks, selectOptions, and their tests
      hooks/                      useCloseOnOutside
    plugin-client/                Generated bindings and the calls every page repeats (as now)
  plugins/<id>/
    manifest.toml                 What the permission prompt shows
    data/                         What ships: catalog, laws, helper instructions
    backend/
      migrations/                 This plugin's own database schema, 0001-journey.sql ...
      build.rs                    Lists data/ and migrations/
      src/                        One folder per job, each a mod.rs; lib.rs holds only the trait impl
    ui/src/
      index.ts plugin.ts          The PluginUi export
      pages/<journey part>/       One folder per journey part; the page's logic beside it
      parts/                      Pieces only this plugin draws (Uplink's ConnectForm)
    tools/<tool>/                 Maintainer tools; not shipped
  tools/
    testdata/                     Rust crate: generator, stand-in servers, scenarios, plugin integration tests (name open: Q-098)
      fixtures/<id>/              Generated edge files
    design/ release/ git/ ai/     Node scripts for the whole repo
  fuzz/                           Fuzz targets, in their own workspace and lockfile
```

## Moving in safe steps

Each step is its own branch and pull request (`app/<slug>`), with `pnpm check --all` green before the next. Each move is its own commit (CS-FOLDER).

### Step 0: guard first (`app/migration-guards`)

- Add `*.sql text eol=lf` to `.gitattributes` before any `.sql` exists.
  - **Risk:** a Windows checkout with autocrlf would embed CRLF. Every fingerprint would then fail, and a fresh install would differ byte for byte from the released text.
- Move the fingerprint check into `plugin-api`, as one test-only function that takes `(migrations, RELEASED)`. Core and Uplink call it, and Downlink gains a `RELEASED` list.
  - **Fixes:** delete the two `fingerprint` copies, and move Uplink's `released_migrations` module from `lib.rs` to `migrations.rs`.
  - **Risk:** the helper must not become a runtime dependency. Keep it behind `#[cfg(any(test, feature = "testing"))]`, or as a plain public function with no deps. The Downlink `RELEASED` list is recorded from two fresh runs (CS-PROOF).

### Step 1: migrations out of the code (`app/migrations-folder`)

- **Extract.** A small script writes each string to `migrations/NNNN-<first table>.sql` **byte for byte**. That includes the leading spaces inside the literals: the strings carry 4- and 8-space indents, and they must stay.
- **Build.** Add a `build.rs` to `crates/core` (it has none yet) and to each plugin backend. It reads `migrations/`, sorts by number, fails the build on a gap or a duplicate, prints `cargo:rerun-if-changed`, and writes `const MIGRATIONS: &[Migration] = &[include_str!(…), …]` to `OUT_DIR`. The Rust side is `include!(concat!(env!("OUT_DIR"), "/migrations.rs"))`.
- **Fixes:** `storage.rs` drops `APP_MIGRATIONS` literals and includes the file. `plugins/*/backend/src/migrations.rs` becomes the `include!`, or is deleted with the `include!` in `lib.rs`. Uplink's tests that index `MIGRATIONS[0..2]` keep working. `fuzz/` builds Uplink, so the new `build.rs` runs there too, which is fine.
- **Proof:** every fingerprint stays identical, with no edit to `RELEASED`. Run `cargo test --workspace`, then open a data folder made by the last release from a testdata scenario (the upgrade path) and a fresh one.
- **Risks:**
  - Any whitespace change makes a fresh install differ from an upgraded one, and `user_version` will not notice. The fingerprint test is the only guard, which is why Step 0 comes first.
  - Number files from 0001, because the order is the number.
  - Doc lines that say "in `storage.rs`" must change: `migrations.rs`'s header and `architecture.md`.

### Step 2: one Rust module style (`app/mod-rs`)

- `git mv` each `x.rs` that has an `x/` folder to `x/mod.rs`. Turn Uplink's inline `mod mail`, `mod provider`, and `mod services` blocks into `mod.rs` files. Add `self_named_module_files = "warn"` to `[workspace.lints.clippy]`, and each member needs `lints.workspace = true`.
- **Fixes:** none to imports, since the module paths stay the same.
- **Risk:** low. A `#[path]` attribute would break, but there are none.

### Step 3: group `crates/core/src` (`app/core-groups`)

- Add `storage/` (with `paths.rs`), `plugin_host/`, and `sizes.rs`.
- **Fixes:** the `crate::…` paths inside core, and the callers in `src-tauri` and `tools/testdata` for any `pub mod` that moves. `freeorbit_core::storage` has 3 uses outside core. The 14 uses of `format_bytes`, `dir_size`, and `plain_file_name` move to their new path. Add no re-export layer (CS-BOIL).
- **Risk:** a private-to-public change when a module moves under a new parent. Review the `pub` lines.

### Step 4: ui-kit by role (`app/ui-kit-groups`)

- One folder per component, in the role folders. `index.ts` re-exports from the new paths. The package `exports` keep `.`, `./format` (the path becomes `./src/text/format.ts`), and `./tokens.css`.
- **Fixes:**
  - Each component's CSS import, which is `./Button.module.css` and keeps its name.
  - `tools/design/screen-scope.test.mjs`, which names the ui-kit file paths.
  - Check `controls.mjs` and `theme-audit.mjs`. `theme-audit` walks `packages/ui-kit/src`, so it should still find the CSS.
- **Risk:**
  - `docs/design/frames/shared/frame.css` and `screen-scope.mjs` read `packages/ui-kit/src/tokens.css`, so it stays put.
  - The kit's `wf design` and `wf screens` may read paths too. Run `pnpm design:check` and `pnpm screens` before merging.
  - CS-FOLDER needs its amendment in the same pull request (D-APP-033).

### Step 5: app and plugin UIs (`app/ui-routes`)

- Group `apps/desktop/src` into `app/` and `routes/<page>/`. `main.tsx` and `startupErrors.ts` stay, because `index.html` loads them.
- In the plugins, move Uplink's `ConnectForm` into `parts/`, and Downlink's page-root logic beside its page.
- **Fixes:** imports in `router.tsx` and `main.tsx`, and relative imports between the moved files. The `ui:test` globs (`**`) still match.
- **Risk:** `screen-scope.mjs`'s `EVERY` pattern treats `apps/desktop/src/*.css` at the root as "every screen". `appState.module.css` moving into `app/` drops out of that, so the pattern must change in the same commit.

### Step 6: the docs and the root

- `project-structure.md`:
  - Rewrite the tree.
  - Add the "where a plugin's files live" table (D-APP-032).
  - Change "Everything one migration needs" to "Everything one plugin needs".
  - Add a Words row: *Migration* means one schema step for a SQLite file, and not a user's move (D-APP-035).
- `tools:test` becomes a glob, `tools/**/*.test.mjs` (CS-LIST).
- Update the area's row in `build-order.md`.

## Sources

- [matklad, Large Rust Workspaces](https://matklad.github.io/2021/08/22/large-rust-workspaces.html)
- [Microsoft Rust guidelines, project](https://microsoft.github.io/rust-guidelines/guidelines/project/)
- [Tauri v2, project structure](https://v2.tauri.app/start/project-structure/)
- [Turborepo, structuring a repository](https://turborepo.dev/docs/crafting-your-repository/structuring-a-repository)
- [Bulletproof React, project structure](https://github.com/alan2207/bulletproof-react/blob/master/docs/project-structure.md)
- [rusqlite_migration docs](https://docs.rs/rusqlite_migration/latest/rusqlite_migration/) and [its directory loader source](https://docs.rs/crate/rusqlite_migration/2.6.0/source/src/loader.rs)
- [sqlx `migrate!`](https://docs.rs/sqlx/latest/sqlx/macro.migrate.html)
- [diesel embed_migrations, file-based](https://docs.diesel.rs/2.1.x/src/diesel_migrations/file_based_migrations.rs.html)
