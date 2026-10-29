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

Run these after any code change, in this order. Fix failures before going further.

```bash
cargo fmt --check                                      # cargo fmt fixes it
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace                                 # also regenerates packages/plugin-client/src/bindings.ts
pnpm -r build                                          # TypeScript check + Vite build
```

A Rust command change shows up in the TypeScript only after `cargo test --workspace` has rewritten `bindings.ts`. Commit that file with the change.

## 2. Run and look

The window opens on the user's screen so they can watch. Prefer that. Use `--virtual` only when the user asks for a hidden run, or when there is no desktop display.

```bash
env -u CARGO_TARGET_DIR cargo build -p dealphabet-desktop   # all permission; must land in target/
S=.claude/skills/app-testing/scripts/app.mjs
node $S start --fresh                                  # fresh install; opens a visible window; prints the first screen
node $S click "Continue to the catalog"                # prints the next screen
node $S screenshot /tmp/dealphabet-agent/catalog.png   # then read the PNG
node $S stop                                           # always stop when done
```

| Command | What it does |
| --- | --- |
| `start [--fresh] [--scenario <name>] [--size 800x560] [--virtual] [--real]` | Starts Vite and the app as systemd user units on the user's screen. `--size` opens the window at that size, to check the narrow layout (APP-25). `--fresh` wipes the throwaway data first. `--scenario` (with `--fresh`) seeds that data with a synthetic journey state from `tools/testdata`. `--virtual` uses a hidden Xvfb display instead. `--real` uses the user's real data folder: only when asked. |
| `text` | URL and all visible text. |
| `go "#/settings"` | Navigates, then prints the page. |
| `click "label"` | Clicks the button, link, or field whose text matches, then prints the page. |
| `type "label" "value"` | Fills an input, textarea, or select so React sees it, then prints the page. |
| `eval "js"` | Evaluates an expression in the page and prints the value. |
| `console` | Console messages so far, with level and source line. |
| `screenshot [file.png]` | The window at 1280 by 800. Read it with the Read tool. |
| `mem` | Memory used by the page process. |
| `logs [n]` | The app's stdout and stderr (Rust panics, WebKit warnings). |
| `db [app\|<plugin-id>] ["sql"]` | Queries the throwaway `app.sqlite` or a plugin's `plugin.sqlite`. Without SQL it lists the tables. |
| `reset` | Stops the app and deletes the throwaway data folder. |
| `status` | Which units run, page memory, and the saved state. |

To test the IMAP copy, start GreenMail first: `cargo run -p dealphabet-testdata -- greenmail start` prints the port, the sign-in, and the password. Use the `gmail-move-imap-ready` scenario, and connect to `127.0.0.1:<port>`. Stop it with `greenmail stop` when done. Fill the connect form through `eval`, because `type` does not find fields labelled only by `aria-label`:

```bash
node $S eval '(()=>{const el=document.querySelector("input[aria-label=\"Server\"]");Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,"value").set.call(el,"127.0.0.1:44681");el.dispatchEvent(new Event("input",{bubbles:true}));return el.value})()'
```

Check the Server field reads `127.0.0.1` before you press "Allow and connect", so no test password goes to a real server.

To test a screen deep in a journey, start from a scenario instead of clicking there: `node $S start --fresh --scenario gmail-prepare-started`. `cargo run -p dealphabet-testdata -- list` names them. A missing scenario is added in `tools/testdata`, following the `test-data` skill. Never test with real personal data.

The app runs with `MemoryMax=1500M` and stops itself after 15 minutes. Vite stays up between runs until `stop`. If the user's own `pnpm dev` already serves port 1420, the script uses that Vite and leaves it running.

The window uses the desktop GPU. Leave `WEBKIT_DISABLE_DMABUF_RENDERER` unset. Set it only when the window fails to open on a machine with no GPU.

`CARGO_TARGET_DIR` may point at a sandbox cache. Unset it for this build. A debug launch rewrites `packages/plugin-client/src/bindings.ts` from the binary in `target/debug/`, so an older binary there drops new commands from the page.

## 3. Compare with the design

Follow the `design-frames` skill. Render the frame with `python3 tools/design/render.py <frame>`, screenshot the same state of the app, and read both images. Report differences in layout, text, and color. Frames and the app share the ui-kit tokens and the same font, Inter, so a difference is real. Frame names are in `docs/app/design/screens.md` and each plugin's `design/screens.md`.

## 4. When something is wrong

Work through this before guessing:

1. `node $S status`. If the app unit stopped, read `node $S logs`. A Rust panic or a failed `Core::open` shows there.
2. `start` says the page did not settle, or a command says the inspector did not answer: run `node $S mem`. Memory near the cap means JavaScript is looping. Look for navigation or state updates during render. Redirects belong in a route's `beforeLoad`.
3. The page shows "Dealphabet could not start" or "Something went wrong": the stack is on screen. Use `node $S text`.
4. Blank page with no error: `node $S console`, then `node $S eval "document.getElementById('root').innerHTML"`.
5. A command returned an error: the UI shows the backend's message. Check the command in `apps/desktop/src-tauri/src/commands.rs` and the core call behind it.

Known issues and their fixes are in `docs/process/troubleshooting.md`. Read it when a symptom looks familiar. When a new issue takes real debugging, add an entry there in the same change that fixes it.

## Do not

- Do not run the app without the memory cap: no plain `pnpm dev` or `target/debug/dealphabet-desktop` from the agent. A runaway page once used all the VM's memory and froze the machine.
- Do not drive the app through a browser (Chrome or the built-in browser tools). A normal browser has no Tauri backend, so the app only shows its "could not read its data folder" message.
- Do not use the user's real data folder (`--real`, or `db` on it) unless the user asks.
- Do not leave units running at the end of a turn. Run `node $S stop`.
- Do not use `--virtual` by default. The user wants to see the window.
- Do not set `WEBKIT_DISABLE_DMABUF_RENDERER`. That forces software painting. The desktop GPU is already in use.
