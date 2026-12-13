# Troubleshooting

Issues we ran into, newest group first, so the next person (or agent) does not debug them again. How to run the app is in [development.md](../workflow/development.md). The agent's test tool is the `app-testing` skill in `.claude/skills/app-testing/`.

Add an entry in the same change that fixes an issue that took real debugging: a failed build, a crash, a blank screen, a tool that misbehaves, a sandbox or machine quirk. That includes issues fixed by a workaround and issues left open. A typo, or a compile error fixed on the first try, does not need one.

Each entry has a short title, the date, and a status (Fixed, Workaround, Open, Harmless, or Avoid). Then the symptom as the user or the agent saw it, with the exact error text, the cause, and the fix or workaround. Put it under the matching group, or start a new group. Do not renumber or delete old entries. Mark an outdated one instead.

## Workflow kit

### The kit's plugins were installed for other projects, not this one

2026-11-13. Fixed, found by kit v0.47.0's doctor.

- **Symptom.** `npx wf doctor` failed `Claude Code has the kit's plugins installed at the pinned tag: 7 to install or update`, each line `<plugin>@freeorbit-workflow is turned on but not installed`. In the session, the kit's skills, such as `commit` and `design-frames`, were not listed, though `.claude/settings.json` turned them on.
- **Cause.** A `--scope project` install is recorded in `~/.claude/plugins/installed_plugins.json` against one `projectPath`. The kit's plugins had entries only for other projects' folders, none for Freeorbit's, and bumping the `ref` in the settings installs nothing.
- **Fix.** Run the commands the doctor prints: `claude plugin marketplace add "freeorbit/freeorbit-workflow#<tag>" --scope project`, then `claude plugin install <plugin>@freeorbit-workflow --scope project` for each plugin. Start a new session to load them.
- **Check.** `npx wf doctor` says `The set-up is whole.` Run it after every kit upgrade.

### A trial copy of the kit changed another project's kit

2026-11-10. Fixed.

- **Symptom.** In Atlas NX, `npx wf doc:check` failed with `Cannot find module .../freeorbit-workflow/lib/configdoc.mjs`, a file no release of the kit had yet. Freeorbit's installed kit was also a mix of its tag's files and a branch's.
- **Cause.** pnpm hard-links each package file from one store on the machine, so the same kit file sits in every project that installed it, and in the store. The trial step `cp -r` of the kit's branch onto `node_modules/freeorbit-workflow` wrote through those links, into the store and into Atlas NX's install. The file `stat -c %h` showed 7 links.
- **Fix.** `rm -rf node_modules && pnpm install --force` in each project: pnpm checks the store and restores a changed file. Both installs then matched their tags, file for file, with `git archive <tag>` and `diff -rq`.
- **Avoid.** Never copy onto `node_modules`. Try a kit branch by running it from its checkout, `node <kit>/bin/wf.mjs <command>` from the project root, which reads the kit's own files and writes only the project's.

### The kit's plugin does not install from the committed settings

2026-11-08. Handled since kit v0.47.0: `wf doctor` checks the installed plugins and prints these commands (checked 2026-11-24).

- **Symptom.** With the marketplace and plugin in `.claude/settings.json`, `claude plugin install core@freeorbit-workflow --scope project` said `Plugin "core" not found in marketplace "freeorbit-workflow"`, and `marketplace update` said the marketplace was not found.
- **Cause.** On a machine that has not added it, a marketplace in the settings is only declared. The CLI does not fetch it until it is added. Separately, `claude plugin marketplace remove` also emptied that marketplace and its plugins from the committed settings.
- **Fix.** Run `claude plugin marketplace add "freeorbit/freeorbit-workflow#v0.1.0" --scope project`, then the install. The add writes the same settings shape, with the tag as `ref`. Never run `marketplace remove` on a project marketplace without checking `git diff .claude/settings.json` after.
- **Check.** `claude plugin list` shows `core@freeorbit-workflow`, version 0.1.0, scope project.

### pnpm records the kit as an HTTPS dependency

2026-11-08. Harmless, found in K1 of the workflow kit.

- **Symptom.** A `git+ssh://` dev dependency on the kit, then private, failed with `git ls-remote failed: remote: Repository not found` for `https://github.com/freeorbit/freeorbit-workflow.git/`.
- **Cause.** pnpm 12 resolves a GitHub git dependency over HTTPS, so the URL in the lockfile works on every machine. The repo did not exist yet.
- **Fix.** The dependency is written as `git+https://`. The kit repo is public, so any machine and CI fetch it with no credentials.
- **Check.** `pnpm install` adds `freeorbit-workflow 0.1.0`, and `npx wf config` prints the settings.

### A deferred screen review loses the chunk's new screens at the merge

2026-11-22. Fixed in kit v1.14.0 (checked 2026-11-24).

- **Symptom.** 39c deferred its screen review with 344 screens due. After the squash merge `npx wf screens scope` listed 322, and the 22 new screens were on neither list, though none was ever accepted.
- **Cause.** A picture with no mark is due from `origin/main` (`markOf` in the kit's `lib/screens/state.mjs`). Once its chunk is merged nothing has changed since `origin/main`, so it is not due.
- **Fix.** Kit v1.14.0: a screen with no mark stays due until an accept takes it, and v1.15.0 keeps a left-out screen due across branches. Before it, the workaround was to list the screen rows with no mark in `.cache/screens/state.json` and run them by name beside the next run.
- **Check.** Every row of the three `screens.md` files has a mark in the state file, or is on a due list.

### Kit v1.42 stopped the bump at the OpenCode sync and at doc:check

2026-12-07. Fixed in kit v1.43.2.

- **Symptom.** `pnpm kit:bump` to v1.43.1 stopped at `wf ai:sync failed` with `.opencode/commands/make-test-files.md: hand-written, and the kit would generate it; delete it`. With that cleared, `wf doctor` failed `docs are in step` with two `docs/workflow/ids.md: no story` lines, for the Uplink IDs in that doc's counting-on example.
- **Cause.** v1.42.0 generates an OpenCode command for each skill whose description says it is run as `/<its name>`, and its generated text drops `$ARGUMENTS`, which the `make-test-files` skill needs for its plugin id. The same version's `ids.md` gives two Uplink story numbers past the last one as its counting-on example, and Freeorbit's doc check reads them as stories that do not exist. A synced doc cannot be edited here: doc:check says it "differs from the kit outside its wf:local parts".
- **Fix.** Kit v1.43.2: a generated OpenCode command passes `$ARGUMENTS` for a skill with an `argument-hint`, so the hand-written `make-test-files` command is gone and the kit writes it; doc:check reads story and decision IDs only in a synced doc's wf:local parts, and the example names no ID. Until then, dropping "or invokes /make-test-files" from the skill's description kept the hand-written command.
- **Check.** `npx wf doctor` passes, and `/make-test-files uplink` in OpenCode still passes `uplink` to the script.

## Assistant

### OpenCode Go connects, then every chat fails

2026-11-02. Fixed.

- **Symptom.** Settings said "The service answered", and each question showed "The cloud service did not answer."
- **Cause.** Go answers `400 MissingSessionID` without an `x-opencode-session` header. Connect then only asked for a model list and passed on anything but a refused key, and the app hid the service's words.
- **Fix.** Every cloud request sends the app's name and a random id for each conversation. Connect sends one fixed test message, and a refusal shows what the service said.

### Playwright MCP gives the assistant nothing to read, or fails on the second call

- **Symptom.** Find a guide says it used the tool, but the steps and links are invented. A second Find says "Your tool could not do that."
- **Cause.** `browser_navigate` in v0.0.83 returns about 320 characters: the code it ran and a pointer to a snapshot file inside the container. The app makes one call, so it never reads the page. The second failure is the browser profile, still held by the first session.
- **Fix.** Start the server with `--isolated` for the second failure. The first needs a server whose tool returns text, which chunk 25 assumes. See Q-037 in [questions-resolved.md](questions-resolved.md).

### A model that fits the computer can still fail on its graphics card

2026-10-31. Fixed.

Symptom: `llama-server -ngl 99` exits with `ggml_vulkan: Device memory allocation of size 1069037712 failed` and `unable to allocate Vulkan0 buffer`, on a machine with enough ordinary memory.

Cause: the graphics card has less memory than the model needs, and `-ngl 99` puts every layer on it.

Fix: the start check in `crates/core/src/ai/fetch.rs` tries the card, then the processor with `-ngl 0`. On the 2 GB card in the test VM, Gemma 4 E4B ran on the processor at about 16 tokens a second, using 5.5 GB.

## Catalog tool

### A good guide stops at apply with an odd category error

2026-11-03. Fixed.

- **Symptom.** IRS never reached Review. Apply said "`` is not a known category." and the response stayed in `.cache/catalog/batch`.
- **Cause.** A known service's request has no category list, and the model answered `"category": ""` where the shape asks to leave it out.
- **Fix.** An empty category counts as left out. A response that fails stays on disk, so the next apply reads it at no model cost, or `x` on Choose services drops it so the next plan asks again.

## Agent tools

### A headless `opencode run` hangs with no output

2026-11-01. Workaround.

- **Symptom.** Under `timeout`, `opencode run --format json` wrote zero bytes and ended with exit 124. It hit some prompts and not others, in both service and `--standalone` runs.
- **Cause.** Most likely stdin: in a shell with no terminal, stdin stays open and the run can wait on it. Every hung run had stdin open, and the runs with it closed all finished. The exact trigger was not found, because some runs with stdin open finished too.
- **Workaround.** Run it with stdin from `/dev/null`.

### `chunks-done.md` lost 48 rows and no check failed

2026-11-05. Fixed.

- **Symptom.** `pnpm doc:facts status` said "Last done: none (0 done)". `chunks-done.md` held only chunks 28 to 34, with no title and no table header.
- **Cause.** Chunk 28's commit (PR #20) replaced the file with its own row instead of adding it. `chunkRows` reads only rows under a `| Chunk |` header, so `doc:check` saw no rows to fault, and later chunks added theirs to the stub.
- **Fix.** The 48 rows were restored from 7937bf6, and the newer rows added after them. `doc:check` now fails a row in `chunks-done.md` that sits outside the chunk table.

## UI

### A tick box with no words ignores a click on the box itself

2026-11-29. Fixed.

- **Symptom.** On Move, a folder's tick box did nothing when clicked; only a click on the folder's name ticked or unticked it.
- **Cause.** The Checkbox and Radio pieces kept their real input at 1px with `pointer-events: none` under the drawn box, so only a surrounding `<label>` turned a click into a tick. A box with no words sits in a plain span, and the folder table's label is the next cell (`htmlFor`), so a click on the box reached nothing.
- **Fix.** `Choice.module.css` lays the real input over the drawn box at its size, invisible, so it takes the click itself. A label around it still toggles once, since a click on a label's own control is not passed on again. The Move folder and calendar tables and the ship list had it; the contact list, wrapped in a label, did not.

### A native dropdown ignores the theme

2026-10-30. Fixed.

Symptom: the Model list in Settings opened with a bright blue selection and a system arrow, unlike the rest of the app. CSS on the `<select>` styled only the closed box.

Cause: WebKitGTK draws a `<select>` popup with the system toolkit, so the shared tokens do not reach it.

Fix: `Select` in `packages/ui-kit`, drawn with the tokens. Do not use a plain `<select>`.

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

### Narrow pictures with the stress look fail with "sh is not a function"

2026-11-13. Fixed in kit v0.48.2.

- **Symptom.** `npx wf screens <names>` failed every screen at its narrow-stress picture: `page …-narrow-stress.png: sh is not a function`, with the `.part0.png` and `.part1.png` files left behind.
- **Cause.** The kit's page stitching calls the driver's `sh` to join the parts, and the Tauri driver passes none.
- **Fix.** Kit v0.48.2 joins the parts with the kit's own `sh`.
- **Check.** `npx wf screens gm-accounts --narrow --stress` writes `gm-accounts-narrow-stress.png`.

### `wf done chunk` still says "run or defer the code review at HEAD" after a deferral

2026-11-13. Fixed in kit v0.48.1 (checked 2026-11-24).

- **Symptom.** After `npx wf ledger defer --at <HEAD>` and committing the ledger with the chunk, `wf done chunk` failed the review gate again.
- **Cause.** The gate wants `Last reviewed` or the deferral's `last at` to be HEAD itself. Committing the ledger makes a new HEAD, so a committed deferral can never name it.
- **Fix.** Kit v0.48.1 passes the gate when the named commit is on HEAD's history and every commit after it changes only the ledger, so commit the ledger edit with the chunk, as the skill says. Before it, the workaround was to run `wf done chunk` with the ledger edit uncommitted, then commit it alone.

### `cargo outdated` says everything is up to date when it is not

2026-10-30. Workaround.

- **Symptom.** `cargo outdated -R -w --format json` printed `"dependencies":[]` for every crate, and the list format printed "All dependencies are up to date, yay!". `zip` was locked at 2.6.1 while `cargo search zip` showed 9.1.3.
- **Cause.** Not confirmed. Every crate here takes its dependencies from the root with `dep.workspace = true`, and cargo-outdated 0.19.0 does not seem to follow that.
- **Workaround.** The `code-review-ledger` skill uses `direct-outdated.py` instead. It reads the versions each workspace crate resolves to from `cargo metadata` and compares them with `cargo search`.

## Testing speed

### A core chat test failed once in the full check and passes alone

2026-11-22. Open.

- **Symptom.** `pnpm check --all` failed once with `ai::chat::tests::a_refused_json_mode_is_asked_again_without_it`: left `("", Some("The cloud service did not answer. Check it in Settings, then try again."))`, right `("{}", None)`.
- **Cause.** Not found. The chunk changed no Rust. The test talks to a local stand-in server, and the full check runs four test binaries at once, so a slow answer under load is the likely cause.
- **What was done.** The test passed three times alone and the full check passed on the next run. If it fails again, look at the stand-in's timeout in `crates/core/src/ai/chat.rs` near line 572.

### Adding an own company folded the whole shipped list each time

2026-11-17. Fixed.

- **Symptom.** `the_large_mix_opens_with_its_counts` took 14.2 s; the build of `downlink-large-mix` spent about 7.6 s in its `save_own` loop. Timing each part of 500 calls: the list-name match 7.1 s (about 14 ms a call), the name check against my list 0.7 s, the list load, write, and re-read under 0.1 s together.
- **Cause.** Not the O(n) reads of my list. Each new name was matched against the shipped list by folding (NFD) every entry's name and every name it runs, on every add, so each add cost the same in the app as in the test.
- **Fix.** `CompanyList::named` folds the shipped list's names once into a map, keeping the first entry for each name as before; a loaded test list is folded per call. The test takes 6.1 s.
- **Check.** `cargo test -p freeorbit-testdata --lib the_large_mix_opens_with_its_counts`.

### The all-states test took 21 s, mostly waiting

2026-11-14. Fixed.

- **Symptom.** `every_38e_state_builds_and_opens_on_its_fixed_today` took 21.3 s wall but 4.2 s CPU, and `a_dropped_connection_fails_the_folders_and_a_retry_finishes_without_duplicates` 12.6 s wall on 0.18 s CPU. `freeorbit-testdata --lib` took 35 s. The waiting threads sat in `epoll_wait` and socket reads.
- **Cause.** Nagle's algorithm again, this time on the test side. The in-process mailbox stand-in writes each IMAP reply line as its own write, and `DropProxy` forwards each read as its own write, both on sockets without `TCP_NODELAY`, so a small write waited for the client's delayed ACK, about 40 ms each.
- **Fix.** `set_nodelay(true)` on each socket the stand-in accepts, and on both of the proxy's sockets. The two tests take 6.3 s and 2.6 s, and the binary 18.6 s.
- **Check.** A loopback test that is slow on little CPU: compare `time` real against user before looking for work to cut. The measurements were in `research/rust-test-speed.md`, now in git history.

### Every app-testing command took 10 seconds

2026-10-30. Fixed.

- **Symptom.** `node $S eval "1+1"` printed `2` and then took 10 s to return. Every command did, and `start` took 11 s.
- **Cause.** Each inspector request raced its reply against a 10 s timeout timer that was never cleared, and Node stays alive until every timer has fired.
- **Fix.** `app.mjs` exits as soon as the command is done. Commands now take about 50 ms, and a step waits for the page to stop changing instead of a fixed 800 ms.

### The data-folder tests took 24 seconds

2026-11-05. Fixed.

- **Symptom.** `crates/core/tests/data_folder.rs` took 24 s of the 57 s of Rust tests. Test times came in steps of about 2 s.
- **Cause.** Two. age tunes a passphrase's scrypt work factor to about a second, and each backup test seals and opens several. And `Gate::wait` did not check `quit` under its lock, so a `Core` dropped as the job thread began to wait missed the wake-up and waited the full 2 s.
- **Fix.** Test backups use work factor 2^10, through the `fast-backup-tests` feature, which a release build refuses to compile. `wait` checks `quit` under the lock, and `wake` takes it. The file now takes 2 s.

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

### A copied folder with a non-ASCII name counts 0 on the new provider

2026-11-13. Fixed in 38j2.

- **Symptom.** DS-GM-35's label `Receipts ✓` copies over IMAP to GreenMail without an error, but the count check then reads 0 messages in that folder.
- **Cause.** The app sends folder names as UTF-8, not in IMAP's modified UTF-7 (RFC 3501 §5.1.3), so the server files the mail under another name than the one the count asks for.
- **Fix.** `plugins/uplink/backend/src/mailbox_name.rs` encodes each name the app sends (CREATE, EXAMINE, STATUS, APPEND) and decodes each name LIST returns, so the app keeps UTF-8 names. Until then the copy tests left that label out.
- **Check.** The copy test sees `Receipts &JxM-` created on the stand-in, with its mail in it.

### A mail-server screen fails with "Failed to set up tap device in namespace"

2026-11-26. Open; waits on a reboot.

- **Symptom.** In 39h's screen runs, `gm-accounts-tell` and `gm-accounts-tell-confirm` failed to start with `Failed to set up tap device in namespace`, with four apps or one.
- **Cause.** The kernel was upgraded without a reboot: it runs 7.3.5, but only 7.3.6's modules are installed, so the `tun` module cannot load and rootless podman's network for the GreenMail container fails.
- **Fix.** Reboot, then shoot the two screens by name. Before a screen run, `uname -r` should match a folder in `/lib/modules/`.
- **Check.** `npx wf screens gm-accounts-tell gm-accounts-tell-confirm` shoots both.

## Design frames

### A frame differs from the app after a capture of the same markup

2026-12-09. Harmless.

- **Symptom.** At CH-89's chunk end, `dr-requests-rights-ai` wrapped its step row as Ask, Send / Wait, Follow up in the app and only Follow up in the frame. `dr-prepare-country-search` showed a clear button in the search field that the frame lacks. `pnpm design:capture` rewrote both frames and nothing changed in the pictures.
- **Cause.** Frames render in Chromium and the app in WebKitGTK. Text widths differ by a few pixels, which moves a wrap in a narrow row, and WebKit draws its own clear button in an `input type="search"`.
- **Fix.** None needed: accept the pair once a capture shows the markup is the same. Look for this before redrawing a frame by hand.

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

### A frame with a moving bar renders differently each time

2026-11-23. Fixed, found in 39b1.

- **Symptom.** `pnpm design:render` with nothing changed rewrote the PNGs of `app-launch` and `gm-prepare-providers-loading`, a different one on each run, 17 to 35 pixels apart.
- **Cause.** `frame.css` zeroed the motion tokens for what opens and eases, but a busy Progress and a busy button's mark loop on `--motion-progress` and `--motion-turn`. The picture caught them wherever they were. The loading frames came in with 39c, so nobody had rendered one twice.
- **Fix.** `frame.css` pauses every animation at its start. Four loading frames' bars moved to that start.
- **Check.** Render the loading frames four times: the same hashes each time.

### A gallery picture changes when a sample is added above it

2026-11-23. Fixed, found in 39b2.

- **Symptom.** `pnpm design:snapshots` said `FormRow: a setting with its note` changed after a sample was added to SearchField, which is above it on the sheet. On main's screens an added sample changed up to 81 of the 313 hashes, with nothing visibly different.
- **Cause.** The check shoots a screen as one picture and cuts it by sample. Chromium dithers a gradient, and smooths a curve, by where it is painted in its layer. A sample's place in the picture followed the samples above it.
  - 39b1's test moved the whole sheet, and the check lays samples out again before it shoots, so that test could not see it.
- **Fix.** Each sample gets a layer of its own (`will-change: transform`), so it paints from the same origin wherever it sits. Aligning samples on an 8, 16, or 64px grid did not fix it.
  - The baseline was shot again from main's screens, each sample keeping its decision.
  - A test in `snapshots.test.mjs` fails without the layer.

### The gallery's picture check failed once on two DateField samples

2026-11-23. Open, seen once in 39b2. Ken: leave it, and revisit if it happens again.

- **Symptom.** One `pnpm check` said `DateField: field, focus` and `DateField: its button, focus` had changed, with no change to either. The next run passed.
- **Cause.** Not known. It was the first check after each sample got a layer of its own, and whether that is related is not known.
- **What was tried.** About 150 more runs, alone, four at once, with every core busy, and inside `pnpm check`: none failed.
- **If it happens again.** Run `pnpm design:snapshots --show` before anything else, to keep the differing picture, and never accept it to make the check pass.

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
- **Avoid it.** The agent runs the app under `MemoryMax=1500M` through the `app-testing` skill. To cap your own run: `systemd-run --user --scope -p MemoryMax=1500M ./target/debug/freeorbit-desktop`, with Vite already running.

### No inspector on right-click

2026-10-27. Workaround.

- **Symptom.** On Wayland, right-clicking the window shows no "Inspect Element".
- **Fix.** Add `WEBKIT_INSPECTOR_HTTP_SERVER=127.0.0.1:9222` to the run, open http://127.0.0.1:9222 in a normal browser, and pick the Freeorbit page. The agent's tool uses port 9333, so the two do not clash.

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

## Testing

### `testdata stale --chunks` said none for every CH- chunk

2026-12-09. Fixed.

- **Symptom.** At CH-89's chunk start, after five Downlink stories changed, `npx wf testdata stale downlink --chunks CH-89,CH-80` printed `none`, while `stale downlink` without `--chunks` listed all five. `journeys --chunks` was empty the same way.
- **Cause.** `chunk_stories` in `tools/testdata/src/coverage.rs` read only chunk ids that start with a digit (`13. Gmail: setup`) and took the stories from the second column. The build order's `CH-89 | Legal fixes | DR-07, ...` rows start with `CH-` and have a Title column first, so every CH- chunk matched nothing, and chunk starts since the rename skipped the refresh without a word.
- **Fix.** `--chunks` takes `CH-89` or `89`, and the Stories column is found from each table's header. Test `chunks_read_ch_ids_and_a_title_column`. If `stale --chunks` says none just after a story edit, compare it with `stale <area>` alone.

### A shipped guide fails a screen whose Reach names a count

2026-11-20. Fixed, 37y.

- **Symptom.** The deep screen run failed `FAILED gm-guides-run: a step failed: FAIL 4. click "Fetch" in "Fetch guides for 32 services?": nothing clickable with text "Fetch" in Fetch guides for 32 services?`. The button was there, and the code around the dialog had not changed.
- **Cause.** The chunk added a shipped guide for Spotify (`plugins/uplink/data/services/spotify.toml`). The `gmail-gtab-first-open` scenario has Spotify, so Find new listed 31 services, not 32. A click's `in <group>` must match the group's label exactly, so the dialog titled "for 31 services?" was not found. `wf app text` on the scenario showed `Guides31 to find` and `Fetch guides for 31 services?`.
- **Fix.** The Reach in `docs/plugins/uplink/design/screens.md` now names 31. A guide added to `plugins/uplink/data/services/` can change counts in any scenario holding that service: search the screen lists for the old count. A named run replaces the last run's list, so run the deep run again before `--accept`.

### Two scenario tests fail now and then in a full run

2026-11-14. Fixed.

- **Symptom.** In `cargo test -p freeorbit-testdata` or `pnpm check`, `scenarios::tests::the_missing_folder_is_named_and_gone` or `scenarios::ai_off::every_state_but_the_ai_ones_opens_with_ai_off` failed once in a while with `folder-missing: The app could not update its saved data. Restore a backup, or install the version you had.`, and passed on rerun. `freeorbit_testdata-<hash> scenarios:: --test-threads=16` in a loop failed 26 runs in 30.
- **Cause.** The `folder-missing` scenario made its gone folder with `core.data_dir().with_file_name("freeorbit-moved-away")`. Every `tempfile::tempdir()` sits straight in `/tmp`, so every build shared `/tmp/freeorbit-moved-away`. Both tests build `folder-missing`, and when they overlapped, one build's `remove_dir_all` took the database away while the other was opening and migrating it.
- **Fix.** The scenario makes `moved-away` inside its own data folder, so no two builds share a path.
- **Avoid.** A scenario or test writes only inside its own data folder, never beside it.
- **Check.** The `scenarios::` loop above passed 30 runs in 30 after the fix. If either test fails again in a full run, look for another path two builds share.

### The test-data tool skipped area folders, read the wrong fixture column, and dropped story ids

2026-11-13. Fixed.

- **Symptom.** `wf testdata refresh-close uplink GM-16 GM-29 …` recorded only GM-16, and `stale` still listed the rest. After the Guides tab spec moved into `test-data/guides-tab/`, the index showed its stories as `none`, and `journeys` said DS-DR-22's states were `not in Journey states`.
- **Cause.** Four parsing assumptions in `tools/testdata`:
  - `route` and `covered` read only the first argument after the plugin, so space-separated ids were dropped without an error.
  - `areas::read` listed only the folder's top-level files.
  - `covered` and the journey parser took a fixture's stories from the third column, which the pilot tables use for Expect.
  - The journey parser read states only from a `- \`name\`` list, and the designer wrote them as a table.
- **Fix.** Ids are read from every argument. Area folders one level down are read, and one index row stands for a folder. The stories column is found by its `Covers` or `Stories` header. States are read from a list or a table. Each has a test.
- **Check.** `cargo test -p freeorbit-testdata`, and `wf testdata stale uplink` lists only stories the spec does not cover.

### GreenMail fails with "host port was already assigned"

- **Symptom.** A GreenMail test fails once in a while with that line, and passes on rerun.
- **Cause.** Each free port is let go as soon as it is found, so the IMAP and SMTP asks can return the same port.
- **Fix.** `Greenmail::run` asks again until the two differ.

### The GreenMail tests took 10 s longer on every run after the first

2026-11-05. Fixed.

- **Symptom.** One GreenMail test took about 12 s alone, and the `freeorbit-testdata` tests took 5.6 s on one run and 15.7 s on the next, with no code change.
- **Cause.** Each run leaves its shared container up, and the next run clears it with `podman rm -f`. GreenMail ignores SIGTERM, so podman waited its 10 s stop timeout before SIGKILL. The server itself was ready in 0.65 s.
- **Fix.** `podman rm -f -t 0` everywhere in `greenmail.rs`. A test alone takes about 2 s, and the binary about 5.6 s on every run.

## Building

### A full check fails to resolve the UI packages after a filtered install

2026-11-28. Avoid, CH-50.

- **Symptom.** `pnpm check --all` failed build, ui tests, tools, kit styles, and icon set, with: `Rolldown failed to resolve import "@tanstack/react-virtual" from ".../packages/ui-kit/src/hooks/useRowWindow.ts"`.
- **Cause.** The first install in a new worktree was `pnpm install --filter @freeorbit/site`, which installs only that package's dependencies, so the other workspace packages had none.
- **Fix.** Run a plain `pnpm install` after adding a workspace package or a dependency, never a filtered one, then the check again. CI may filter, since it builds only that package.

### sccache gives a new worktree no cache hits

2026-11-14. Avoid: sccache does not speed up a new worktree's first build.

- **Symptom.** With sccache's cache warm from one worktree, a cold `cargo test --workspace --no-run` in another took 107 s against 105 s with an empty cache, and `sccache --show-stats` showed 31 hits and 558 misses.
- **Cause.** rustc names each dependency by its absolute path in the build folder (`--extern name=<target>/debug/deps/…`), and sccache keys on those paths, so a build folder at a new path misses for every crate that has dependencies. `SCCACHE_BASEDIRS` did not change that for Rust.
- **Fix.** None in sccache. It hits only when the same build folder is rebuilt (37 s). The runs were in `research/rust-test-speed.md`, now in git history.

### The Windows setup fails to build on Ubuntu 22.04

2026-11-03. Avoid: build on Ubuntu 24.04.

- **Symptom.** Cross-building with `pnpm tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc --bundles nsis` compiled the app, then `makensis` stopped: `!include: could not find: "Win\RestartManager.nsh"` and `Failed to bundle app with makensis`.
- **Cause.** Tauri's installer script includes `Win\RestartManager.nsh`, which NSIS ships from 3.09. Ubuntu 22.04 has NSIS 3.08, and Tauri's own `nsis-3.zip` is 3.08 too.
- **Fix.** Use `ubuntu-24.04`, whose `nsis` package is 3.09. `CI=1` also fails, with `invalid value '1' for '--ci'`, so set `CI=true`. The warning `-OUTPUTCHARSET is disabled for non Win32 platforms` is harmless.

### A shared target folder can give clippy another worktree's crate

2026-10-31. Workaround.

- **Symptom.** `cargo clippy` failed with `unresolved imports freeorbit_plugin_api::cap_tar_records` for a name the crate's `lib.rs` exports, while `cargo test` in the same worktree passed. A rerun failed the same way.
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
- **Fix.** `pnpm tauri icon src-tauri/icons/icon.svg`, run in `apps/desktop`, makes the icon set from the SVG. The mobile and Windows Store icons it also makes are deleted.

### The target folder grows to 39 GB in a week

2026-11-03. Workaround.

- **Symptom.** `target/` held 39 GB of the 81 GB used, with `target/debug/deps` at 33 GB. It held 157 linked test and app binaries, with most test crates built about 6 times. The `disk-check` skill found 0 stale files to remove.
- **Cause.** A dependency change gives dependent binaries a new filename and leaves the old ones behind. `cargo test -p <crate>` and `cargo test --workspace` also turn on different dependency features, so each test binary exists twice. The stale copies are newer than the week `disk-check` waits for. This comes from replaying cargo's unit graph at the 21 dependency-changing commits, because `cargo clean` had already removed the files.
- **Fix.** `debug = "line-tables-only"` in `[profile.dev]` cut the `freeorbit-core` test binary from 145 MB to 44 MB. Backtraces keep file and line numbers, but a debugger cannot show local variables. To debug with one, build with `CARGO_PROFILE_DEV_DEBUG=true`. The copies still build up, so run `cargo clean` when `target/` is large. It needs a full rebuild and no download. `CARGO_RESOLVER_FEATURE_UNIFICATION=workspace` did not remove the `-p` split.

### The Check workflow's first run failed every group at npx

2026-12-03. Fixed: Node goes into its own folder.

- **Symptom.** Each group's `npx wf check --group <name>` stopped at once with `npm error Class extends value undefined is not a constructor or null`. `pnpm install` before it had passed.
- **Cause.** The setup unpacked Node 24 over `/usr/local`, where the runner's own Node and npm live. The new npm's files mixed with the old one's, so npm failed to load. pnpm comes through corepack, not npm, so it still worked.
- **Fix.** Unpack Node into `$RUNNER_TEMP/node` and add its `bin` to `$GITHUB_PATH`, so the next steps use it whole (D-APP-164).
- **Check.** Every group's job gets past `npx wf check`.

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
- **Cause.** `cargo build` wrote the binary under the sandbox cache because `CARGO_TARGET_DIR` was set. The test script starts `target/debug/freeorbit-desktop`. That older binary was still there, and a debug launch rewrites the bindings from itself.
- **Fix.** `env -u CARGO_TARGET_DIR cargo build -p freeorbit-desktop`, then start the app again.

### The Cursor browser and the OS crash

2026-10-27. Avoid.

- **Symptom.** The VM crashed while the agent drove the Cursor browser against the dev server.
- **Cause.** Probably the same memory runaway. The browser cannot reach the Tauri backend anyway.
- **Fix.** Test through the `app-testing` skill, never the Cursor browser.

### An app test says text is missing from the assistant panel

2026-11-01. Fixed by changing the test.

- **Symptom.** `expect About: the providers on screen` failed with the label plainly on screen, and a reply or a cleared topic looked late.
- **Cause.** `expect` reads what the page renders, so a CSS uppercase label reads as `ABOUT: ...`. The panel also polls every 1.5 s between replies. Setting `assistant_on` through `invoke` leaves the shell's state stale until a reload, and `eval` does not wait for a promise, so it prints `{}`.
- **Fix.** Expect the uppercase text, wait past one poll, and reload after setting app state from a test.

### The first start after a package rename shows a missing binding

2026-11-03. Workaround.

- **Symptom.** Right after chunk 19g renamed the plugin's UI package and folder, the first `start` showed `Importing binding name 'commands' is not found.` and no page. `bindings.ts` was intact.
- **Cause.** Not confirmed. The likely cause is Vite's first load after a renamed workspace package: it re-optimizes while the debug launch rewrites `bindings.ts`.
- **Fix.** `node $S stop`, then `start` again. The second start loaded every page.

### The Windows SDK tree hash changes between identical downloads

2026-11-04. Fixed.

- **Symptom.** With `XWIN_SDK_VERSION` and `XWIN_CRT_VERSION` fixed, two test builds that each downloaded the SDK gave different tree hashes. The first count of regular files was 23,042, and a later one 6,123. `find -L` then stopped with "File system loop detected" on `sdk/include/10.0.26100`.
- **Cause.** xwin writes case variants of its file names as links, and which variant is the real file differs between downloads. Some are links to a parent folder, so following them loops. `DONE` and `cmake/` are written on the runner. The first hash read only regular files under every folder.
- **Fix.** Hash the real files under `xwin/crt` and `xwin/sdk`, each path in lower case, and leave out `DONE` and `cmake/`. Two fresh downloads then gave the same 6,120 files and hash. A failed check uploads the file list as an artifact.

### The Windows setup shows the default NSIS icon

2026-11-04. Fixed, not yet seen in a Windows build.

- **Symptom.** The app had an `icon.ico`, but the setup and uninstaller would use NSIS's own icon.
- **Cause.** Tauri's NSIS template sets `MUI_ICON` only when `bundle > windows > nsis > installerIcon` is set, and the same for `uninstallerIcon`. It does not fall back to the bundle icon. The template is inside `@tauri-apps/cli`'s native module, and `strings` on it shows the check.
- **Fix.** Both are set to `icons/icon.ico` in `tauri.conf.json`.
- **Also.** `tauri icon` reads the SVG with a strict XML parser, which rejects `--` inside a comment.

### The AppImage has no taskbar icon under Wayland

2026-11-04. Fixed on Ken's computer. For others, it needs the AppImage installed.

- **Symptom.** On KDE Plasma 6.8 under Wayland, the running app showed a blank taskbar icon. Under X11 it showed the right one.
- **Cause.** Under Wayland the window has no icon of its own. KWin looks up the window's app_id, `freeorbit-desktop`, as an installed desktop entry or theme icon. An AppImage that was only run installs neither. The entry inside it is named `Freeorbit.desktop`, so it would not match the app_id even if copied as is. Plasma's panel also kept an earlier miss until icons were reloaded.
- **Fix.** Install the icons from the AppImage as `~/.local/share/icons/hicolor/<size>/apps/freeorbit-desktop.png`, and the entry as `~/.local/share/applications/freeorbit-desktop.desktop`, named after the app_id. AppImage tools such as Gear Lever install the icons under the `Icon=` name, which is the app_id, so they work too. To clear a cached miss without logging out, run `dbus-send --session --type=signal /KIconLoader org.kde.KIconLoader.iconChanged int32:0`.
- **Check.** `kiconfinder6 freeorbit-desktop` prints the installed icon. A KWin script that prints `resourceClass` and `desktopFileName` shows the app_id the window sent.

### A screen shows "could not update its saved data" after a migration

2026-11-05. Fixed by rebuilding.

- **Symptom.** In the screen review, every Downlink Requests screen showed "The app could not update its saved data", and the Reach steps found no list rows. Both databases were at their latest migration.
- **Cause.** `app.mjs` runs `target/debug/freeorbit-desktop` as it is. The binary was hours old, from before chunk 31's migration, so it met a database newer than it knew. The words point at the user's data, not at the build.
- **Fix.** `cargo build -p freeorbit-desktop` before the screen review, as the `app-testing` skill says. The pictures were right once it was rebuilt.

### GreenMail stops answering after a mail-server scenario starts

2026-11-06. Open, worked around by starting GreenMail again.

- **Symptom.** During the Uplink E2E replay, an IMAP connect from `gmail-imap-ready` said "The connection dropped" against the GreenMail that `greenmail start` had reported. A second `greenmail start` printed new ports.
- **Cause.** The mail-server scenarios (`gmail-move-folder-failed`, `gmail-notify-partial-fail`, `gmail-advanced-imap`, and others in `mail_server_states.rs`) start their own GreenMail to build the state, and stop it when done. It uses the same container name, `freeorbit-greenmail`, as the app-testing one, so building one of these states replaces and then stops the server the app was using.
- **Fix.** None yet. Run `cargo run -p freeorbit-testdata -- greenmail start` again after `start --fresh --scenario` with one of those states, and use the ports it prints. A separate container name for scenario builds would end it.
- **Check.** `podman ps --format '{{.Names}} {{.Ports}}'` shows the ports `freeorbit-greenmail` has now.

### A test click cannot copy, and a typed field never blurs

2026-11-06. Open: a limit of the test tool, not fixed.

- **Symptom.** In the Uplink E2E replay, Copy the addresses showed "Could not copy" (E2E-040), and a count typed on Check the copy stayed "Type the count." after clicking the next field (E2E-034).
- **Cause.** `app.mjs` clicks with `element.click()` and types by setting the value, so the page sees no trusted user gesture and no focus change. WebKitGTK's clipboard refuses a write without a gesture, and a field that never had focus never fires `blur`.
- **Fix.** Check the copy now checks a count shortly after typing stops, so it no longer depends on blur. The clipboard has no fix from the tool: a real click is needed to see "Copied".
- **Check.** By hand, press Copy the addresses on `gmail-notify-guided`, and the button says Copied.

### A new row of buttons sits at the right of its box

2026-11-07. Fixed in chunk 35.

- **Symptom.** On the Unsubscribe tab, the Unsubscribe and Write my own buttons in "From your mail" sat at the right edge, not under the text as the frame draws them.
- **Cause.** The new style was named `.actions`, a class `ServiceGuide.module.css` already had for the header's actions, with `margin-left: auto`. A CSS module scopes names per file, not per rule, so both rules applied.
- **Fix.** The new class is `.mailActions`. Search the module for a class name before adding one.
- **Check.** `node .claude/skills/screen-review/scripts/screens.mjs gm-accounts-unsubscribe` shows the buttons on the left, beside each other.

### A page loses its padding after a style value is changed

2026-11-08. Fixed in chunk 36a.

- **Symptom.** In the app, every page header sat flush against the sidebar and the top of the window, while the frames looked right.
- **Cause.** Snapping spacing to tokens turned `var(--header-end-gap, 0px)` into `var(--header-end-gap, 0)` inside a `calc()`. A unitless `0` cannot be added to a length, so the whole `padding` declaration was dropped as invalid, with no error.
- **Fix.** The fallback is `0px` again. A zero that is added or taken away inside `calc()` keeps its unit.
- **Check.** `node .claude/skills/screen-review/scripts/screens.mjs app-settings` shows the page title indented from the sidebar.

### Parallel screen-review apps shoot blank or half-loaded pages

2026-11-08. Fixed in chunk 35h.

- **Symptom.** With four apps shooting at once, some pictures were blank white, and some `page` steps failed with `window.__pageBox` undefined. One app alone never did this.
- **Cause.** Each debug launch rewrote `bindings.ts`, even when nothing in it changed, and Vite reloaded every window it serves. Another app's start landed a reload in the middle of a shot.
- **Fix.** The app writes the bindings only when they differ. Each parallel app also runs on its own `kwin_wayland --virtual` display, so no window covers another.
- **Check.** `node .claude/skills/screen-review/scripts/screens.mjs --all --jobs 8` ends with no FAILED lines, and its default pictures match a `--jobs 1` run.

### A mail-server scenario fails inside a private mount

2026-11-08. Fixed in chunk 35h.

- **Symptom.** In a parallel screen review, ten scenarios that start GreenMail failed with `cannot set up namespace using "/usr/bin/newuidmap"`.
- **Cause.** A second app sees its data at the first app's path through `PrivateUsers=yes` and `BindPaths`. Podman cannot make its own user namespace inside that one.
- **Fix.** Scenarios are built outside the mount, at the shared path, one app at a time under a lock, then copied to the app's own folder. Only the app itself runs in the mount.
- **Check.** The same `--all --jobs 8` run shoots `gm-overview-waiting` and `gmail-move-folder-failed`.

### A model's answer is missing from a screen picture

2026-11-08. Fixed in chunk 35f.

- **Symptom.** With eight apps shooting at once, most assistant screens showed "Thinking…" instead of the stand-in model's answer, though one app alone showed it after `wait 500`.
- **Cause.** The answer reaches the panel some time after the request, and under load that took longer than the fixed wait. An answer put into a text box, such as a draft or a reworded letter, is also not in the page text, so waiting for its words never ends.
- **Fix.** A Reach waits with `until <text>`, up to 10 seconds, for words the answer brings: the answer's own words in the panel, or a button that comes with it, such as "Back to the template" or "Keep mine".
- **Check.** `node .claude/skills/screen-review/scripts/screens.mjs gm-prepare-ai dr-requests-letter-ai gm-accounts-tell-draft --wide` shows each answer.

### The stand-in model answers with an old script

2026-11-08. Fixed in chunk 35g.

- **Symptom.** After adding the update feed to the stand-in and rebuilding, the app said "Could not reach the update server", and `curl 127.0.0.1:11435/update/latest.json` answered "Ollama is running".
- **Cause.** The stand-in runs as a user unit until stopped, from the binary that started it. A start found the port answering and left the old build in place.
- **Fix.** The stand-in answers `/stand-in/build` with its binary's size and time. `model start` compares that with its own and restarts a stand-in from another build.
- **Check.** Rebuild `freeorbit-testdata`, run `target/debug/freeorbit-testdata model start`, and `curl -s 127.0.0.1:11435/stand-in/build` names the new binary.

### Live mail screens show failures from an earlier scenario build

2026-11-08. Fixed in chunk 35j.

- **Symptom.** In the deep screen review, finished and watch screens showed "This app could not reach your new mailbox", and the running-copy overview showed "5 folders failed" in its Narrow picture only.
- **Cause.** Every scenario kept its sign-ins for the app, even ones made against a GreenMail started for the build alone, which was gone when the app opened. And a copy started in one app session made its new folders, so the next session's copy into the same user failed on them.
- **Fix.** A scenario keeps its sign-ins only when it names a server that lasts, the screens' GreenMail or the stand-in. The running-copy scenarios copy Inbox only, which every session adds to, and each has its own mailbox user.
- **Check.** `node .claude/skills/screen-review/scripts/screens.mjs gm-overview-running gm-finish-done --wide --narrow` shows a copy running and no failure line.

### A parallel screen review fails with "the shared data path stayed locked"

2026-11-09. Fixed in K3e3, kit v0.9.0.

- **Symptom.** `pnpm screens <names> --jobs 2` waited two minutes, then failed every screen with "the shared data path stayed locked; remove /tmp/freeorbit-agent/data.lock if no run is going". No lock file was there.
- **Cause.** A second instance takes its lock by making `/tmp/freeorbit-agent/data.lock`. After a reboot `/tmp/freeorbit-agent` did not exist, since only instance 0 makes it, and a parallel run starts instances 1 and up only. Each make failed for the missing parent, not for a held lock, so it retried until the timeout.
- **Fix.** The kit's `wf app` makes the lock's parent folder before taking the lock.
- **Check.** With `/tmp/freeorbit-agent` removed, `pnpm screens gm-accounts app-settings dr-overview --wide --jobs 2` shoots all three.

### doc:check fails with ENOENT on a deleted doc

2026-11-14. Fixed by kit v1.18.0 (checked 2026-11-24).

- **Symptom.** After the prune deleted `assess/read-faults.md`, `npx wf doc:check` stopped with "ENOENT: no such file or directory, open '…/read-faults.md'".
- **Cause.** doc:check lists docs from git's index, then opens each, so a tracked file deleted on disk but not yet staged breaks it.
- **Fix.** The kit now skips a doc deleted on disk: doc:check finishes and names any link to it, such as `README.md: no file <name>.md`. Before it, the workaround was to stage the deletion with `git rm --cached <path>`.
- **Check.** `npx wf doc:check` finishes and prints its warnings.

### The test-data designer refuses every file in a chunk's worktree

2026-11-14. Fixed in kit v0.64.1.

- **Symptom.** In 38g, the designer stopped at its first read with "test-data-designer is blind (W-08): …/freeorbit-38g/.workflow/config.json is outside the project."
- **Cause.** The kit's guard hook takes `CLAUDE_PROJECT_DIR` as the project, before the working directory. That stays the checkout the session started in, so moving the session into the worktree does not help.
- **Fix.** Kit v0.64.1: the guard's root is the nearest folder up from the call's cwd that is the project or a worktree of the same repo, with a `.workflow/config.json`. Run the designer from a session in the chunk's worktree. Before it, 38g copied the files into the main checkout and restored it after.
- **Check.** Fed a designer's Read with the worktree as cwd, the 0.64.1 guard allows `docs/app/user-stories.md` there and still refuses `tools/testdata/src/main.rs`.

### The format check fails on files nobody changed

2026-11-15. Fixed by reformatting.

- **Symptom.** On the kit v0.80.0 move, `pnpm check` failed format on `crates/core/src/app/look.rs`, which the branch did not touch and which passed hours before.
- **Cause.** The system Rust moved from 1.99.1 to 1.100.0 that afternoon (pacman), and the new rustfmt lays out the `choice!` macro calls one argument a line.
- **Fix.** `cargo fmt`, committed with the change that met it. Check `/var/log/pacman.log` for a rust upgrade before looking further.
- **Check.** `cargo fmt --check` passes.

### Screens fail with "The app could not update its saved data"

2026-11-15. Worked around.

- **Symptom.** In 38j2, 13 of 20 named `npx wf screens` runs failed at their second step ("no field labelled Server", "nothing clickable with text Pick all"). The page under the scenario showed "The app could not update its saved data. Restore a backup, or install the version you had."
- **Cause.** `target/debug/freeorbit-desktop` was built before migration 0021 was added. The scenario is built by the testdata binary, which knew 21 migrations, so the old app found its plugin database ahead of its own migrations and refused it. `cargo test` had not rebuilt the desktop binary.
- **Fix.** `cargo build -p freeorbit-desktop`, then run the screens again. After adding a migration, build the desktop binary before a screen run.
- **Check.** `pnpm -s app db uplink "PRAGMA user_version"` matches the count in `plugins/uplink/backend/migrations/`, and the screens reach their state.
- **Again, 38v, 2026-11-21.** A deep run on virtual displays failed every screen with only "could not start"; `journalctl --user -u freeorbit-agent-app-1` showed the setup panic with this message. The schema reset to one migration, and the desktop binary was older. Same fix.

### A screen run hangs after WebKitWebProcess segfaults in the NVIDIA driver

2026-11-15. Worked around, open.

- **Symptom.** During `wf screens --chunk 38j3` with 8 jobs, one job never finished. `coredumpctl list` showed `WebKitWebProcess` SIGSEGV, and once `freeorbit-desktop` too; the app stayed up with no web process, so its screens waited until stopped, then failed with "could not start".
- **Cause.** The stack is in `libnvidia-eglcore.so.580` under `libwebkit2gtk-4.1`: the NVIDIA EGL driver crashes while WebKit composites on a virtual display. Not our code. It came with 8 apps at once and not with 4, so it looks like load on the driver.
- **Fix.** `screens.jobsMax` is 4 in `.workflow/config.json` (Ken, 2026-11-15). A hung job is cleared by stopping its `target/debug/freeorbit-desktop` and shooting its screens again by name. If it comes back at 4, try `WEBKIT_DISABLE_DMABUF_RENDERER=1` for screen runs.

### app-model-partial fails with "A job is still stopping"

2026-11-15. Worked around, open.

- **Symptom.** In 38i3, `cargo test -p freeorbit-testdata --lib app::models` failed every time after 30 seconds: "app-model-partial: A job is still stopping. Try again in a moment." It failed on `main` too, which had passed at 38i2's chunk end.
- **Cause.** The stand-in sent the held file's first 42% in one write, then held the rest. When the socket buffers take it all at once, the app's download reads every byte before the pause comes, and then waits in a read that never returns. A pause is checked between reads, so it cannot reach that one, and `pause_all_jobs` gives up after 30 seconds. Whether the buffers take it all is the machine's, so the test passed one day and failed the next.
- **Fix.** The stand-in sends the 42% in 42 slices over about two seconds, so a pause lands while the app is still reading (`tools/testdata/src/stand_in/files.rs`). Open: a real server that stalls mid-download blocks a pause the same way, and with it a folder move or a backup, for 30 seconds (Q-135).
- **Check.** `cargo test -p freeorbit-testdata --lib app::models` passes three times in a row.

### A cached scenario copy differs from its build, or temp folders pile up

2026-11-17. Fixed in 37i.

- **Symptom.** With the scenario cache on, nearly every scenario fell back to a fresh build ("a copy differs from the build"), so the run got slower, not faster. Separately, `/tmp` held over 1,400 `.tmp*` folders, about 730 MB, after a few runs.
- **Cause.** Three things.
  - A plugin's `stored_label` shrinks once a closed Core folds its write-ahead log in, so it never matched.
  - Most Uplink states keep absolute paths into their own folder, such as the Takeout archive's, so a copy named the built folder.
  - Built folders were `TempDir`s held in a static, which Rust never drops.
- **Fix.** In `tools/testdata/src/scenario_cache.rs`:
  - The fingerprint leaves the stored size out.
  - A copy rewrites the built folder's path in every text value of its databases and in its UTF-8 files.
  - Built folders go under `$TMPDIR/freeorbit-scenario-cache/run-<pid>`, and each run removes run folders more than an hour old (MOD-211).
- **Check.** `cargo test -p freeorbit-testdata --lib -- --nocapture 2>&1 | grep "scenario cache:"` names only the states with a job left running; `/tmp/freeorbit-scenario-cache` holds one folder per recent run.

### A plugin's test reads an empty stand-in script after the test-data split

2026-11-17. Fixed in 37j.

- **Symptom.** `ask::tests::each_d24_script_answers_its_own_question_and_leaves_the_others` in `freeorbit-testdata-uplink` failed on some runs and passed on others: the stand-in Claude had no scripted answer.
- **Cause.** The stand-in model and GreenMail serve the plugins registered in the process (D-APP-075). A plugin's tests register their plugin when they build or open a scenario through `testkit`. A test that read `Script::all()` first, before any other test had registered Uplink, got an empty script.
- **Fix.** Such a test reads the script through `crate::testkit::script()`, which registers the plugin first.
- **Check.** Run each test of the plugin's crate in a process of its own, one at a time: `cargo test -p freeorbit-testdata-uplink --lib -- --exact <name>`. Running several at once fails for another reason: they share the stand-in's fixed port.

### A Guides run fails every service with "The compiled grammar is too large"

2026-11-17. Fixed after 0.1.0-rc.5; a real Guides run on a developer build passed.

- **Symptom.** With Claude connected, every service in a Guides run showed "Claude said: invalid_request_error: The compiled grammar is too large, which would cause performance issues. Simplify your tool schemas or reduce the number of strict tools."
- **Cause.** The API compiles `output_config.format`'s schema into a grammar. The reply schema in `guides/reply.rs` copied a section, with two `["string", "null"]` fields, into three places, and a link into five. The schema stayed within the documented limits (16 union fields, 24 optional fields), but crossed the API's internal size limit. The stand-in Claude takes any schema, so no test met it; 37a's one real call used a small schema.
- **Fix.** The schema has no union types and no optional fields: a section leaves `text` or `steps` empty, `help` is empty when there is none, and a link and a section are written once under `$defs`. The reader still takes null. The guides prompt says so.
- **Check.** `the_schema_stays_small_enough_to_compile` in `reply.rs` holds the shape; one real Guides run on a developer build passed (Ken, 2026-11-17).
### Bring in your mail shows only "The app could not read or write that file"

2026-11-17. Fixed in `uplink/missing-archive` (D-GM-139).

- **Symptom.** After the picked Takeout archive was moved or deleted, Prepare's first step showed only that line, with no file name and no Forget.
- **Cause.** Core's `info` for a picked file read each part's size, and a missing file failed as a plain I/O error. Uplink's step status asks for that info on every load, so the whole step failed, and its Forget button was never drawn (GM-01.4).
- **Fix.** `info` reports a picked file that is gone as `missing`, with its name and no size. The step names it and offers Choose the archive again and Forget this archive (GM-01.13). A read of a missing part names the file too.
- **Check.** `a_picked_file_that_is_gone_is_named_as_missing` in core and `a_moved_archive_is_named_and_the_step_still_opens` in Uplink.

### A timing on /tmp says a pause is fast when it is not

2026-11-18. Found in 37m1.

- **Symptom.** `time_a_paused_read` stopped a paused `d27-huge` read in 20 ms, but the same read with its data folder on the real disk took 7,540 ms.
- **Cause.** `/tmp` here is tmpfs, in RAM, so a SQLite commit's sync costs nothing. Tests' temporary folders land there, so one row per commit looks free.
- **Fix.** Time with the data folder on the real disk: `TMPDIR=$PWD/.cache/perf/tmp`. The release test build refuses `dev-catalog`, so add `CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true`.
- **Check.** `findmnt -no FSTYPE -T "$TMPDIR"` says ext4 or btrfs, not tmpfs.

### UID SEARCH returns nothing from the GreenMail stand-in

2026-11-18. Worked around in 37m2.

- **Symptom.** After the watch's Inbox read switched to `UID SEARCH`, every check found no mail: `uid_search("UID 1:*")` and `uid_search("ALL")` both returned an empty set against GreenMail, though EXAMINE said 12 messages.
- **Cause.** Not settled: GreenMail's reply, or how async-imap reads it. The test-only server is the one that differs, but real servers were not tried.
- **Workaround.** `imap::each_new_header` uses no search. A fresh read pages message numbers bounded by EXISTS, and a later one is one `UID FETCH n:*` (SEC-103).
- **Check.** `cargo test -p freeorbit-testdata-uplink finish` passes `a_check_reads_only_new_mail_and_counts_add_up`.

### The cloud-model line never shows after Use cloud in the assistant

2026-11-19. Found in 37f's deep screen run.

- **Symptom.** `gm-ai-cloud` failed twice: after Use cloud, "It starts from here" did not show within 10 s, though the model had changed.
- **Cause.** The fresh-start mark is worked out when the chat is read. Since 37m3 the panel reads the chat only on a `chat` change event, and a model change wrote only settings, so the chat was read again only on the 30 s fallback.
- **Fix.** `set_plugin_model` notes a `chat` change for its plugin, so the panel reads the chat at once.
- **Check.** `npx wf screens gm-ai-cloud` shoots and matches.

### A screen run at 6 apps crashes Plasma, and its workers outlive a stop

2026-11-19. Workaround, in 37n.

- **Symptom.** `wf screens --deep --jobs 6` crashed plasmashell (signal 6, EGL errors) as the apps started. Killing the run's command left six detached workers that started new apps through `freeorbit-agent-app-N` units again.
- **Cause.** Six WebKit apps at once exhaust the GPU driver here, as 8 did before (2026-11-15). Each screen worker runs under systemd, not as a child of the run, and ignores SIGTERM.
- **Workaround.** Run at 3 or 4 jobs. To stop a run: `kill -9` each `wf.mjs screens` worker of the worktree with its children, then `systemctl --user stop 'freeorbit-agent-*'`. Leave the main checkout's own `pnpm dev` app alone.
- **Check.** `systemctl --user list-units 'freeorbit-agent-*'` lists nothing.

### Guides services fail "It reached its share of the cap" and leave Find new unticked

2026-11-20. Fixed, in 37x.

- **Symptom.** After 37x counted web_fetch pages in a task's share, three `guides_tab` scenario tests failed with "Tick a service to fetch first": the first run's later services had failed with "It reached its share of the cap, so it stopped." and were unticked.
- **Cause.** The run starts a service when what is left covers its 6 to 10 cent estimate, but core's worst case for a first round (four 4,000-token pages, three searches, a minimal reply) is about 8 cents. Core refused before sending anything, and the run counted that as a failure.
- **Fix.** Core returns `WebTaskError::OverShare` when it stops before the first round. The run puts that service back to Waiting, starts nothing more, and ends at its cap, so the rest stay ticked (GM-37.13). A stop after a round still fails the task.
- **Check.** `cargo test -p freeorbit-testdata-uplink --lib guides_tab` passes; `a_run_stops_before_the_cap` checks that no service fails for the cap.

### Downlink's detail fields sit lower than the frame, and the letter box is cut

2026-11-20. Fixed, in 37z.

- **Symptom.** In the 37z deep run, Downlink's letter, reminder, and complaint screens cut their letter box or the regulator list at the panel's foot, where the frames show them whole.
- **Cause.** Two shared differences. `Requests.module.css` kept selector lists whose rules were removed when the fields moved into the ui-kit, so `.input` merged into `.correction` and took its 8px top margin, and the focus and placeholder selectors joined `.form`. `TellContacts.module.css` had the same leftover. Separately, the ui-kit's flat `SelectableRow` had 8px padding and a 4px gap between title and detail, where the frames' list rows are compact: about 12px more on every two-line row.
- **Fix.** The leftover selectors are removed in both files, and flat rows take 4px padding and no gap (D-DS-045).
- **Check.** A selector line ending in a comma before a blank line finds none: `for f in $(git ls-files '*.css'); do awk 'p ~ /,[ \t]*$/ && /^[ \t]*$/ {print FILENAME": "p} {p=$0}' "$f"; done`. `npx wf screens dr-requests-letter` shows the whole letter box.

### gm-move-check-imap shoots before the count

2026-11-20. Fixed, in 37z.

- **Symptom.** The screen showed every folder "Not counted" with Count again dimmed, though the Reach waits `until Same`.
- **Cause.** The Contacts row already reads "Same." from its typed count, so the wait ended at once, mid-count.
- **Fix.** The Reach waits `until "Next: Accounts"`, which shows only once the check is done.

### wf ask record adds every decision again when run twice

2026-11-20. Worked around, in 37z.

- **Symptom.** After `npx wf ask record 37z-drifts` was run a second time, `design.md` held D-DS-046 to 059 twice, as D-DS-060 to 073.
- **Cause.** `ask record` writes a new decision for each answer marked `record`, and keeps no note of what it already wrote. The first run had refused one answer as too long; running it again to see that line recorded the rest again.
- **Workaround.** The duplicate rows were deleted by hand, and the refused one added with `npx wf decision add`. Run `ask record` once; read its output, and add a refused one by hand.

### Two branches take the same decision IDs, and the merge keeps both rows

2026-11-21. Fixed in PR 244, while merging 37o1.

- **Symptom.** `gh pr merge` refused PR 244 with a conflict. `main` held D-GM-156 to D-GM-163 from 37s, and 37o's branch held D-GM-156 to D-GM-161 for other decisions. After a renumber and a rebase, `uplink.md` held 37o's six rows twice, under the old and the new numbers.
- **Cause.**
  - `npx wf decision add` takes the next free ID in the checkout it runs in. Two branches open at once each take the same next IDs.
  - The decision logs merge with `merge=union`, so a rebase keeps both sides' rows, the renumbered ones and the old ones.
  - The merge command chained the branch clean-up after `gh pr merge`, which deleted the branch and closed the PR though the merge had failed.
- **Fix.**
  - Renumber the branch's clashing IDs past `main`'s highest, on the branch before the rebase, where every one of them is its own. Then delete the old-numbered rows the union merge keeps.
  - Before a merge, fetch `main` and compare its decision IDs with the branch's.
  - Clean up only once `gh pr view` says the PR is merged.

### Connecting a cloud service says the keychain could not be reached

2026-11-21. Fixed in 38t, while resetting core's schema.

- **Symptom.** After the reset, every test that connects a cloud service failed with "The system keychain could not be reached.", though the keychain stand-in worked.
- **Cause.**
  - `TrackedSecrets` records each keychain entry's name in `app.sqlite`, under the owner `app` for the app's own keys, such as the cloud and Claude keys.
  - The new table's foreign key to `plugin` refused `app`, which is no plugin. `cloud.rs` maps any error from the secret store to that keychain message, so the database error was hidden.
- **Fix.** `keychain_entry.plugin_id` is null for the app's own entries, with a unique index on `(ifnull(plugin_id, ''), secret_name)`, as `job` does for the app's jobs. When a foreign key is added, look for rows owned by `app` (`RESERVED_ID`), which has no `plugin` row.

### The review choice page names an old commit to scan from

2026-11-22. Open; worked around in 39a4 and 39a5.

- **Symptom.** `npx wf choose review` offers `npx wf scan diff 1e865405 --light`, a commit from 2026-11-20, though the ledger's `Last reviewed` line names a newer one. The scan then takes 356 files into scope where about 30 changed.
- **Cause.** Not found. It began after 39a2, where the reviewed commit was squashed away on merge, and the `Deep reviewed` line still names that commit.
- **Fix.** Before scanning, read `Last reviewed` in `docs/log/review/findings.md` and scan from the merge commit that holds what it covered, such as `npx wf scan diff 6b0bed43 --light`.

### A stub on Tauri's invoke never fires, and a stubbed error shows no text

2026-11-24. Worked around in 39d, to make a command fail in the app.

- **Symptom.** Replacing `window.__TAURI_INTERNALS__.invoke` from `wf app eval` did nothing: the command still reached the backend. A later stub's error then drew an empty red line.
- **Cause.**
  - Tauri defines `invoke`, `ipc`, and `postMessage` on `__TAURI_INTERNALS__` as read-only. Its IPC on this Linux build goes through `window.fetch` to `http://ipc.localhost/<command>`, which can be replaced.
  - `unwrap` reads `error.message`, so an error body that is a bare string becomes an empty message.
- **Fix.** Replace `window.fetch` and answer a stubbed command with a `Tauri-Response: error` header and a body of `{ "message": "..." }`. The script 39d used wraps `fetch`, with `window.__stub[<command>] = 'reject'` to fail a command or a function to change its answer. Nothing it fails reaches the backend.
- **Also.** `wf app start` uses a Vite already serving port 1420, such as a `tauri dev` from the main checkout, so the app shows that checkout's UI, not the worktree's. Check `ps` for a Vite from another checkout before checking a UI change.

### The code reviewer reads nothing in a worktree beside the checkout

2026-11-26. Worked around in CH-43.

- **Symptom.** All three code-reviewer passes returned no review. Every read was refused: "code-reviewer is blind (W-08): <path> is outside the project."
- **Cause.** The blind hook allows only paths under the session's project folder. A worktree made with `git worktree add ../<repo>-ch-43` sits beside it, so its scan, diff, and code count as outside.
- **Fix.** Run the scan in the worktree, then copy `.cache/review-scan` into the session's checkout and give the passes relative paths. Check first that each file in `scope.txt` is the same in both checkouts, such as with `cmp`; review from the worktree's own session when they differ.
- **Also.** A full check in a new worktree needs `pnpm install --prefer-offline` first; the commit hook refuses with "the workflow kit is not installed" until then.

### wf testdata stale --chunks finds nothing for a CH-<n> chunk

2026-11-26. Worked around at CH-40's chunk start.

- **Symptom.** `npx wf testdata stale uplink --chunks CH-40,CH-41` printed "none", and `journeys --chunks` "no journeys", though GM-14, GM-15, GM-36, and GM-43 had changed.
- **Cause.** Not found yet. The filter maps chunk ids to stories from the build order, and the new rows keep the id and the title in separate cells (D-WF-104); the old rows held both in one cell, such as `36. Looks and themes`.
- **Fix.** Run `npx wf testdata stale uplink` with no `--chunks`, and take the stories the chunk's row lists. A kit fix belongs in the workflow kit.

### pnpm design:capture fails after its second Reach step, with no error

2026-11-27. Fixed in CH-45.

- **Symptom.** `pnpm design:capture gm-guides-find` failed with exit 1. The run printed "ok" for each Reach step and the page text, then nothing for the eval step and no error.
- **Cause.** The capture sends its page script as one `eval` line, joining the lines with spaces. Two `//` comments added for MOD-330 then commented out the rest of the script, so it no longer parsed.
- **Fix.** The page script holds `/* */` comments only, and `frame-capture.test.mjs` checks that the joined script parses.

### A dialog in a list's item pane draws under the list

- **Symptom.** The Flag as wrong dialog, opened from a guide in the checklist's item pane, drew clipped under the list and the help strip, its title hidden (gm-accounts-flag, Q-149).
- **Cause.** ListDetail's item pane is a size container (`container-type`, for GuideTabs' narrow layout). Layout containment makes it the containing block for fixed-position descendants, so the dialog's fixed overlay sat inside the pane and was cut by it.
- **Fix.** ConfirmDialog draws through a portal into the page's `main` (D-DS-180), out of any pane; the gallery keeps its samples in place with `DialogInPlace`.

### pnpm media:capture hangs, and nothing in media/ changes

2026-11-29. Fixed in CH-66.

- **Symptom.** `pnpm media:capture` ran for ten minutes and wrote no file. `wf app start` never returned, the hidden display showed the window's own buttons on an empty page, and `coredumpctl` listed `WebKitWebProcess` SIGABRTs, the known close abort.
- **Cause.** The capture set `WEBKIT_DISABLE_DMABUF_RENDERER=1`. With WebKitGTK 2.54.3 on Xvfb that renderer setting leaves the page unloaded every time, before and after a restart; without it the app starts in two seconds.
- **Fix.** The capture leaves the DMA-BUF renderer on and keeps `LIBGL_ALWAYS_SOFTWARE=1`. Check with `wf app start` on an Xvfb display, with and without the variable.

### freeorbit.org serves no /.well-known/security.txt after a publish

2026-11-29. Fixed after CH-55.

- **Symptom.** After CH-55 merged, the live site served `robots.txt` and `sitemap.xml`, but `/.well-known/security.txt` was a 404. The site build had it in `site/dist/.well-known/`.
- **Cause.** `site.yml` hands the build to its deploy job with `actions/upload-artifact`, which leaves out hidden files and folders unless `include-hidden-files` is set, so `.well-known` never reached the site repo.
- **Fix.** The upload step sets `include-hidden-files: true`.

### The promo videos wobble while a still shot zooms

2026-11-29. Fixed in CH-51.

- **Symptom.** In the videos `pnpm media:video` made, each still shot shook slightly as it zoomed in, "like it's not on stable footing".
- **Cause.** ffmpeg's `zoompan` rounds its crop to whole pixels each frame, so the picture moved in uneven steps, by up to 2.7 px between frames, even drawn at twice the size first.
- **Fix.** The zoom uses `perspective` with cubic sampling, which places the picture between pixels each frame. Tracked on a patch of `catalog-dark`, the frame-to-frame jerk fell from 0.79 to 0.16 px across and 0.32 to 0.06 px down. The explainer grew from 4 to 6 MB.

### On Windows, a file on a virtiofs drive cannot be picked, and the error blames the data folder

2026-12-01. Fixed after the Windows pass.

- **Symptom.** In the Windows pass, Prepare, Choose the archive with `d27-small.zip` on Z:, a virtiofs share, showed "The app could not use its data folder" and added nothing. The same file on D: worked.
- **Cause.** `canonicalize` asks the volume for the file's final path with `GetFinalPathNameByHandleW`, and the virtiofs driver answers error 1005. The `io::Error` became `CoreError::Io`, whose text is the data-folder sentence. On every drive it also gave a verbatim `\\?\D:\…` path, which a save target would show.
- **Fix.** Picks, save targets, and free space go through `real_path`: a refused `canonicalize` falls back to the absolute path, the `\\?\` is dropped where the plain path means the same file, and a pick's or save target's failure has its own sentence.

### From the AppImage, a save dialog opens in the app's read-only mount, and saving there blames the data folder

2026-12-01. Fixed in CH-73: save dialogs start in Documents (D-APP-158), and a backup that cannot be written names its folder.

- **Symptom.** In the GNOME pass, Data, Back up now, Choose where to save opened GTK's dialog in `/tmp/.mount_Freeor…/usr`, which its sidebar also lists as "usr". Save there showed "The app could not use its data folder. Check the disk has room."
- **Cause.** Every save dialog passes a bare file name as `defaultPath`, such as `freeorbit-backup.age` in `apps/desktop/src/parts/DataDialogs.tsx`, so GTK starts in the working folder, which the AppImage sets inside its read-only mount. The backup's `File::create` then fails, and the `io::Error` becomes `CoreError::Io`, whose text is the data-folder sentence.
- **Workaround.** Pick Home or another folder in the dialog. The plugins' save dialogs, in Uplink and Downlink, start in the same place.

### In Ubuntu's live session, saving a key says the system keychain could not be reached

2026-12-01. A live-session limit, not fixed.

- **Symptom.** In the GNOME pass, Settings, Assistant, Cloud service, Connect against a stand-in service on `127.0.0.1` showed "The system keychain could not be reached."
- **Cause.** `gnome-keyring-daemon` runs, but the live session has only the in-memory `session` collection and no `default` alias, so there is nowhere to save. `CreateCollection` with the `default` alias crashed the daemon, which Ubuntu reported as "SSH Key Agent".
- **Workaround.** Check the keyring on an installed Ubuntu, which makes a login keyring at sign-in, or unlock one in the live session with `gnome-keyring-daemon --replace --unlock` and a throwaway password, as CH-73 did. The app now says the keychain is off, locked, or has no keyring.

### Ubuntu reports WebKit processes crashing with SIGBUS after the AppImage is killed

2026-12-01. Seen once; not a bug in a normal close.

- **Symptom.** In the GNOME pass, Ubuntu showed "WebKitNetworkProcess has stopped unexpectedly", and `/var/crash` held SIGBUS reports for WebKitNetworkProcess and WebKitWebProcess, both with parent 1798, the user's session manager.
- **Cause.** Most likely `pkill -f` on the AppImage's own process, used to restart the app, which unmounts the AppImage while its WebKit helpers still run from it. Orphaned, they fault when they next read their code. Restart now, a restore, a folder move, and a clean close later left no crash.
- **Workaround.** Close the app from its window, not by killing the AppImage process.

### The AppImage crashes at launch when the app changes its working folder

2026-12-02. Fixed in CH-73 by never changing it.

- **Symptom.** A CH-73 test build that switched its working folder to Home at launch, so save dialogs would open there, stopped at once with "Unable to spawn a new child process: Failed to spawn child process "./..//lib/x86_64-linux-gnu/webkit2gtk-4.1/WebKitNetworkProcess" (No such file or directory)", and a core dump.
- **Cause.** The AppImage's bundled WebKitGTK finds its helper processes by paths relative to the working folder, and its start script runs the app from inside the mount so they resolve. That is also why save dialogs opened in the mount.
- **Fix.** The working folder stays as the AppImage sets it. A save dialog given only a file name starts in Documents, or home, through the shared dialog helper (D-APP-158).

### A screen run shot Uplink's Finish watch without its help strip, once

2026-12-02. A one-off flake, logged and not hunted.

- **Symptom.** In CH-73's deep screen run, `gm-finish-watch` had no "About watching" strip, and no control to show it either. Shot again by name, the strip was there.
- **Cause.** Most likely the picture was taken before the strip's hidden state loaded: `StepHelp` draws nothing while it is `null`.
- **Workaround.** Shoot the screen again by name. If it comes back, the run should wait for the help state before its picture.

### A frame ignored a ui-kit piece's new form, while the gallery and the app drew it

2026-12-02, CH-75.

- **Symptom.** After SectionLabel gained its `flush` form, the gallery's snapshot of the assistant's suggested questions showed 8px more space under the label than the app drew.
- **Cause.** `docs/design/frames/shared/frame.css`, loaded after `kit.css`, still held its own `.fo-SectionLabel-label` rule with `margin-bottom: var(--space-2)`, so every frame overrode the piece's margin.
- **Fix.** The rule was removed; `kit.css` draws the piece, and frame.css keeps only its `accent` and `danger` helpers. Before trusting a frame against a piece change, grep frame.css for the piece's class.

### design:snapshots hung with no browser, once

2026-12-02, CH-78. A one-off flake, logged and not hunted.

- **Symptom.** `pnpm design:snapshots` sat for 15 minutes at under 1% CPU, with no Chromium child, where it takes about 15 seconds.
- **Cause.** Not found. It ran right after a full `wf design render`, so most likely its browser exited during start-up and the script kept waiting on it.
- **Workaround.** Kill it and run it again under `timeout 120`; the second run took 13 seconds.

### A recaptured dialog frame still showed its old hand-drawn dialog

2026-12-02, CH-78 (Q-161).

- **Symptom.** Nine dialog frames showed no gap under the dialog's title, though the app had one and `getComputedStyle` in the frame gave the lead `margin-top: 12px`. An outline on `.app-DialogText-lead` never showed in the render.
- **Cause.** `pnpm design:capture` writes the app's dialog inside `main`, where the app portals it (D-DS-180), but left the frame's older drawn dialog after `</main>`. That one drew on top, with its own markup. 17 frames had both.
- **Fix.** `splice` in `tools/design/frame-capture.mjs` drops any `…Dialog-overlay` after `main` when the captured markup holds one, with a test, and the 17 frames were recaptured. When a frame and its DOM disagree, count the elements: `document.querySelectorAll('.fo-ConfirmDialog-dialog').length`.

### A kept pane width outlived `wf app start --fresh`

2026-12-02, CH-78 (Q-161). Workaround.

- **Symptom.** After `--pane-list-width-narrow` went from 240px to 256px, the checklist's list stayed 240px wide beside the assistant, its inline `--split-start: 240px`.
- **Cause.** The webview's `localStorage` held `freeorbit.pane.uplink.checklist: "240"`, and `--fresh` wipes the data folder, not the webview's storage. A kept width wins over the token, as it should for a user who dragged the handle.
- **Workaround.** `npx wf app eval "localStorage.clear()"`, then reload. A screen run that shows an old width may be reading a kept one.

### design:capture rewrote bindings.ts from an older backend

2026-12-02, CH-75. The same cause as "the page reports commands.installPlugin is not a function", met another way.

- **Symptom.** After recapturing frames, the build failed with `Property 'id' does not exist on type 'SignIn'`, and `packages/plugin-client/src/bindings.ts` had lost a field the Rust code has.
- **Cause.** `pnpm design:capture` starts the app through `wf app start`, which runs the debug binary as it is, without building it first. A debug launch rewrites the bindings from itself, and that binary predated the field.
- **Workaround.** Run `git checkout packages/plugin-client/src/bindings.ts` after a capture, or build the desktop app first. The captured markup itself is right, since the page comes from the live dev server.

### The v0.1.0-rc.7 build failed its AppImage tool checksum

2026-12-03. Fixed: the new upstream file's hash is recorded.

- **Symptom.** The Build workflow for `v0.1.0-rc.7` stopped at "Fetch and check the AppImage tools": `linuxdeploy-plugin-appimage.AppImage: FAILED`, with `1 computed checksum did NOT match`.
- **Cause.** `tools/release/build-tools.txt` fetches the plugin from upstream's moving `continuous` release. Upstream rebuilt it on 2026-12-01, so the file no longer matched the hash recorded from the 2026-10-01 file. The check did its job (SEC-042).
- **Fix.** Check the new file before trusting it. GitHub's release API gives the asset's date and digest; a download's `sha256sum` must match that digest. Then record the new hash, and move the tag to the fixed commit. Ken chose this over pinning the older tagged release `1-alpha-20250213-1`, which has a fixed URL.
- **Check.** The Build workflow passes "Fetch and check the AppImage tools", and the installers are tried before publishing.

### The v0.3.1 Linux build failed at apt-get with a 403

2026-12-13. Fixed by a rerun: a fault on GitHub's runner, not in Freeorbit.

- **Symptom.** The Build workflow for `v0.3.1` stopped at "Install the build packages": `apt-get update` got `403 Forbidden` for `packages.microsoft.com/ubuntu/24.04/prod noble InRelease`, then `is no longer signed`, exit 100. The macOS and Windows jobs passed.
- **Cause.** The Ubuntu runner image lists Microsoft's package source, which refused that runner for a while. The workflow installs nothing from it.
- **Fix.** Once the run finished, `gh run rerun <id> --failed` ran the Linux job again, and it passed. If it comes back, removing that source before `apt-get update` is the lasting fix.
- **Check.** The rerun's "Install the build packages" step passes, and Sign and stage finds every platform's files.

### A screen shot before its help strip loaded

2026-12-06. Fixed in the Reach; two other one-off flakes logged.

- **Symptom.** In CH-87's deep run, gmail-notify-picked showed Tell your contacts with no "About telling your contacts" strip, twice in a row, where CH-83's picture had it.
- **Cause.** `StepHelp` draws nothing until the step's hidden flag is read (`hidden === null`). In that scenario the read can land after the page has settled for 150 ms, so the run shoots first. With `wait 1500` the strip is there.
- **Fix.** The Reach ends `until "About telling your contacts"`. Suspect the same when a help strip is missing on one run and not the next.
- **Flakes, not hunted.** In the same run gm-guides-edit stopped at `click Guides` and gmail-ask-why-no-model showed a blank Checklist; both shot right by name straight after.

### A test citation the trace did not see

2026-12-13. Fixed in CH-80.

- **Symptom.** After CH-80 joined four `default_ticks` tests into one table (TEST-090), `wf testdata trace --chunk CH-80` held GM-36.10 as proven by nothing, though `wf id GM-36.10` listed the comment that cites it.
- **Cause.** The trace takes a test's citations from the few comment lines right above it. The table's comment ran to eight lines, and GM-36.10 sat on its second, past what the trace reads.
- **Fix.** Keep the IDs in a short comment right above `#[test]`, and put each case's notes on the case itself.
- **Check.** `wf testdata trace --chunk <chunk>` lists the line under "proven".

### Auto-fix seemed not to fire on a failed check

2026-12-13. Not a fault; PR 424.

- **Symptom.** `check (rest)` failed on PR 424 with Auto-fix on, and no event had woken the session two minutes later.
- **Cause.** The app's Auto-fix engine waits for the whole check run to finish. The failing job ended at 22:19, but `check (rust-tests)` ran until 22:21:12, and the engine woke the session at 22:21:55 (`[AutoFixEngine] Waking ... 2 failure(s)` in `~/.config/Claude/logs/main.log`). Ken asked 17 seconds before that. On PR 422 a fix pushed before its run ended cancelled the run, so no wake was due.
- **Check.** Before saying Auto-fix missed one, compare the run's last job's `completed_at` with the `AutoFixEngine` lines in that log.
- **The failure itself, a flake not hunted.** `tools/design/snapshots.test.mjs` stopped at "Chromium did not start its debugging port within 30 seconds" on the runner. The kit's `headless.mjs` start code is unchanged on Linux from v1.46.0 to v1.50.0, main's last 15 check runs passed, and the rerun of the failed jobs passed.
