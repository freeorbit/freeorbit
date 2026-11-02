---
name: app-testing
description: >-
  Runs, tests, and debugs the Dealphabet desktop app (Tauri 2, Rust, React)
  without the user: runs the checks, launches the app on the user's screen
  under a memory cap, reads the window text and console, clicks and types,
  takes screenshots to compare with the rendered design frames, and reads the
  app's SQLite data. Use after changing app, plugin, or UI code, before
  proposing a commit, and when the user asks to run, test, try, debug, or
  screenshot the app, or reports a blank window, a crash, or a screen that
  looks wrong.
---

# App testing

The user is new to Rust and frontend tools. Test changes yourself before handing back, and say what you checked. Do not ask the user to run the app for something this skill can check.

All commands run from the repo root. Commands that start the app, read it, or stop it run outside the sandbox: they use systemd user units, `/tmp`, and the repo's `target/` folder. Cargo and pnpm commands that download need network access.

## 1. Checks

While working, run only what covers the change, such as `cargo test -p <crate>`. Run all of it before handing back. Fix failures before going further.

```bash
pnpm check          # every check, with one line each; output is in .cache/check/
pnpm check --fast   # all but the Rust tests
```

The mail-server journey states take about a minute, so they are left out of both. Run them after changing the copy, the send, or Gmail over IMAP:

```bash
cargo test -p dealphabet-testdata mail_server_states -- --ignored
```

A Rust command change shows up in the TypeScript only after `cargo test --workspace` has rewritten `bindings.ts`. Commit that file with the change.

## 2. Run and look

The window opens on the user's screen so they can watch. Prefer that. Use `--virtual` only when the user asks for a hidden run, or when there is no desktop display.

```bash
env -u CARGO_TARGET_DIR cargo build -p dealphabet-desktop   # all permission; must land in target/
S=.claude/skills/app-testing/scripts/app.mjs
node $S start --fresh --scenario gmail-move-ready      # about 1.5 s; prints the first screen
node $S run 'go #/plugins/degoogle-gmail/move' 'click "Forward new mail"' 'click "I added it"' \
  'expect Done. You said you added it.' 'fits' 'shot /tmp/dealphabet-agent/forward.png'
node $S stop                                           # always stop when done
```

Check a flow with one `run`, not one command per action. Plan the steps up front, then read the result: one line per step, and on the first failure the step, the reason, and the page text. A run of ten steps takes one to two seconds. Use the single commands below to look around when you do not know the page yet.

| `run` step | What it does |
| --- | --- |
| `go <#hash>` | Navigates, then waits for the page to settle. |
| `click <label>` | Clicks the button, link, list option, or field with that text, aria-label, or placeholder. |
| `type <label> <value>` | Fills a field so React sees it. A field is found by its aria-label, its `<label>`, or its placeholder, not by what is typed in it. |
| `expect <text>` / `absent <text>` | Fails unless the text is, or is not, on the page. |
| `lines <text>` | Prints the page lines that contain the text. Cheaper than `text`. |
| `text` / `url` / `eval <js>` | Prints the whole page text, the URL, or a value. |
| `wait <ms>` | Waits, for a job that takes a while. |
| `shot [file]` | Saves a screenshot. Read it with the Read tool. |
| `fits` | Fails if anything is wider than the window (APP-25). Use it with `start --size 800x560`. |

Put a label or script with spaces in quotes: `'click "I added it"'`. A step waits until the page has not changed for 150 ms, at most 3 s.

| Command | What it does |
| --- | --- |
| `start [--fresh] [--scenario <name>] [--size 800x560] [--virtual] [--real]` | Starts Vite and the app as systemd user units on the user's screen. `--size` opens the window at that size, to check the narrow layout (APP-25). `--fresh` wipes the throwaway data first. `--scenario` (with `--fresh`) seeds that data with a synthetic journey state from `tools/testdata`. `--virtual` uses a hidden Xvfb display instead. `--real` uses the user's real data folder: only when asked. |
| `run <step> <step> ...` | Several steps in one call. See above. |
| `go`, `click`, `type`, `text`, `eval` | One `run` step as its own command. `go`, `click`, and `type` then print the page. |
| `console` | Console messages so far, with level and source line. |
| `screenshot [file.png]` | The window at 1280 by 800. Read it with the Read tool. |
| `mem` | Memory used by the page process. |
| `logs [n]` | The app's stdout and stderr (Rust panics, WebKit warnings). |
| `db [app\|<plugin-id>] ["sql"]` | Queries the throwaway `app.sqlite` or a plugin's `plugin.sqlite`. Without SQL it lists the tables. |
| `reset` | Stops the app and deletes the throwaway data folder. |
| `status` | Which units run, page memory, and the saved state. |

To test the IMAP copy, start GreenMail first: `cargo run -p dealphabet-testdata -- greenmail start` prints the port, the sign-in, and the password. Use the `gmail-move-imap-ready` scenario, and connect to `127.0.0.1:<port>`. Stop it with `greenmail stop` when done. Put `expect This app will connect to 127.0.0.1` before you press "Allow and connect", so no test password goes to a real server:

```bash
node $S run 'go #/plugins/degoogle-gmail/move' 'type Server 127.0.0.1:44681' \
  'type "App password" dlph-app-password-1' 'expect This app will connect to 127.0.0.1' 'click "Allow and connect"'
```

GreenMail also serves SMTP, on the port `greenmail start` prints as `smtp`. The Tell your contacts tab sends to the provider's own SMTP server, so to send into GreenMail, open the confirmation with the button and then start the send with `eval "window.__TAURI_INTERNALS__.invoke('gmail_tell_send',{server:'127.0.0.1',port:<smtp>})"`.

To test a screen deep in a journey, start from a scenario instead of clicking there: `node $S start --fresh --scenario gmail-prepare-started`. `cargo run -p dealphabet-testdata -- list` names them. A missing scenario is added in `tools/testdata`, following the `design-test-data` skill. To load a different test archive into a scenario's data folder before `start`, as if the user chose it on Prepare, run `cargo run -p dealphabet-testdata -- archive degoogle-gmail <file> --data <folder> [--read]`. Never test with real personal data.

The app runs with `MemoryMax=1500M` and stops itself after 15 minutes. Vite stays up between runs until `stop`. If the user's own `pnpm dev` already serves port 1420, the script uses that Vite and leaves it running.

The window uses the desktop GPU. Leave `WEBKIT_DISABLE_DMABUF_RENDERER` unset, because it forces software painting. Set it only when the window fails to open on a machine with no GPU.

`CARGO_TARGET_DIR` may point at a sandbox cache. Unset it for this build. A debug launch rewrites `packages/plugin-client/src/bindings.ts` from the binary in `target/debug/`, so an older binary there drops new commands from the page.

To test a model download, run `DEALPHABET_TEST_MODEL=1 node $S start --fresh`. The app then lists a 1.2 MB test model instead of the full ones. Do not download a full model unless the task is about that model.

## 3. Look at every screen

When a change touches shared styles, when Ken reports a small visual issue, or when you are unsure a screen looks right, sweep instead of clicking through. It is not part of the checks. Name only the screens a change touches. The whole sweep takes about 5 minutes, so run it only for a change to shared styles or `ui-kit`.

```bash
node .claude/skills/app-testing/scripts/sweep.mjs                     # every scenario, in both looks
node .claude/skills/app-testing/scripts/sweep.mjs gmail-setup-paused app-settings  # named screens, the usual way
node .claude/skills/app-testing/scripts/sweep.mjs --pass stress       # one look
node .claude/skills/app-testing/scripts/sweep.mjs --accept            # the latest pictures become the accepted ones
```

Each scenario opens where its journey was left, and Settings and the Catalog are added. The `default` look is what a new user sees. The `stress` look is Light, Round corners, Compact, Large text, and narrow, because many small faults show only there. Pictures are in `.cache/sweep/latest/`, and the run lists only those that differ from the accepted ones, so read just those. Crop and enlarge to judge corners and borders. Scenarios keep no passwords, so a screen behind a sign-in shows as signed out.

Accepted pictures stay on this computer. Accept after you have looked at the changes.

## 4. Compare with the design

Follow the `design-frames` skill. Render the frame with `python3 tools/design/render.py <frame>`, screenshot the same state of the app, and read both images. Report differences in layout, text, and color. Frames and the app share the ui-kit tokens and the same font, Noto Sans, so a difference is real. Frame names are in `docs/app/design/screens.md` and each plugin's `design/screens.md`.

## 5. When something is wrong

Work through this before guessing:

1. `node $S status`. If the app unit stopped, read `node $S logs`. A Rust panic or a failed `Core::open` shows there.
2. `start` says the page did not settle, or a command says the inspector did not answer: run `node $S mem`. Memory near the cap means JavaScript is looping. Look for navigation or state updates during render. Redirects belong in a route's `beforeLoad`.
3. The page shows "Dealphabet could not start" or "Something went wrong": the stack is on screen. Use `node $S text`.
4. Blank page with no error: `node $S console`, then `node $S eval "document.getElementById('root').innerHTML"`.
5. A command returned an error: the UI shows the backend's message. Check the command in `apps/desktop/src-tauri/src/commands/` and the core call behind it.

Known issues and their fixes are in `docs/workflow/troubleshooting.md`. Search it when a symptom looks familiar. When a new issue takes real debugging, add an entry there in the same change that fixes it.

## Do not

- Do not run the app without the memory cap: no plain `pnpm dev` or `target/debug/dealphabet-desktop` from the agent. A runaway page once used all the VM's memory and froze the machine.
- Do not drive the app through a browser (Chrome or the built-in browser tools). A normal browser has no Tauri backend, so the app only shows its "could not read its data folder" message.
- Do not use the user's real data folder (`--real`, or `db` on it) unless the user asks.
- Do not leave units running at the end of a turn. Run `node $S stop`.
