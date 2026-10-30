# App open questions

Unresolved. Do not treat these as decisions. Answer them in Step 3 (architecture and tech stack) unless a product answer is needed sooner, in which case it goes to [decisions.md](../decisions.md) first.

## Step 2, design

None open. Answered 2026-10-30, see [decisions.md](../decisions.md): the accent is blue on neutral Breeze greys, the tokens are planned for color schemes, density, font and size, and corner radius later, and frames are checked against Dolphin and System Settings.

## Step 3, architecture and stack

Answered 2026-10-27 in [architecture.md](architecture.md) and [project-structure.md](project-structure.md). The rows are in [decisions.md](../decisions.md).

- Tech stack: Tauri 2, a Rust backend, and React with TypeScript.
- Loading and permissions: built-in plugins compile in behind the plugin API, with a manifest the user approves. Sandboxing waits for community plugins (below).
- Data on disk: SQLite per plugin in the app-data folder. A backup is an encrypted archive.
- Updates: the Tauri updater with signed releases. AppImage on Linux, MSI or NSIS on Windows.

## AI, when the user opts in

- Runner: answered. Use an Ollama already on the computer, or download a llama.cpp server. See [architecture.md](architecture.md). Bringing your own model file is still open, because it depends on which model formats the runner is set up for.
- Which recommended local model, and who publishes it? Still open. The choice depends on size and quality when the assistant is built, and models change faster than this doc.
- What is the minimum the assistant is allowed to see from a plugin (the current screen only, the checklist, message contents)? Still open. The first build limits each tool to the row on screen and the plugin's own data. A broader rule waits until the assistant is built and tested.
- Which cloud providers, if any, are worth a first-party opt-in? Still open, for the same reason. API keys are stored in the OS keychain.

## Community plugins

Still open. Built-in plugins come first, and these depend on the open-source decision.

- What does "mature enough to open source" mean in practice, and which license?
- How would a community plugin be reviewed, signed, and revoked? How is it sandboxed? The plugin API is the boundary a sandboxed format replaces.
- Can a community plugin ship its own assistant tools, and how are those tools constrained when AI is on?

## Appearance

The product choice is in [decisions.md](../decisions.md) (2026-10-28) and APP-22. In the [build order](../process/build-order.md) it sits in chunk 6, with the settings page. These parts are not decided.

- The light value for each color token in `packages/ui-kit/src/tokens.css`, from `--color-bg` through `--color-danger`. Each accent needs values for both appearances, because one hex will not hold contrast on both. A draft is in that file as of chunk 6 (2026-10-28), so the switch can be used. It is not a decision yet.
- The exact Blue, Violet, and Amber values. The swatches on `app-settings` (`8FA9D6`, `B2A2D6`, `D6B27E`) are the dark dots, and the file uses them for Dark. Light uses darker values of the same hues. The count (four) and the names (Sage, Blue, Violet, Amber) were agreed 2026-10-28. The hexes are still a draft.
- "Match this computer" was left out on 2026-10-28. Settings offers Light and Dark only. It can be added later as a third option on the same switch.
- Import, when it exists: file shape, where it is stored, how a bad file is refused, and whether one file includes both appearances. The only constraint now is the token names. An imported theme uses that list. It does not add a second way to style the app.
- Step 2 is drawn (2026-10-28): the Appearance group is at the top of the right column on `app-settings`. `app-settings-ai-download` is a frame about the model download, with its own layout, and does not repeat it. There is no light duplicate of the catalog or plugin frames.
- Step 3 says how the choice is stored and applied. Chunk 6 stores `appearance` and `accent` in the settings table in [settings.rs](../../crates/core/src/settings.rs), one row per key, and applies them by swapping the variables in `tokens.css`.

## Privacy

Answered 2026-10-27. See [decisions.md](../decisions.md).

- Telemetry: none, and no opt-in crash reports.
- Backup: app settings and every plugin's data, in one archive encrypted with a passphrase the app does not keep. Credentials are never included.
