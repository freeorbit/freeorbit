# App architecture

Step 3 for the app. It says how the shell is built, how a plugin plugs in, and where data lives. The folder layout is in [project-structure.md](project-structure.md). The Gmail plugin's own architecture is in [its architecture doc](../plugins/uplink/architecture.md). The agreed choices are dated rows in [decisions.md](../log/decisions/).

The libraries below were chosen in Step 4, as the chunks that need them started. A library not listed here is still asked about before it is added to the project.

## Stack

| Part | Choice |
| --- | --- |
| Desktop shell | Tauri 2 |
| Backend | Rust |
| UI | React with TypeScript, built with Vite |
| Routing | TanStack Router, with hash history |
| Styling | CSS Modules on top of CSS variables from the UI kit |
| Workspaces | pnpm for the UI packages, a Cargo workspace for the crates |
| App and plugin data | SQLite through rusqlite, with bundled SQLite and rusqlite_migration |
| Credentials | The OS keychain through the keyring crate: Secret Service on Linux, Credential Manager on Windows |
| Command types | tauri-specta, generating TypeScript types and typed calls |
| Installers | AppImage on Linux. NSIS on Windows, built on Linux. See [Releases](#releases). |
| Updates | The Tauri updater, with signed releases |
| Backup encryption | The `age` crate, with its passphrase format |
| HTTP in core | `reqwest`, with rustls on the `ring` provider |
| Model runner | llama.cpp server, pinned by checksum, or an Ollama the user runs |

Python and C# are not used in the app. Tauri builds on Linux, Windows, and macOS, so macOS stays a port when its turn comes.

## How the parts fit

```mermaid
flowchart LR
  shellUi[React shell UI] --> cmds[Tauri commands]
  pluginUi[Plugin UI] --> cmds
  cmds --> core[Core: permissions storage jobs secrets backup]
  core --> api[Plugin API]
  api --> gmail[uplink backend]
  core --> sqlite[(SQLite per plugin)]
  core --> keyring[OS keychain]
  gmail --> mail[mbox file and IMAP]
  core -.->|"AI on only"| runner[Ollama or llama.cpp]
```

- The shell UI draws the App frames: first run, catalog, settings, the sidebar, the status bar, the assistant button, and the assistant panel.
- A plugin UI draws that plugin's frames inside the shell.
- Both talk to the backend only through Tauri commands. The webview never opens a file or a network connection itself.
- Core holds what every plugin shares. A plugin backend holds the migration logic. The plugin API is the line between them.

## Plugins

Built-in plugins are compiled into the app. Each one implements the plugin trait from the plugin API and ships a manifest. A sandboxed format for community plugins is designed later. The plugin API is the boundary that format replaces, so built-in plugins do not depend on anything past it.

A plugin does not reach into core.

- **Steps.** When a rule decides what core should do, the plugin returns it as steps (delete a job, start a job, forget a file). Core carries them out in order.
- **Periodic turns.** A plugin that needs one sets its own interval. The shell runs one timer that names no plugin and asks core every minute. Core gives each plugin that is on and due its turn, at launch and while the app is open. It is not a background service.
- **Today.** A plugin reads today from its context, which holds the app's own day: the clock's, or a fixed day a test sets on its Core. A debug build started with `FREEORBIT_TODAY` opens on that day. Nothing reads the day from the process, so apps in one process never share one (37g).

### Manifest

`manifest.toml` in the plugin folder. It is what the permission prompt shows (APP-04).

- Id, name, version, and story prefix.
- Network hosts the plugin may contact. For Gmail this is the IMAP and SMTP hosts the user enters, plus the hosts of the services in its catalog that the user opens in the browser.
- Accounts it asks to connect, each marked read-only or read-write.
- Storage it keeps: what is in its SQLite file, in plain words.
- Optional AI actions. These are inert while AI is off.

### Lifecycle

- **Install** (APP-04). A built-in plugin is already in the binary. Installing means the user approved its manifest, and core creates its data folder. Optional AI actions the user declined are recorded, and the plugin still installs. Declining a required line does not install.
- **Turn off and on** (APP-06). Off means the plugin's commands refuse and its jobs stop at the next checkpoint. Data stays. The sidebar lists a plugin only while it is on.
- **Uninstall** (APP-07). The plugin is hidden and its keychain entries are removed. Core keeps a list of the keys a plugin set, because the keychain is not asked to list them. Data is kept unless the user also chose to delete it. A later install opens the same folder.
- **Delete data** (APP-08). Core deletes the plugin's data folder and its keychain entries. This works while the plugin is installed, and after an uninstall that kept the folder. Nothing outside this computer is touched.
- **Update** (APP-05). A built-in plugin updates with the app. Its SQLite file has numbered migrations, run on first launch after the update. If the new version asks for a new account or host, the plugin stays off, with its data kept, until the user accepts the line. Refusing keeps it off.

### UI

Plugin pages are registered at build time. The shell owns the sidebar entry, the breadcrumb, and the assistant panel. The plugin owns everything inside its page. Shared components come from the UI kit, so a plugin looks like the shell without copying it.

The plugin can also supply the catalog sentences for uninstall, delete, and turned off. Those name what that plugin saves and what delete does not touch. When a plugin supplies none, the shell says that the plugin's saved data and its progress go, and that nothing outside this computer changes.

## Journey place

APP-09, APP-10, and APP-11.

Core stores where each journey is: the plugin id, the part, and the item, in `app.sqlite`. An empty part is the plugin overview. The item is the step inside a part, and stays empty until that part has a step to remember. The plugin's own database stores whether its journey is not started, in progress, or finished.

- **Open** records the plugin as in progress and saves the place. Moving to a part updates it.
- **Quit** does not ask the user to finish, because the place is already saved.
- **Next launch** offers to resume when that plugin is installed and on. Resume opens the same plugin, part, and item. Not now leaves the offer for the next launch.

Deleting the plugin's data clears the place. Uninstalling and keeping the data leaves it, so a later install can resume. A turned-off plugin keeps the place and is not offered until it is on again.

## Settings

APP-12, APP-17, APP-18, APP-19, APP-20, APP-21, APP-22, and APP-26.

Settings holds these groups: Privacy, Storage and backup, Updates, Appearance, Assistant, and Advanced. The data folder path, its size, and the last backup come from core. The Updates group is `UpdatesGroup.tsx`, and the Assistant group is `AssistantGroup.tsx`.

There is no app-wide advanced mode (removed 2026-10-30, APP-19). Settings has an Advanced section for the app's own advanced settings, empty for now. A plugin shows its own advanced options where they belong, marked with the Advanced tag, and decides itself whether any of them is hidden.

Appearance is two more rows in that table: `appearance` (`light` or `dark`, dark until changed) and `accent` (`sage`, `blue`, `violet`, or `amber`, blue until changed). The shell sets those on the document, and `packages/ui-kit/src/tokens.css` swaps the shared color variables. Plugin pages use those variables, so they follow. APP-26 adds the look: scheme, density, font, text size, and corners.

Read again opens the same privacy screen as first launch. Continuing from there returns to Settings. The promise stays accepted, so the rest of the app does not go back to first run.

## Commands and permissions

Every call from the UI is a Tauri command. Plugin commands are namespaced by plugin id (`uplink_journey_status`). The command types are written once in Rust and generated into `packages/plugin-client/src/bindings.ts` by tauri-specta.

A command that reads app state runs on Tokio's blocking pool, through `commands::blocking` (D-APP-078). So neither the window's main thread nor the async runtime waits on storage, files, or a lock a job holds. `tools/check/commands-async.test.mjs` fails a command that does otherwise.

- **Commands run side by side.** Two can run at once, so a check and the write it guards must not be split across locks. Core counts each plugin's uses: a delete or an uninstall refuses new ones and waits for the running ones (SEC-101). A model download claims its one slot atomically (SEC-102).
- **A write of more than one row** goes through `PluginContext::with_tx`: one transaction, one sync (PERF-002).
- **Job progress** is written at most four times a second (PERF-003).

Pages learn of changes by events, not by polling (D-APP-080, D-APP-081):

- **Core hears every write.** SQLite's update and commit hooks on each plugin's database and the app's tell core which tables changed. A read or a write rolled back is not a change. The chat, held in memory, notes its own change as each reply chunk arrives.
- **One event at most every 150 ms.** The desktop app sends each batch to the window as `data-changed`: each plugin with its tables, or `app` for the app's own, such as `job` for progress.
- **`useLive` in the plugin client.** A page names what it shows, such as `pluginData("uplink")` or `pluginChat("uplink")`. It refetches when a batch touches that, and every 30 s as a fallback. It returns `reload`, which a failed load's Try again calls: the same read, paced the same way.

Core sits between the command and the plugin. A command gets the plugin's context from `Core::context`, which runs the check first, so a command cannot skip it. Before a call runs, core checks:

- the plugin is installed and on,
- the account, host, or file the call names is one the user approved,
- and the call does not reach another plugin's data.

A plugin never gets a raw file path. It gets a context from core: its own storage, its own secrets, the servers the user approved, read handles to files the user picked, its save targets, and a way to report job progress.

A built-in plugin opens its own IMAP or SMTP connection to a server the context gives it, because built-in plugins are trusted code. A sandboxed format would have to enforce this instead.

## Long jobs

Copying mail and scanning run as background jobs in core. A model download shows in the same job list, but has its own thread (see [Optional assistant](#optional-assistant)).

- A job writes a checkpoint to its plugin's SQLite file as it goes: which folder, which message, what failed.
- Quitting the app is a pause (APP-10). On the next launch, core offers to resume the job from its last checkpoint (APP-11).
- A failed unit (a folder, a calendar) is recorded as failed. The units that finished stay finished, and the failed one can be retried on its own.
- Jobs report progress to the shell status bar and to the block on the plugin overview.
- The runner is one background thread, started when the app opens. A job id is `{plugin-id}:{kind}`. Quitting marks a running job paused. Turning a plugin off pauses its jobs and waits until the thread is outside that plugin.
- The first job reads a Takeout archive. The user picks the file in a dialog. Core stores the path. The plugin sees the name, the size, and a read-only handle, and never the path.
- A key holds a list of picked files, each with an entry number never used again (D-APP-083). A Takeout comes as several files, and the user chooses each.
  - Core reads each file's export and part from its name. It offers the export's other files beside a chosen one, and adds them only on the user's word.
  - Core never joins files by itself. A file picked twice, by path or by bytes, is kept once.
- A plugin deletes a picked file only by a `DeleteFile` step, for a key its manifest marks deletable (D-PW-022).
  - Core records the file's id, size, and modified time at the pick, and refuses the delete when any differs or the file is gone.
  - It is a plain remove: no trash, no overwrite, and no hash of the file kept.
- A plugin writes a file only to a save target: a file or a folder the user picked in a save dialog. No manifest line is needed, because the user's pick is the approval.
  - Core stores the path under a key. The plugin opens that one file for writing, or creates a plain-named file inside that one folder.
  - The plugin never sees the path. The app may show it to the user.
- A manifest host line marked `user_entered` is approved on the screen that names it. Core records the server and port per line, and the plugin reads them back from its context. Changing the server approves it again.
- Keychain entries for a start folder other than the user's real one use the service name `freeorbit-test-<folder hash>.<plugin>`, so a test password never sits beside a real one.
  - The start folder is the one the app looks in first, not where a move took the data, so moving the folder keeps the same keychain entries.

## Data on disk

- The default folder is the OS app-data folder for Freeorbit. The user can move it from settings (APP-18). A move pauses running jobs and any model download first.
- After a move, `location.txt` in the default folder names the new one, because `app.sqlite` moves with the data and cannot say where it went.
  - With no such file, the data is in the default folder.
  - A move copies, checks every file against its source, writes `location.txt`, restarts, and deletes the old folder.
  - If the named folder is missing at launch, the app says so and does not create an empty one.
- Inside it:

  | Path | Holds |
  | --- | --- |
  | `app.sqlite` | Settings and the catalog state, as the [app data model](data-model.md) says |
  | `plugins/<id>/` | One folder per plugin: its own SQLite file and any files it keeps (an imported mbox index, a checklist export) |
  | `models/` | Downloaded models and the runner |

  The default folder also holds WebKit's own caches, which are in use while the app runs, so nothing here treats the folder as a whole.
- What each operation touches:

  | Operation | `app.sqlite` and `plugins/` | `models/` |
  | --- | --- | --- |
  | Backup | Yes | No, a model can be downloaded again |
  | Restore | Yes | Left where it is |
  | Move, and the size in Settings | Yes | Yes |

- Mail bodies are not stored. A plugin keeps the headers and counts it needs. Imported mail is read from the user's file and copied, not cached.
- Credentials (app passwords, the new mailbox password, a cloud AI key) are only in the OS keychain, under an entry per plugin. They are never in SQLite, in a log, in an export, or in a backup.

## Backup and recover

APP-21.

- Backup writes one archive. It holds `app.sqlite` and every plugin's data folder, and nothing else. Each SQLite file goes in as a consistent snapshot, so a WAL file is never copied.
- The archive is tar and gzip, encrypted with the `age` passphrase format. The passphrase is one the user chooses at backup time. The app does not keep it.
- Credentials are not in the archive. After recovering, the user reconnects accounts. Progress and statuses come back as they were.
- Recover unpacks the archive beside the data folder, swaps it in, restarts, runs any data migrations, and opens the journey at the saved phase.
  - A wrong passphrase or a damaged file changes nothing.
  - It refuses a backup from a newer app, one holding anything but the data, or one over the size limit counted after decompression. A crafted backup could otherwise reach a folder the app runs programs from.
- A restore starts from a clean slate of running work.
  - Restored jobs and save targets are dropped, so each job needs its own start. A model server off this computer is entered again.
  - It leaves the keychain alone. Each key or password is tied to its server, so one keeps working only for the server it was saved for.

## Updates

APP-20.

- Releases are signed. The signing key is kept outside the repo.
- The addresses and the public key are constants in `apps/desktop/src-tauri/src/commands/update.rs`, set in chunk 19j. The updater tries `https://freeorbit.org/app/latest.json` first, then `latest.json` on GitHub's latest release, so updates keep working if the site is down or the domain is lost (D-APP-108). Releases published before 19j are installed by hand.
- The app checks for an update only when the user has allowed it. Otherwise the user checks from settings.
- Before an update installs, running jobs pause at a checkpoint. After the update, they offer to resume.
- The address is on a domain the project owns, under `/app/`, served by GitHub Pages from the public `freeorbit/freeorbit.github.io` repo (D-APP-107, D-APP-114). The signature is what protects the content, so the host behind the domain can change with no app release. `/plugins/` and `/catalog/` stay free for later channels.
- Each channel has its own signing key. The app key signs only the app.
- After an update, core compares the lines the user approved with the lines the plugin's manifest now asks for. A plugin with a new line stays off, with its data kept, until the user accepts (APP-05). The check does not depend on where the plugin came from.
- The check counts accounts and hosts, since they reach outside this computer. A storage line or an optional AI action does not hold a plugin back. Wider access on an account counts as a new line.
- Two later channels are not built. Community plugins (APP-28) need their own signed index, because the Tauri updater only replaces the whole app. A signed content pack for guides and provider lists stays a later option, under the 2026-10-28 decision that they ship with the plugin for now.

## Releases

APP-27, APP-34, APP-35, APP-36, APP-38. The maintainer's steps are in [releasing.md](../workflow/releasing.md).

- **Branches.** Trunk-based. `main` stays releasable, and a release is a tag on it. Work reaches it only through pull requests, as in [branches.md](../workflow/branches.md). A `release/X.Y` branch is cut from a tag only for a fix that must ship while `main` has moved on.
- **Version.** One SemVer version for the app and its built-in plugins. The workspace `Cargo.toml` is the source. A pre-release is `X.Y.Z-rc.N`.
  - `tools/release/version.mjs` sets it in `apps/desktop/src-tauri/tauri.conf.json` and `apps/desktop/package.json`.
  - Its check fails when a copy, or the tag being built, disagrees.
- **Notes.** `CHANGELOG.md` at the root, one section per version, written by hand for users. The release takes its text from the section for that version, and fails without one.
- **Installers.** `bundle.targets` is the AppImage and NSIS only. NSIS installs per user, and is not Authenticode-signed. Both are built on `ubuntu-24.04`, whose NSIS 3.09 has the `Win\RestartManager.nsh` Tauri's installer script includes.
- **Supported systems.** Linux with glibc 2.39 or newer, which the 24.04 build sets: Ubuntu 24.04, Debian 13, Fedora 40, Linux Mint 22, and later. 64-bit Windows 10 and 11. The README and every release's notes list them. The list changes only with the build runner.
- **Build.** `.github/workflows/build.yml` runs on a tag `v*`. It holds no key, and does not run `pnpm check`, which stays local.
  1. The version check.
  2. One job per platform, side by side, each on `ubuntu-24.04`: `pnpm tauri build` for the AppImage, and `pnpm tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc --bundles nsis` for the Windows setup. There is no Windows runner.
     - A third job builds the macOS app for Apple Silicon on `macos-15`, ad-hoc signed, for macOS 14 and later, packs it for the updater, and opens it on a fresh install and three scenarios, keeping a screenshot of each (`tools/release/mac-shots.sh`).
     - `MACOS_RELEASED` in `tools/release/feed.mjs` says whether a release takes it, on from 0.3.1 (D-APP-181); Sign and stage gathers only the endings `feed.mjs --endings` prints: the packed app for the feed, and the disk image people download (D-APP-179).
     - Its failure does not fail Build, but Sign and stage then refuses the tag, since a release needs every platform.
  3. Each job keeps its installer as its own artifact, `installers-<tag>-<platform>`.
  - Swatinem/rust-cache, pinned to a commit, speeds the build jobs only, with one cache per platform.
- **Sign and stage.** `.github/workflows/release.yml` is started by hand for a tag whose build passed. Pressing Run is the approval. The steps stop on the first failure, so a draft exists only when every file does, and a failed run deletes a draft it started.
  1. Take that build's artifacts, every `installers-<tag>-*` into one folder.
  2. Sign each installer with `tauri signer sign`, using the app key and its password from repo secrets.
  3. Run `tools/release/feed.mjs`. It checks every signature against the public key in the repo variable `UPDATE_PUBLIC_KEY`, with Node's own crypto. It writes the notes, and `latest.json` with each file's full address on its GitHub release, so the feed works from either address.
     - The notes are the changelog text and a footer: the supported systems from `README.md`, and, while `UPDATE_ADDRESS` in `update.rs` is unset, that this version does not update itself. `latest.json` carries the changelog text only.
  4. Make a draft GitHub release with every file and the changelog text. An `-rc.N` tag is marked pre-release, and its feed file is left out.
- **Keys and actions.** Every action is pinned to a commit SHA (SEC-SUPPLY).
  - The key is a repo secret, read only by the sign job, and never echoed. The build job, which runs the cache action, has no secrets.
  - A private repo cannot require an approver on an environment, so the repo secret is revisited when collaborators get write access, or when the repo goes public.
  - Not pinned by hash: `cargo-xwin` downloads the Windows SDK and CRT from Microsoft during the build, which accepts Microsoft's licence. The AppImage step's linuxdeploy plugin comes from its `continuous` release. `linuxdeploy` itself is pinned by Tauri.
- **Publish.** `.github/workflows/publish.yml` is started by hand for a tag whose draft Ken has tried. Its only secret is the site's deploy key, read by the last step.
  1. `tools/release/publish.mjs` checks the draft from `gh release view`: one AppImage and one setup, each with its `.sig`, every upload finished, `latest.json` for a release and none for a pre-release, the pre-release mark matching the tag, and notes ending with the footer the tag's own files give.
  2. It downloads the installers, `.sig` files, and `latest.json`, and checks each signature against `UPDATE_PUBLIC_KEY` again, and that `latest.json` names those same signatures. A draft changed after staging is not published (SEC-045).
  3. `gh release edit --draft=false` publishes it. A release is marked latest, and a pre-release never is.
  4. For a release, it pushes `latest.json` to `app/latest.json` in the site repo with `SITE_DEPLOY_KEY`, a deploy key that can write to that repo only. A pre-release never reaches the site.
  - The repo is private until Ken makes it public, so only collaborators can download it.
- **Update host.** freeorbit.org serves only `latest.json`; the installers stay on GitHub Releases (D-APP-107). The updater downloads without signing in, so until the repo goes public (CH-53) the installers it is pointed to cannot be fetched, and no copy updates itself.

## No telemetry

The app sends no usage data and no crash reports, opt-in or otherwise. The only network calls are the ones a plugin's approved manifest allows, the update check the user allowed, a model download the user started, a call to the Ollama address the user set, and a cloud AI call the user chose.

## Optional assistant

Off on a fresh install (APP-02, APP-12). With AI off, no runner is looked for, nothing is downloaded, and plugin AI tools are not offered.

When the user turns AI on and keeps the local default:

- If an Ollama server answers at the address in Settings, 127.0.0.1 until changed, the app offers to use it. An address outside this computer and its private network must use https. Plain http on the private network is allowed, and the assistant panel says the link is not encrypted. The address is checked again before each question.
- A model on the app's list runs only on the app's runner. If the runner is missing, chat refuses, so the question never goes to Ollama instead.
- Otherwise the app offers to download a llama.cpp server and the recommended model into `models/` in the data folder, with the size shown first and a cancel (APP-13). Both are pinned by checksum, and a file that does not match is refused. The download is an app job that resumes after a quit.
- The app starts the runner on 127.0.0.1 with a random port and a random key, using the Vulkan build, on the graphics card and then the processor.
  - Only the app has the key, so other programs on the computer cannot ask the runner anything.
  - Someone who wants CUDA uses Ollama.
  - A download starts it once to see it answer, then stops it, so it holds no memory until chat needs it.
- A download has its own thread, so it does not hold up plugin jobs on the shared runner. It shows in the job list as an app job.
- No runner ships in the installer.

A cloud model is a second opt-in with its own confirmation for each address (APP-14). It is any service with an OpenAI-compatible API, set up beside the local models in `crates/core/src/ai/cloud.rs`.

- **Key.** Its API key goes in the keychain.
- **No vendor list.** Every service gets the same request, with the app's name and a random id for each conversation. An address that names an API version is used as given.
- **Connect** sends one fixed test message. A refused call shows the service's own words.
- **Confirmed only.** Core refuses a cloud model the user has not confirmed.
- **Switching.** A chat moved to a cloud model, or to another address, sends none of its earlier lines.

Claude is the one named cloud model (APP-44, D-APP-040), in `crates/core/src/ai/claude/` (D-APP-042), beside the OpenAI-compatible one: the request and reply in `messages.rs`, HTTPS in `client.rs`, the price table in `price.rs`, the spend record in `spend.rs`, and the web task in `task.rs`. Settings > Assistant has its own group. Added 2026-11-13, built in chunk 37a.

- **API.** The Messages API at `https://api.anthropic.com/v1/messages`, by plain HTTPS with `reqwest`, since Anthropic has no Rust SDK. Core pins the model id, `claude-sonnet-5-5` (D-APP-069), and the API version, and sends the app's name. The address is fixed in the code, never a setting, and a stand-in replaces it only in a test build (`testdata/base`).
- **Key.** In the keychain under core's own entry, as the cloud key is. A plugin never sees it. Connect asks the APP-14 confirmation plus a line on web tools, then sends one fixed test message, and keeps the key only if Claude took it (D-APP-070). A debug build alone reads the stand-in's loopback address from `FREEORBIT_CLAUDE_ADDRESS`.
- **Chat.** Claude can be the model in the panel, like any cloud model, with no tools (`claude/chat.rs`).
  - It is `claude` in the Model list once connected. Connect was its confirmation, so the cloud dialog does not ask again.
  - The plugin's instructions and the topic's data go as system text, the reply streams, and its cost goes to the spend record. Removing the key takes it off every plugin.
- **Web task.** A plugin asks core for one fixed request through the plugin API (`WebTask` in `crates/plugin-api`). D-APP-041 allows it only here.
  - The plugin gives a fixed system prompt, its data as one marked block, a reply schema, and the web limits: how many searches and fetches, and the domains a fetch may reach.
  - Core adds Claude's `web_search` and `web_fetch` server tools with those limits, asks for the schema with structured outputs, and caches the fixed system prompt.
  - A task carries its share of the run's cap (`max_cost_micros`), and each page is cut to 4,000 tokens (`max_content_tokens`).
  - Before each round, core counts the request, every search left, and every fetch left as a full page, and holds the reply to what is left (SEC-098). Only what a search returns and Claude's re-reads within a round are not counted ahead.
  - With too little left, core stops: before the first round it is `OverShare`, and the plugin's run ends at its cap with that service still waiting; after it, the task fails.
  - Core returns the reply, the addresses Claude fetched, and the usage. The plugin checks the reply; core never stores it.
  - The task names the plugin's `claude-web` tool line (`ToolKind::ClaudeWeb`). Off refuses it, and nothing is sent. On Ask each time, the shell's yes lets one run's tasks go (`allow_web_tasks`, D-GM-119). The assistant off, Claude not connected, or the line Off ends a run (`WebTaskError::Unavailable`); a refused account ends it too (`Account`); any other failure fails one task (`Service`).
  - A task runs inside a plugin job, through `PluginContext::web_task`. Core runs at most 3 at once for a plugin, and sends a paused tool turn back at most 4 times.
  - A refusal, an API error, or a usage limit ends the task with Claude's own words, without the key. Core retries nothing that costs money. The server-side fallback (`fallbacks: "default"`) is on, so a refused request is answered by the fallback model, and the task says which model answered.
- **Spend.** Core works out each task's cost from Claude's usage numbers and the price table in `claude.rs`, the web search fee included, and keeps a total per month in the app database. Settings shows it and says the Claude console is the true bill. The table changes only with an app update.
- **Checked with one real call, 2026-11-16** (37a start, `anthropic-version: 2023-06-01`, `fallbacks: "default"` accepted):
  - Structured outputs and both web tools work in one request on `claude-sonnet-5-5`; the last `text` block is the schema's JSON.
  - The `_20260209` tools filter through code: `server_tool_use` blocks named `code_execution` call search and fetch, and `code_execution_tool_result` blocks come back beside `web_search_tool_result` and `web_fetch_tool_result`. The stand-in sends the same blocks.
  - Fetched addresses are read from each `web_fetch_tool_result`'s `content.url`; `allowed_domains` held.
  - Top-level `usage` is the sum of `usage.iterations` (6 here), with `server_tool_use.web_search_requests` and `web_fetch_requests`. Search is $10 per 1,000; fetch and the filtering code cost only tokens.
  - Sonnet 5.5's price table: $2 input, $2.50 5-minute cache write, $0.10 cache read, $10 output, per million tokens. The call cost about $0.05, $0.01 of it the search.

A plugin's AI actions are declared in its manifest and built through the plugin API. The assistant only sees the active plugin's context (APP-16). Every tool matches a control that already works with AI off.

The runner, the model downloads, and the panel are all in the app. A plugin ships none of them. The panel, plugin instructions, model switching, recommendations, and conversations are built. A plugin's tools arrived with chunk 20d, and the user's own tool comes with 20e.

- **Instructions.** A plugin supplies its own instructions through the plugin trait, from a text file in its `data/` folder, and the app adds what the user asked (APP-29). The panel shows them, read only. With the conversation, that is all the assistant sees unless a tool adds more.
- **Actions.** An action starts from a control the user pressed, and the model calls nothing, in `crates/core/src/ai/actions.rs`. A tool is offered only with AI on, and never one the user declined.
  - `assistant_topic` returns the panel's topic: its label, fixed note, suggested prompts, and the data for each question, read afresh and sent as a marked data block.
  - `assistant_draft` returns a one-off request with no conversation.
- **Chat.** Ollama and the downloaded runner stream the same `/v1/chat/completions` format, so one client serves both, in `crates/core/src/ai/chat.rs`. The panel draws a reply through a small parser in the ui-kit: paragraphs, bold, headings, lists, and tables, as our own components, with no raw HTML. Anything else shows as text, so a reply cannot add links, images, or controls.
- **The runner while chatting.** It starts on the first question, stays up for the next, and stops after 10 idle minutes, on quit, or before a restart, so it holds gigabytes only while in use. One runs at a time.
- **Model list.** The app keeps a vetted list of models, with each one's size and download, in `crates/core/src/ai/local/models.rs`: Gemma 4 E4B, recommended, and Gemma 4 26B.
  - A manifest may name one by id, with a reason, as its recommendation. The panel shows a fixed card for it (APP-30). An id not on the list shows nothing.
  - A model's reply cannot start a download.
- **User's own tools.** In Advanced, the user can connect MCP servers they run (APP-32), through the `rmcp` crate over HTTP, with only an address.
  - A plugin's manifest lists `tool_uses` in plain words. Each plugin has Ask each time, Allow, or Off for each (APP-33), kept in the app database.
  - Core matches a line to a tool by its name and by taking one text input.
  - A proposal's fixed steps are one search, then up to the plugin's limit of the https results.
  - Core makes every call, so a model calls nothing and a page cannot add a step.
- **Proposals.** A plugin can ask for a structured reply, in `crates/core/src/ai/proposal.rs`. Core calls the tool, asks the model for JSON, and holds the reply in memory. The plugin reads it for the panel and stores it only on Save, so the page never hands back what is saved. It ends with its topic.
  - The words around it are the plugin's, in `AssistantProposal.wording`: the Save label, the line under it, and what Save asks before it replaces the user's own text (`replace`, which core also requires a yes for).
  - Before a reply, the panel's own lines are plain: "This reply could not be read", "Ask about this", and "The topic goes to your tool" (D-APP-082).
- **Model choice.** Core stores a model per plugin, and falls back to the default from Settings (APP-31).
- **Conversations.** They are held in memory, per plugin, until the app quits. They are never written to disk, so they are not in a backup.

## Still open

These stay in [open-questions.md](../log/open-questions.md), with the reason:

- Which cloud providers get a first-party opt-in besides Claude (D-APP-040).
- What the assistant may see from a plugin beyond a pressed control's fields. (Q-063)
- The license, and how community plugins are signed, reviewed, and revoked. (Q-075)

## Window sizes

The window can be from 800 by 560 up (APP-25).

- **One breakpoint**, at 1100 wide. It is set once in `packages/ui-kit/src/tokens.css` (the shell width), and in each ui-kit piece that changes shape: `PartLayout`, `BlockGrid`, `SplitPanes`, which `ListDetail` is built on, and `PaneHandle`, hidden below it. A dragged pane width is kept in the window's local storage under `freeorbit.pane.<screen>` (D-DS-043).
- **The shell and Settings** have their own narrow rules at the same width.
- **A plugin page** builds from those pieces and adds no breakpoint of its own.
- **Testing.** A debug build reads `FREEORBIT_WINDOW_SIZE=800x560` to open small, which the app-testing skill uses through `start --size`.
