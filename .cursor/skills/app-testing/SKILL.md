---
name: app-testing
description: >-
  Runs, tests, and debugs the Dealphabet desktop app (Tauri 2, Rust, React)
  without the user: runs the checks, launches the app on a hidden virtual
  display under a memory cap, reads the window text and console, clicks and
  types, takes screenshots to compare with the Lunacy review PNGs, and reads
  the app's SQLite data. Use after changing app, plugin, or UI code, before
  proposing a commit, and when the user asks to run, test, try, debug, or
  screenshot the app, or reports a blank window, a crash, or a screen that
  looks wrong.
---

# App testing

The user is new to Rust and frontend tools. Test changes yourself before handing back, and say what you checked. Do not ask the user to run the app for something this skill can check.

All commands run from the repo root. Commands that start the app, read it, or stop it need the `all` permission: they use systemd user units, `/tmp`, and the repo's `target/` folder. Cargo and pnpm commands that download need `full_network`.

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

```bash
cargo build -p dealphabet-desktop                      # with the all permission, so it lands in target/
S=.cursor/skills/app-testing/scripts/app.mjs
node $S start --fresh                                  # fresh install; prints the first screen
node $S click "Continue to the catalog"                # prints the next screen
node $S screenshot /tmp/dealphabet-agent/catalog.png   # then read the PNG
node $S stop                                           # always stop when done
```

| Command | What it does |
| --- | --- |
| `start [--fresh] [--visible] [--real]` | Starts Xvfb, Vite, and the app as systemd user units. `--fresh` wipes the throwaway data first. `--visible` uses the user's screen instead of Xvfb. `--real` uses the user's real data folder: only when asked. |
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

The app runs with `MemoryMax=1500M` and stops itself after 15 minutes. Vite stays up between runs until `stop`. If the user's own `pnpm dev` already serves port 1420, the script uses that Vite and leaves it running.

## 3. Compare with the design

The frames are PNGs in `docs/design/review/app/` and `docs/design/review/<plugin-id>/`, listed in `docs/app/design/screens.md` and each plugin's `design/screens.md`. Take a screenshot of the same state and read both images. Report differences in layout, text, and color. Inter is not installed on this machine, so text renders in the system font. That difference is expected.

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
- Do not drive the app through the Cursor browser. A normal browser has no Tauri backend, so the app only shows its "could not read its data folder" message.
- Do not use the user's real data folder (`--real`, or `db` on it) unless the user asks.
- Do not leave units running at the end of a turn. Run `node $S stop`.
