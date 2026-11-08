---
name: app-testing
description: >-
  Runs, tests, and debugs the Freeorbit desktop app (Tauri 2, Rust, React)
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

While working, run `pnpm check` and only the Rust tests that cover the change, such as `cargo test -p <crate>`. Run `pnpm check --all` once before handing back. Fix failures before going further.

```bash
pnpm check          # all but the Rust tests, for while working; output is in .cache/check/
pnpm check --all    # every check, at chunk end and before a pull request
```

The mail-server journey states take about a minute, so they are left out of both. Run them after changing the copy, the send, or Gmail over IMAP:

```bash
cargo test -p freeorbit-testdata mail_server_states -- --ignored
```

A Rust command change shows up in the TypeScript only after `cargo test --workspace` has rewritten `bindings.ts`. Commit that file with the change.

## 2. Run and look

The window opens on the user's screen, so they can watch every run and scan. The one exception is a screen review's parallel apps, which `screen-review` puts on virtual displays: `FREEORBIT_AGENT_INSTANCE=N` gives an app its own state, data folder, unit, and inspector port (9333 + N), with Vite shared, and `start --cache <dir>` builds each scenario once into that folder for a run of many starts.

```bash
env -u CARGO_TARGET_DIR cargo build -p freeorbit-desktop   # all permission; must land in target/
S=.claude/skills/app-testing/scripts/app.mjs
node $S start --fresh --scenario gmail-move-ready      # about 1.5 s; prints the first screen
node $S run 'go #/plugins/uplink/move' 'click "Forward new mail"' 'click "I added it"' \
  'expect Done. You said you added it.' 'fits' 'shot /tmp/freeorbit-agent/forward.png'
node $S stop                                           # always stop when done
```

Check a flow with one `run`, not one command per action. Plan the steps up front, then read the result: one line per step, and on the first failure the step, the reason, and the page text. A run of ten steps takes one to two seconds. Use the single commands below to look around when you do not know the page yet.

| `run` step | What it does |
| --- | --- |
| `go <#hash>` | Navigates, then waits for the page to settle. |
| `click <label> [in <group>]` | Clicks the button, link, list option, or field with that text, aria-label, or placeholder. `in <group>` picks the one beside that group's label, such as `click Sage in Scheme`, when two share a name. |
| `type <label> <value>` | Fills a field so React sees it. A field is found by its aria-label, its `<label>`, or its placeholder, not by what is typed in it. |
| `expect <text>` / `absent <text>` | Fails unless the text is, or is not, on the page. |
| `until <text>` | Waits up to 10 s for the text, such as a model's answer, then for the page to settle. |
| `show <text>` | Scrolls the element that reads exactly that, such as a group's heading, to the top, for a frame that shows a lower part of a page. |
| `lines <text>` | Prints the page lines that contain the text. Cheaper than `text`. |
| `text` / `url` / `eval <js>` | Prints the whole page text, the URL, or a value. |
| `wait <ms>` | Waits, for a job that takes a while. |
| `shot [file]` | Saves a screenshot. Read it with the Read tool. |
| `page <file>` | Saves the whole page: it scrolls the page's scrolling box a window at a time and joins the shots, so what is below the fold shows. Needs `magick`. |
| `fits` | Fails if anything is wider than the window (APP-25). Use it with `start --size 800x560`. |

Put a label or script with spaces in quotes: `'click "I added it"'`. A step waits until the page has not changed for 150 ms, at most 3 s.

| Command | What it does |
| --- | --- |
| `start [--fresh] [--scenario <name>] [--size 800x560] [--real]` | Starts Vite and the app as systemd user units on the user's screen. `--size` opens the window at that size, to check the narrow layout (APP-25). `--fresh` wipes the throwaway data first. `--scenario` (with `--fresh`) seeds that data with a synthetic journey state from `tools/testdata`. A scenario whose plugin names a day (`scenario_today`) opens the app on that day, so its due dates read as the spec means. `--real` uses the user's real data folder: only when asked. |
| `run <step> <step> ...` | Several steps in one call. See above. |
| `go`, `click`, `type`, `text`, `eval` | One `run` step as its own command. `go`, `click`, and `type` then print the page. |
| `console` | Console messages so far, with level and source line. |
| `screenshot [file.png]` | The window at 1280 by 800. Read it with the Read tool. |
| `mem` | Memory used by the page process. |
| `logs [n]` | The app's stdout and stderr (Rust panics, WebKit warnings). |
| `db [app\|<plugin-id>] ["sql"]` | Queries the throwaway `app.sqlite` or a plugin's `plugin.sqlite`. Without SQL it lists the tables. |
| `reset` | Stops the app and deletes the throwaway data folder. |
| `status` | Which units run, page memory, and the saved state. |

To test the assistant, start from a scenario that points it at the stand-in model, such as `gmail-model-providers` or `downlink-model`. Building one starts the stand-in, a scripted server at `127.0.0.1:11435` that every app shares, and `stop` stops it. It answers from `tools/testdata/models/<plugin-id>.toml`, by what the request says, and serves a search and a page reader at `/mcp`. `journalctl --user -u freeorbit-agent-model` shows each request whole, so a new line can be written from it; an unscripted request gets a reply saying so. Wait for an answer with `until <text>`. A stand-in left from an older build is restarted on the next start, so a rebuilt script is always the one answering.

A scenario can name test settings for the app's start in `test-env.json` in its data folder, such as `update-ready`, which points the update check at the stand-in's feed. `start` passes each `FREEORBIT_` setting in it to the app.

A scenario that signs in keeps the sign-in in `test-secrets.json` in its data folder, which a debug app reads in place of the keychain. One that reads mail live signs in to the screens' GreenMail on fixed ports (IMAP 11143, SMTP 11025), as its own mailbox user; `start` brings it up and `stop` removes it. `FREEORBIT_TEST_HOSTS` sends `models.lan` and `tools.lan` to this computer, so the stand-in can be a model or tool server on another computer, and the stand-in's port 11144 passes slowly through to GreenMail, to hold a copy partway. `FREEORBIT_TEST_CATALOG` names `test-catalog.json`, a model list the stand-in serves: its runner archive, whose `llama-server` script runs the stand-in's chat, and one model, whole or held at 42%.

To test the IMAP copy, start GreenMail first: `cargo run -p freeorbit-testdata -- greenmail start` prints the port, the sign-in, and the password. Use the `gmail-move-imap-ready` scenario, and connect to `127.0.0.1:<port>`. Stop it with `greenmail stop` when done. Put `expect This app will connect to 127.0.0.1` before you press "Allow and connect", so no test password goes to a real server:

```bash
node $S run 'go #/plugins/uplink/move' 'type Server 127.0.0.1:44681' \
  'type "App password" dlph-app-password-1' 'expect This app will connect to 127.0.0.1' 'click "Allow and connect"'
```

GreenMail also serves SMTP, on the port `greenmail start` prints as `smtp`. The Tell your contacts tab sends to the provider's own SMTP server, so to send into GreenMail, open the confirmation with the button and then start the send with `eval "window.__TAURI_INTERNALS__.invoke('uplink_tell_send',{server:'127.0.0.1',port:<smtp>})"`.

The system pickers cannot be driven. Before a step that opens one, set its answer, as one quoted word with an absolute path: `"eval \"window.__freeorbitPickStub = { save: '$PWD/.cache/e2e/out.csv' }\""`, with `file` and `folder` for the others. An answer not set opens the real picker. Links and mail drafts go to `window.__freeorbitLinkStub = []` the same way.

To test a screen deep in a journey, start from a scenario instead of clicking there: `node $S start --fresh --scenario gmail-prepare-started`. `cargo run -p freeorbit-testdata -- list` names them. A missing scenario is added in `tools/testdata`, following the `design-test-data` skill. To load a different test archive into a scenario's data folder before `start`, as if the user chose it on Prepare, run `cargo run -p freeorbit-testdata -- archive uplink <file> --data <folder> [--read]`. Never test with real personal data.

The app runs with `MemoryMax=1500M` and stops itself after 15 minutes. Vite stays up between runs until `stop`. If the user's own `pnpm dev` already serves port 1420, the script uses that Vite and leaves it running.

The window uses the desktop GPU. Leave `WEBKIT_DISABLE_DMABUF_RENDERER` unset, because it forces software painting. Set it only when the window fails to open on a machine with no GPU.

`CARGO_TARGET_DIR` may point at a sandbox cache. Unset it for this build. A debug launch rewrites `packages/plugin-client/src/bindings.ts` from the binary in `target/debug/`, so an older binary there drops new commands from the page.

To test a model download, run `FREEORBIT_TEST_MODEL=1 node $S start --fresh`. The app then lists a 1.2 MB test model instead of the full ones. Do not download a full model unless the task is about that model.

## 3. Look at many screens

To look over screens rather than test a flow, use the `screen-review` skill.

## 4. Compare with the design

Follow the `design-frames` skill. Render the frame with `python3 tools/design/render.py <frame>`, screenshot the same state of the app, and read both images. Report differences in layout, text, and color. Frames and the app share the ui-kit tokens and the same font, Noto Sans, so a difference is real. Frame names are in `docs/app/design/screens.md` and each plugin's `design/screens.md`.

## 5. When something is wrong

Work through this before guessing:

1. `node $S status`. If the app unit stopped, read `node $S logs`. A Rust panic or a failed `Core::open` shows there.
2. `start` says the page did not settle, or a command says the inspector did not answer: run `node $S mem`. Memory near the cap means JavaScript is looping. Look for navigation or state updates during render. Redirects belong in a route's `beforeLoad`.
3. The page shows "Freeorbit could not start" or "Something went wrong": the stack is on screen. Use `node $S text`.
4. Blank page with no error: `node $S console`, then `node $S eval "document.getElementById('root').innerHTML"`.
5. A command returned an error: the UI shows the backend's message. Check the command in `apps/desktop/src-tauri/src/commands/` and the core call behind it.

Known issues and their fixes are in `docs/log/troubleshooting.md`. Search it when a symptom looks familiar. When a new issue takes real debugging, add an entry there in the same change that fixes it.

## Do not

- Do not run the app without the memory cap: no plain `pnpm dev` or `target/debug/freeorbit-desktop` from the agent. A runaway page once used all the VM's memory and froze the machine.
- Do not drive the app through a browser (Chrome or the built-in browser tools). A normal browser has no Tauri backend, so the app only shows its "could not read its data folder" message.
- Do not use the user's real data folder (`--real`, or `db` on it) unless the user asks.
- Do not leave units running at the end of a turn. Run `node $S stop`.
