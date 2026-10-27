# Project structure

The repo layout Step 4 builds, level by level: what lives at each level, what it may depend on, and what it must not do. The architecture behind it is in [architecture.md](architecture.md).

The folder names are the plan for Step 4. The JavaScript workspace tool (npm, pnpm, or Yarn) is chosen in Step 4.

## Tree

```text
project-dealphabet/
  Cargo.toml              Rust workspace: lists every crate
  package.json            JS workspace: lists every UI package
  README.md
  docs/                   Steps 1 to 3: stories, flows, design, architecture
  .cursor/                Rules and skills for this repo
  apps/
    desktop/
      src-tauri/          Tauri entry: window, config, capabilities, command wiring
      src/                React shell: sidebar, catalog, settings, activity, assistant panel
  crates/
    core/                 Storage, permissions, jobs, secrets, backup, updates, AI runner
    plugin-api/           Plugin trait, manifest types, the context a plugin is given
  packages/
    ui-kit/               Shared React pieces and design tokens from the Lunacy frames
    plugin-client/        TypeScript types and calls for plugin commands, generated from Rust
  plugins/
    degoogle-gmail/
      manifest.toml       Hosts, accounts, storage, optional AI tools, story prefix
      backend/            Rust crate: mbox and IMAP, scan, checklist, move jobs
      ui/                 React package: overview, Prepare, Move, Accounts, Finish
      data/               Per-service catalog and provider list, shipped as data
```

## Each level

### Repo root

Workspace files, the README, `docs/`, and `.cursor/`. No app code lives at the root. `Cargo.toml` lists the Rust crates. `package.json` lists the UI packages.

### `apps/desktop`

The one program the user installs.

- `src-tauri` is the Tauri entry. It opens the window, loads config and Tauri capabilities, registers the built-in plugins, and maps each Tauri command to a core or plugin call. It stays thin. No migration logic lives here.
- `src` is the React shell. It draws the App section of the Lunacy file: first run, catalog, settings, the sidebar, the activity indicator, and the assistant panel. It hosts plugin pages but does not know what is inside them.

### `crates/core`

The services every plugin shares.

- Storage: one SQLite file for the app and one per plugin, with numbered migrations.
- Permissions: every plugin call is checked against the manifest the user approved.
- Jobs: long work with checkpoints, so it resumes after a quit or a reboot.
- Secrets: keychain entries, scoped per plugin.
- Backup and restore, the update check, and the link to the local model runner when AI is on.

Core knows nothing about Gmail or any other plugin.

### `crates/plugin-api`

The contract between core and a plugin.

- The plugin trait a plugin backend implements.
- The manifest types.
- The context a plugin receives: its storage, its secrets, network clients limited to its approved hosts, starting a job, and registering AI tools.

This crate is small and changes rarely. It is the boundary a sandboxed community format would replace later.

### `packages/ui-kit`

Shared React components that match the frames: shell pieces, overview blocks, rows, dialogs, status chips, buttons, and the colors and spacing. The shell and every plugin UI use it, so the screens look the same.

### `packages/plugin-client`

The TypeScript side of plugin commands. The types are generated from the Rust types, so the UI and the backend cannot drift apart.

### `plugins/<plugin-id>`

Everything one migration needs, in one folder.

- `manifest.toml` is what the permission prompt shows.
- `backend` is a Rust crate that implements the plugin trait.
- `ui` is a React package with the plugin's pages.
- `data` holds lists that ship with the plugin, such as the per-service catalog.

A new plugin copies this shape. Its id matches `docs/plugins/<plugin-id>/` and its Lunacy section.

## Dependency rules

```mermaid
flowchart TD
  desktopSrc[apps/desktop/src] --> uiKit[packages/ui-kit]
  desktopSrc --> pluginClient[packages/plugin-client]
  pluginUi[plugins/id/ui] --> uiKit
  pluginUi --> pluginClient
  srcTauri[apps/desktop/src-tauri] --> core[crates/core]
  srcTauri --> pluginBackend[plugins/id/backend]
  core --> pluginApi[crates/plugin-api]
  pluginBackend --> pluginApi
```

- A plugin backend depends only on `plugin-api`. A plugin UI depends only on `ui-kit` and `plugin-client`. A plugin never depends on `core`, on the shell, or on another plugin.
- `core` never names a plugin. Only `src-tauri` lists which plugins are built in.
- The UI reaches files and the network only through plugin commands.
