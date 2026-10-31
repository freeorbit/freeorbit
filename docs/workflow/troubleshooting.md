# Troubleshooting

Issues we ran into, newest group first, so the next person (or agent) does not debug them again. How to run the app is in [development.md](development.md). The agent's test tool is the `app-testing` skill in `.claude/skills/app-testing/`.

Add an entry in the same change that fixes an issue that took real debugging: a failed build, a crash, a blank screen, a tool that misbehaves, a sandbox or machine quirk. That includes issues fixed by a workaround and issues left open. A typo, or a compile error fixed on the first try, does not need one.

Each entry has a short title, the date, and a status (Fixed, Workaround, Open, Harmless, or Avoid). Then the symptom as the user or the agent saw it, with the exact error text, the cause, and the fix or workaround. Put it under the matching group, or start a new group. Do not renumber or delete old entries. Mark an outdated one instead.

## Agent tools

### A headless `opencode run` hangs with no output

2026-11-01. Workaround.

- **Symptom.** Under `timeout`, `opencode run --format json` wrote zero bytes and ended with exit 124. It hit some prompts and not others, in both service and `--standalone` runs.
- **Cause.** Most likely stdin: in a shell with no terminal, stdin stays open and the run can wait on it. Every hung run had stdin open, and the runs with it closed all finished. The exact trigger was not found, because some runs with stdin open finished too.
- **Workaround.** Run it with stdin from `/dev/null`.

## UI

### A native dropdown ignores the theme

2026-10-30. Fixed.

Symptom: the Model list in Settings opened with a bright blue selection and a system arrow, unlike the rest of the app. CSS on the `<select>` styled only the closed box.

Cause: WebKitGTK draws a `<select>` popup with the system toolkit, so the shared tokens do not reach it.

Fix: `Select` in `packages/ui-kit`, drawn with the tokens. Do not use a plain `<select>`.

## Assistant

### A model that fits the computer can still fail on its graphics card

2026-10-31. Fixed.

Symptom: `llama-server -ngl 99` exits with `ggml_vulkan: Device memory allocation of size 1069037712 failed` and `unable to allocate Vulkan0 buffer`, on a machine with enough ordinary memory.

Cause: the graphics card has less memory than the model needs, and `-ngl 99` puts every layer on it.

Fix: the start check in `crates/core/src/ai/fetch.rs` tries the card, then the processor with `-ngl 0`. On the 2 GB card in the test VM, Gemma 4 E4B ran on the processor at about 16 tokens a second, using 5.5 GB.

## Data folder

### The default data folder also holds WebKit's files

2026-10-30. Fixed.

Symptom: a backup of a small test profile was 4 MB, and the folder held `CacheStorage`, `WebKitCache`, `storage`, `mediakeys`, and `hsts-storage.sqlite` beside `app.sqlite`.

Cause: Tauri's app-data folder is also the webview's data folder. Treating the folder as a whole put WebKit's caches in the backup and in the size in Settings, and a restore or a move would have swapped or deleted files WebKit had open.

Fix: `DATA_ENTRIES` in `crates/core/src/data_folder/copy.rs` names the data, `app.sqlite` and `plugins`. Backup, restore, move, and the size touch only those. Tests need a real run for this, since a test folder has no webview.

### A restart stops the app under the test tool

2026-10-30. Workaround.

Symptom: after a restore or a move through the app-testing skill, `status` says `app: stopped`, and a command says `Runtime.evaluate timed out`.

Cause: the tool runs the app as a systemd unit. `app.restart()` starts a new process and exits, and systemd stops the whole unit when the main process exits, new process included. A restart outside the tool is not affected, and a new process did appear.

Workaround: after the call, `node $S stop`, then `node $S start` with no `--fresh`. The new launch finishes the restore or the move.

### A restart shows "Could not connect to localhost" under `pnpm dev`

2026-10-30. Workaround.

Symptom: after a restore or a folder move under `pnpm dev`, the window says `Could not connect to localhost: Connection refused`. Running `pnpm dev` again shows the restored data and the "Your data is back" dialog.

Cause: `tauri dev` stops Vite and exits when the app process it started goes away. The restart succeeds and its data work is done, but its window has no dev server to load from. An installed build carries its pages inside it, and a build with the `tauri/custom-protocol` feature restarted and showed the dialog on 2026-10-30.

Workaround: close the window and run `pnpm dev` again. Only development runs see this.

## Code review

### `cargo outdated` says everything is up to date when it is not

2026-10-30. Workaround.

- **Symptom.** `cargo outdated -R -w --format json` printed `"dependencies":[]` for every crate, and the list format printed "All dependencies are up to date, yay!". `zip` was locked at 2.6.1 while `cargo search zip` showed 9.1.3.
- **Cause.** Not confirmed. Every crate here takes its dependencies from the root with `dep.workspace = true`, and cargo-outdated 0.19.0 does not seem to follow that.
- **Workaround.** The `code-review-ledger` skill uses `direct-outdated.py` instead. It reads the versions each workspace crate resolves to from `cargo metadata` and compares them with `cargo search`.

## Testing speed

### Every app-testing command took 10 seconds

2026-10-30. Fixed.

- **Symptom.** `node $S eval "1+1"` printed `2` and then took 10 s to return. Every command did, and `start` took 11 s.
- **Cause.** Each inspector request raced its reply against a 10 s timeout timer that was never cleared, and Node stays alive until every timer has fired.
- **Fix.** `app.mjs` exits as soon as the command is done. Commands now take about 50 ms, and a step waits for the page to stop changing instead of a fixed 800 ms.

### The IMAP copy tests took over a minute

2026-10-30. Fixed.

- **Symptom.** Each GreenMail copy test took about 80 s, and `cargo test --workspace` about 87 s.
- **Cause.** The IMAP socket had Nagle's algorithm on. Each APPEND is a short line, a wait for the server's go-ahead, and the message, so the small writes waited about 40 ms each on delayed ACKs. The tests also copied the 600-message archive, and each started its own container.
- **Fix.** `TCP_NODELAY` on the IMAP socket, one GreenMail container for the whole test run with a mailbox user per test, and the tiny archive in the copy tests. The copy tests take about 14 s and the whole suite about 23 s. The setting helps real servers too.

## Running the app after an upgrade

### `table save_target already exists` at launch

2026-10-30. Fixed.

- **Symptom.** `pnpm dev` panicked with `storage migration failed: rusqlite_migration error while executing query 'CREATE TABLE save_target (...)': table save_target already exists`. Fresh test folders opened fine, so the app-testing runs did not show it.
- **Cause.** Chunk 14b put the `approved_host` migration in the middle of the app's list, before `save_target`. A database that already had `save_target` counted the new entry as done and ran `save_target` again. The failed upgrade rolled back, so no data changed.
- **Fix.** `approved_host` moved to the end. Core and the Gmail plugin now have a test that fingerprints every released migration, so editing, removing, or moving one fails. A new migration goes at the end, and its fingerprint is added to that test.

## Mail servers

### A created IMAP folder cannot be opened

2026-10-30. Fixed.

- **Symptom.** The copy into GreenMail failed every folder with `EXAMINE failed. No such mailbox` right after creating it.
- **Cause.** async-imap already quotes mailbox names. The plugin quoted them again, so the server made a folder literally named `"Family"`, with the quotes, and the next command asked for `Family`.
- **Fix.** Pass plain names to `create`, `examine`, `status`, and `append`. Do not quote them in the plugin.

### The test script cannot fill a field that has only an aria-label

2026-10-30. Workaround.

- **Symptom.** `node $S type "Server" "127.0.0.1:44681"` printed `error: no field labelled "Server"`, and a later `type` threw `The HTMLInputElement.value setter can only be used on instances of HTMLInputElement`. The connect form kept its pre-filled `imap.fastmail.com`, so one wrong test password went to the real Fastmail server.
- **Cause.** `type` matches fields by their visible label. The connect form labels its inputs with `aria-label` and a separate text cell.
- **Fix.** Set the value through `eval` with the native setter and an `input` event, as in the app-testing skill, and check the Server field shows `127.0.0.1` before pressing "Allow and connect".

## Design frames

### Headless Chromium will not start in the sandbox

2026-10-29. Fixed.

- **Symptom.** `chromium --headless --screenshot=/tmp/t.png ...` printed `ERROR:chrome/app/chrome_main.cc:210] Failed to create a unique user data directory for headless.` and wrote no PNG.
- **Cause.** The sandbox only allows writes inside the workspace. Chromium makes its profile under `/tmp` by default.
- **Fix.** `tools/design/render.py` passes `--user-data-dir` under `.cache/chromium-design/` in the repo, one per frame, and deletes it after. The dbus and OOM-score errors it still prints are harmless.

### A re-rendered PNG still shows the old picture

2026-10-29. Workaround.

- **Symptom.** After changing a frame and rendering again, reading `docs/design/review/<area>/<frame>.png` showed the image from before the change. The file's time and hash had changed.
- **Cause.** The agent's image reader caches by path.
- **Fix.** Copy the PNG to a new name under `.cache/view/` and read the copy, such as `<frame>-2.png`, then `<frame>-3.png` on the next pass.

## Running the app

### Resume says "at checklist" but Accounts opens on Scan

2026-10-29. Fixed.

- **Symptom.** From the `gmail-scan-complete` scenario, the resume offer said `You left De-Google Gmail on Accounts, at checklist.` Resume opened Accounts on the Scan tab.
- **Cause.** Nothing read the saved item. The Accounts page always started on Scan. The shell also saved the place on every navigation with an empty item, so a tab the user picked was never kept. Only the scenario had written `checklist`.
- **Fix.** The shell keeps the saved item when the plugin and part have not changed (`apps/desktop/src/shell/Shell.tsx`). Accounts opens the saved tab and saves the tab the user picks as the item. With no saved tab, it opens the checklist once the scan is done, and the scan before that.

### The page process used all the memory and froze the VM

2026-10-27. Fixed.

- **Symptom.** The window stayed blank. Under XWayland the whole VM froze until a hard power-off. The kernel log (`journalctl -b -1 -k`) showed `Out of memory: Killed process ... (WebKitWebProces)` at 6.5 GB.
- **Cause.** The shell redirected by rendering `<Navigate>` inside the root route component. The redirect fired again on every render, so the page navigated in a loop and its memory grew without limit. Under Wayland, WebKit's watchdog killed the page first, which looked like a blank window.
- **Fix.** Redirects are in each route's `beforeLoad` in `apps/desktop/src/router.tsx`, never in a component. The guard reads the app state through `getState`, a ref that is updated as soon as a command returns.
- **Avoid it.** The agent runs the app under `MemoryMax=1500M` through the `app-testing` skill. To cap your own run: `systemd-run --user --scope -p MemoryMax=1500M ./target/debug/dealphabet-desktop`, with Vite already running.

### No window opens in the VM

2026-10-27. Outdated on 2026-10-28.

- **Symptom.** `pnpm dev` prints `MESA-EGL: warning: failed to get driver name for fd -1` and `ZINK: vkCreateInstance failed`, and no window appears.
- **Cause.** The VM had no 3D acceleration: `glxinfo -B` reported `llvmpipe`. WebKitGTK's DMA-BUF renderer needs a GPU.
- **Fix.** This VM now has a passed-through Quadro K620, and the window opens without the workaround. The page process opens `/dev/dri/renderD129` and the NVIDIA driver. WebGL 2 draws on that GPU. WebKit still reports the renderer as "Apple GPU"; that string is inside libwebkit and is not the device in use.
- **If it comes back.** On a machine with no GPU, `WEBKIT_DISABLE_DMABUF_RENDERER=1` still makes the window open by painting through shared memory.

### No inspector on right-click

2026-10-27. Workaround.

- **Symptom.** On Wayland, right-clicking the window shows no "Inspect Element".
- **Fix.** Add `WEBKIT_INSPECTOR_HTTP_SERVER=127.0.0.1:9222` to the run, open http://127.0.0.1:9222 in a normal browser, and pick the Dealphabet page. The agent's tool uses port 9333, so the two do not clash.

### WebKitWebProcess core dumps when the window closes

2026-10-27. Harmless.

- **Symptom.** `coredumpctl list` shows a `WebKitWebProcess` SIGABRT each time the app closes. The trace is in the `WatchDogQueue` thread.
- **Cause.** WebKit's watchdog aborts the page process when the app's side of the connection goes away. It is not a crash in our code.
- **Note.** The dumps fill `/var/lib/systemd/coredump` (4.2 GB after one evening). `sudo rm /var/lib/systemd/coredump/core.WebKitWebProces.*` clears them.

### The app shows "could not read its data folder" in a normal browser

2026-10-27. Expected.

- **Symptom.** Opening http://localhost:1420 in Chrome shows `Cannot read properties of undefined (reading 'invoke')`.
- **Cause.** The page calls the Rust backend through Tauri, which exists only inside the app window. The message means the UI loaded fine.

### Fast Refresh warning for appState.tsx

2026-10-27. Harmless.

- **Symptom.** Vite prints `Could not Fast Refresh ("useAppState" export is incompatible)` and reloads the page.
- **Cause.** `appState.tsx` exports a component and a hook together. Vite reloads the page instead of hot-swapping it.

### Text is not in Inter

2026-10-27. Workaround. Inter (`inter-font`) was installed on this machine on 2026-10-29, so the frames and the app both render in it here. The app still does not ship the font, so on a machine without it both fall back to the system font.

- **Symptom.** Screens use the system font, while the Lunacy frames use Inter.
- **Cause.** Inter is not installed, and the app does not ship font files. Shipping Inter (OFL license) is a choice to make when the ui-kit is reviewed.
- **Since 2026-10-29.** The HTML frames use the same font list as the app, so both render in the system font and a comparison no longer shows this difference. Installing `inter-font` would switch both.

## Building

### A shared target folder can give clippy another worktree's crate

2026-10-31. Workaround.

- **Symptom.** `cargo clippy` failed with `unresolved imports dealphabet_plugin_api::cap_tar_records` for a name the crate's `lib.rs` exports, while `cargo test` in the same worktree passed. A rerun failed the same way.
- **Cause.** Probably several worktrees using one `CARGO_TARGET_DIR`. Cargo seems to name a workspace crate's build files the same way in each worktree, so another session's check can replace this one's and still look fresh. The rebuild below cleared it, but the collision itself was not traced.
- **Fix.** Touch the crate that looks stale, such as `crates/plugin-api/src/lib.rs`, and run again. Suspect this when a name that plainly exists is reported missing, and other sessions are building.

### rusqlite and rusqlite_migration versions must match

2026-10-27. Fixed.

- **Symptom.** `cargo` fails with `package libsqlite3-sys links to the native library sqlite3, but it conflicts with a previous package`.
- **Cause.** `rusqlite_migration` 2.6 is built on `rusqlite` 0.40. Two versions of rusqlite cannot link SQLite twice.
- **Fix.** `rusqlite = "0.40"` in the root `Cargo.toml`. Upgrade both together.

### specta versions are pinned by tauri-specta

2026-10-27. Fixed.

- **Symptom.** `failed to select a version for specta`.
- **Cause.** `tauri-specta` 2.0.0-rc.26 requires exactly `specta` 2.0.0-rc.26 and `specta-typescript` 0.0.13.
- **Fix.** Pin those exact versions. Upgrade all three together.

### Tauri needs its icon files to compile

2026-10-27. Fixed.

- **Symptom.** `proc macro panicked ... failed to open icon .../icons/32x32.png`.
- **Fix.** `pnpm --filter @dealphabet/desktop tauri icon src-tauri/icons/icon.svg` makes the icon set from the SVG. The mobile and Windows Store icons it also makes are deleted.

## Agent environment

### A worktree session cannot sync with main after main changes `.claude/`

2026-10-30. Workaround.

- **Symptom.** The app's `sync_with_base_branch` refused a fast-forward with: `Merging main would change sandbox-protected files (.claude/agents/code-reviewer.md, ...) ... this repository's origin was pinned before the app asked them. Nothing was merged.`
- **Cause.** The desktop app takes protected `.claude/` files only from an origin the user has confirmed, and this repository's origin was pinned before the app started asking.
- **Workaround.** Ken confirms the origin under Help → Troubleshooting → Review Pinned Git Origins. Until then, a session can bring in the non-protected files it needs with `git checkout main -- <paths>`. Merging main later is clean, because those files match.

### The linker dies with signal 7, then tests say disk quota exceeded

2026-10-28. Workaround.

- **Symptom.** `collect2: fatal error: ld terminated with signal 7 [Bus error], core dumped`, then later `Disk quota exceeded` (`Os { code: 122 }`) from `tempfile::tempdir` or from the tool writing its own log. `df` still shows free space on `/`.
- **Cause.** `CARGO_TARGET_DIR` points at `/tmp/cursor-sandbox-cache/.../cargo-target`. That cache sits on the `/tmp` tmpfs. A workspace build of the desktop app fills it (about 9 GB). `/tmp` is 11 GB, so the linker and later temp files fail even though the root disk is fine.
- **Fix.** `env -u CARGO_TARGET_DIR cargo test --workspace`, and remove the cache if `/tmp` is still full: `rm -rf /tmp/cursor-sandbox-cache`.
- **Seen again 2026-10-29.** A plain `cargo clippy` filled the cache, then `cargo test` failed with `Disk quota exceeded` while compiling `tauri`, and with SQLite `disk I/O error` in seven Gmail tests. Removing the cache fixed both. Run clippy with `env -u CARGO_TARGET_DIR` too.

### Commands behave differently inside the agent's sandbox

2026-10-27. Workaround.

- **Symptom.** A server started by the agent is not reachable from the browser. Cargo builds land in a cache folder under `/tmp` instead of `target/`. `/dev/dri` is missing. `gh` reports an invalid token. Writing `.git/config` fails with "Device or resource busy". On 2026-10-29 a new crate (`tauri-plugin-opener`) failed to download with `failed to open /home/ken/.cargo/registry/cache/.../is-wsl-0.4.0.crate: Permission denied (os error 13)`, because the sandbox cannot write the cargo registry.
- **Fix.** Run those commands with the `all` permission: starting or testing the app, `gh`, git commands that write config or reach the network, and the first build after adding a crate. `CARGO_TARGET_DIR` can still point at the cache after that. Unset it when building the app the test script launches. See the next entry.

### The sandbox build cache fills /tmp, which is memory

2026-10-29. Workaround.

- **Symptom.** A long app-testing run went slow. Each `app.mjs eval` took about 10 seconds, and the app stopped at its 15-minute limit partway through. `df -h /tmp` showed a `tmpfs` at 58%, 6.4 GB of it in `/tmp/cursor-sandbox-cache`, and `free -h` showed 6.5 GB as shared memory.
- **Cause.** `/tmp` is held in RAM. Sandboxed cargo builds put their output in `/tmp/cursor-sandbox-cache`, which grows with every build. `/tmp` was not full, and the 10-second evals were not shown to come from it.
- **Fix.** Delete `/tmp/cursor-sandbox-cache/*` when it grows large. The next sandboxed cargo build starts from scratch. The 10-second eval is still open. Batching clicks into one `eval` does not work: React redraws only after the call returns, so the second click finds nothing, and a returned promise comes back as `{}`. Use one action per `eval` in a script, and restart with `start` (without `--fresh`) to keep the data after the time limit.

### A new command disappears when the app starts

2026-10-28. Workaround.

- **Symptom.** The page reports `commands.installPlugin is not a function`. After launch, `packages/plugin-client/src/bindings.ts` no longer lists the new command.
- **Cause.** `cargo build` wrote the binary under the sandbox cache because `CARGO_TARGET_DIR` was set. The test script starts `target/debug/dealphabet-desktop`. That older binary was still there, and a debug launch rewrites the bindings from itself.
- **Fix.** `env -u CARGO_TARGET_DIR cargo build -p dealphabet-desktop`, then start the app again.

### The Lunacy export says connection refused while Lunacy is open

2026-10-28. Workaround. Outdated 2026-10-29: Lunacy is no longer used. Frames are HTML, see [frames.md](../design/frames.md).

- **Symptom.** `export_reviews.py` fails with `Failed to get layers in area: Connection refused (localhost:31415)`, while the Lunacy MCP tools in the chat still answer.
- **Cause.** The agent's sandbox blocks the script from reaching Lunacy on localhost. It reads the same as Lunacy being closed.
- **Fix.** Run the export with the `full_network` permission.
- **Seen again 2026-10-29.** With `full_network`, the script reached Lunacy but failed after about 100 seconds with `RuntimeError: no image data for gm-accounts.png`. The same call outside the sandbox (`all` permission) returned the PNG in seconds. Run the export with `all`.
- **Seen again 2026-10-29, with `all`.** A full export ran for about 110 seconds, then stopped with `RuntimeError: no image data for gm-finish.png`. The frames before it were written. The document was also saved again during the next run, so `review_status.py` showed drift on frames written before that save. Running the full export once more finished in seconds and left every frame in sync. If it stops partway, run it again with no names, then check `review_status.py`.

### A review copy says in sync but shows unsaved changes

2026-10-28. Open. Outdated 2026-10-29: Lunacy is no longer used. Frames are HTML, see [frames.md](../design/frames.md).

- **Symptom.** `review_status.py` reports `in sync`, but the "design saved" time is older than the frame change, and the PNG shows the new drawing.
- **Cause.** The export reads the open canvas. The stamp hashes `Dealphabet.free` on disk. If the document was not saved after drawing, the copies are newer than the file the stamp vouches for.
- **Fix.** Save in Lunacy, then export again. The script does not check for an unsaved canvas.
- **Also.** The hash covers the whole file, so any save marks every frame as drift, not only the changed one. Exporting all frames brings them back in sync. Unchanged frames can come back a few pixels different (2 to 5 pixels in a 1280 by 800 PNG). Restore those PNGs with `git checkout` so the diff shows only real changes. Their stamps still match, because the stamp hashes the design file, not the PNG.

### A Lunacy update batch applies only its first item

2026-10-28. Workaround. Outdated 2026-10-29: Lunacy is no longer used. Frames are HTML, see [frames.md](../design/frames.md).

- **Symptom.** `update_layers` with many layers says `Updated 20 layers successfully`, but only the first change shows. The rest of the batch is unchanged.
- **Cause.** Seen when the first item renames a frame, and when an item sets a fill to `00000000`. The call still reports success.
- **Fix.** Rename a frame in its own call. Clear a fill with `"fills":[]`. Screenshot after each batch.

### Reordering a nested frame moves it to the section

2026-10-28. Workaround. Outdated 2026-10-29: Lunacy is no longer used. Frames are HTML, see [frames.md](../design/frames.md).

- **Symptom.** After `update_layers` on a nested header row with its full `layers` list, the row showed on the canvas over `gm-accounts-no-guide`, outside the detail pane.
- **Cause.** The update reparented the nested frame to the section root. `create_layers` with a parent also adds new children first, in reverse order, so a new item lands at the start of an auto-layout row.
- **Fix.** To reorder, delete the row and create it again inside its parent with its children in order. A frame created alone in a parent becomes its first child. After any reorder, list the section with `get_layers_in_area` and check that nothing new sits at its root.

### Lunacy ignores size, hidden, and auto-layout on an existing frame

2026-10-29. Workaround. Outdated 2026-10-29: Lunacy is no longer used. Frames are HTML, see [frames.md](../design/frames.md).

- **Symptom.** `update_layers` reports `Updated 5 layers successfully` for `"hidden":true`, a new `size`, or a new `autoLayout` on frames that already exist. The screenshot shows them unchanged. Text and `pos` changes in the same kind of call do apply.
- **Cause.** The update does not apply those frame properties. It still reports success.
- **Fix.** Delete the frame and create it again with the size and auto-layout it needs, including `fixWidth`. To place new pieces inside a frame with no auto-layout, give each one a `pos`. Screenshot after each batch.

### Lunacy delete fails with no reason, and undo is blocked

2026-10-29. Workaround. Outdated 2026-10-29: Lunacy is no longer used. Frames are HTML, see [frames.md](../design/frames.md).

- **Symptom.** `delete_layers` returned only `An error occurred invoking 'delete_layers'.` The layer stayed. Calling `undo` to back out a bad edit was rejected by auto-review, because the undo has no target and could revert more than the agent's own edit. Once, `update_layers` returned `net_http_request_timedout, 100`, but the edit had applied.
- **Cause.** The delete was called with `ids`. Its argument is `layerIds`. The tool does not say which argument is wrong. The other Lunacy tools take `ids`.
- **Fix.** Call `delete_layers` with `layerIds`. Fix a bad edit forward with `update_layers`, `delete_layers`, and `create_layers`, not `undo`. After a timeout, screenshot before retrying, since the edit may have landed.
- **Also.** A frame copied with `duplicate_layers` kept returning its old screenshot after new layers were created in it. A screenshot of the pane inside it showed the new layers. A new frame child sized `[0,0]` to hug its content stays at zero and hides what is inside it. Give every new frame its real size.

### A new menu or overlay is drawn under the panel it should cover

2026-10-29. Workaround. Outdated 2026-10-29: Lunacy is no longer used. Frames are HTML, see [frames.md](../design/frames.md).

- **Symptom.** `create_layers` reported `Created 1 layers successfully` for a category menu in `gm-accounts-reorder`, but the screenshot did not show it. Reading the frame showed the menu as its first child, under the detail panel.
- **Cause.** A layer created in a parent becomes its first child, and the first child is drawn at the bottom. This is the same rule as "Reordering a nested frame moves it to the section", seen as stacking rather than order.
- **Fix.** Create the overlay, then delete the layer it should cover and create that layer again from its own JSON with the same IDs. The redrawn layer goes under the overlay. Screenshot after.

### The Cursor browser and the OS crash

2026-10-27. Avoid.

- **Symptom.** The VM crashed while the agent drove the Cursor browser against the dev server.
- **Cause.** Probably the same memory runaway. The browser cannot reach the Tauri backend anyway.
- **Fix.** Test through the `app-testing` skill, never the Cursor browser.

### Lunacy's command line hangs

2026-10-27. Workaround. Outdated 2026-10-29: Lunacy is no longer used. Frames are HTML, see [frames.md](../design/frames.md).

- **Symptom.** `lunacy --help` never returns.
- **Fix.** Do not run it. The MCP server is `/usr/bin/lunacy -mcp`, speaking one JSON object per line. A `Content-Length` header is rejected. The `lunacy-export` skill already does this. If a frame is needed and Lunacy is closed, the `lunacy` skill uses the review copies only when `export.json` shows they still match the saved design. Otherwise it asks to open Lunacy with MCP enabled. Do not unzip the `.free` file.

### An app test says text is missing from the assistant panel

2026-11-01. Fixed by changing the test.

- **Symptom.** `expect About: the providers on screen` failed with the label plainly on screen, and a reply or a cleared topic looked late.
- **Cause.** `expect` reads what the page renders, so a CSS uppercase label reads as `ABOUT: ...`. The panel also polls every 1.5 s between replies. Setting `assistant_on` through `invoke` leaves the shell's state stale until a reload, and `eval` does not wait for a promise, so it prints `{}`.
- **Fix.** Expect the uppercase text, wait past one poll, and reload after setting app state from a test.
