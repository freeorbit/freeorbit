# App testing

Freeorbit's part of agent app testing. The steps, the `wf app` commands, and the run steps are in the workflow kit's `app-testing` skill (the `stack-tauri-rust` plugin), which reads this doc. The driver's settings are `app` in `.workflow/config.json`, and Freeorbit's start and stop hooks are `tools/testdata-cli/app-hooks.mjs`.

The user is new to Rust and frontend tools, so test changes before handing back and say what was checked.

## Checks

While working, run `pnpm check` and only the Rust tests that cover the change, such as `cargo test -p <crate>`. Run `pnpm check --all` once before handing back.

```bash
pnpm check          # all but the Rust tests, for while working; output is in .cache/check/
pnpm check --all    # every check, at chunk end and before a pull request
```

The paused-copy state reads DS-APP-32 `large` and takes about a minute, so it is left out of both. Run it after changing the copy:

```bash
cargo test -p freeorbit-testdata slow_38e -- --ignored
```

The mail tests use the in-process mailbox stand-in, so they run without Podman.

A Rust command change shows up in the TypeScript only after `cargo test --workspace` has rewritten `bindings.ts`. Commit that file with the change.

## Build and start

```bash
env -u CARGO_TARGET_DIR cargo build -p freeorbit-desktop   # all permission; must land in target/
pnpm -s app start --fresh --scenario gmail-setup-file-address-set  # about 1.5 s; prints the first screen
pnpm -s app run 'go #/plugins/uplink/move' 'click "Forward new mail"' 'click "I added it"' \
  'expect Done. You said you added it.' 'fits' 'shot /tmp/freeorbit-agent/forward.png'
pnpm -s app stop
```

`CARGO_TARGET_DIR` may point at a sandbox cache, so unset it for this build. A debug launch rewrites `packages/plugin-client/src/bindings.ts` from the binary in `target/debug/`, so an older binary there drops new commands from the page.

The smallest window is 800 by 560 (APP-25): check it with `start --size 800x560` and the `fits` step.

`start` takes two more options from the hooks:

| Option | What it does |
| --- | --- |
| `--scenario <name>` | With `--fresh`, seeds the throwaway data with a journey state from the test data.<br>• A plugin that names a day (`scenario_today`) opens the app on it<br>• So the scenario's due dates read as the spec means |
| `--cache <dir>` | Builds each scenario once into `<dir>/<name>` and copies it after, for a run of many starts, as a screen review does. |

`FREEORBIT_AGENT_INSTANCE=N` gives a second app its own state, data folder, unit, and inspector port (9333 + N). The `screen-review` skill uses it for parallel apps on virtual displays.

## Scenarios

- To test a screen deep in a journey, start from a scenario instead of clicking there: `pnpm -s app start --fresh --scenario gmail-prepare-started`. `cargo run -p freeorbit-testdata -- list` names them.
- A missing scenario is added in the test data, `testdata/app` or the plugin's `testdata/generator`, following the `design-test-data` skill.
- To load a different test archive into a scenario's data folder before `start`, as if the user chose it on Prepare, run `cargo run -p freeorbit-testdata -- archive uplink <file> --data <folder> [--read]`.

`pnpm -s app db` lists the tables in the throwaway `app.sqlite`; `pnpm -s app db uplink "<sql>"` queries that plugin's `plugin.sqlite`.

## Test services

To test the assistant, start from a scenario that points it at the stand-in model, such as `gmail-ask-providers` or `downlink-ai-on-local`.

- Building one starts the stand-in, a scripted server at `127.0.0.1:11435` that every app shares, and `stop` stops it. A test binary serves its own on a free port instead, so binaries running side by side keep apart (D-APP-076).
- The app reaches its Claude stand-in at `/paced`, where each guide reply takes 1.5 s so a screen can catch a Guides run in flight; tests use the root address and get replies at once (D-APP-074).
- It answers from each plugin's `plugins/<plugin-id>/testdata/generator/model.toml`, by what the request says, and serves a search and a page reader at `/mcp`.
- `journalctl --user -u freeorbit-agent-model` shows each request whole, so a new line can be written from it; an unscripted request gets a reply saying so.
- Wait for an answer with `until <text>`. A stand-in left from an older build is restarted on the next start.
- A scenario can name test settings for the app's start in `test-env.json` in its data folder, such as `update-ready`, which points the update check at the stand-in's feed. `start` passes each `FREEORBIT_` setting in it to the app.
- A scenario that signs in keeps the sign-in in `test-secrets.json` in its data folder, which a debug app reads in place of the keychain.
- One that reads mail live signs in to the screens' GreenMail on fixed ports (IMAP 11143, SMTP 11025), as its own mailbox user; `start` brings it up and `stop` removes it.
- `FREEORBIT_TEST_HOSTS` sends `models.lan` and `tools.lan` to this computer, so the stand-in can be a model or tool server on another computer, and the stand-in's port 11144 passes slowly through to GreenMail, to hold a copy partway.
- `FREEORBIT_TEST_CATALOG` names `test-catalog.json`, a model list the stand-in serves: its runner archive, whose `llama-server` script runs the stand-in's chat, and one model, whole or held at 42%.

To test a real web search tool server, add `http://127.0.0.1:8889/mcp` in Settings. `pnpm dev`, and so `pnpm try`, starts it first: SearXNG at `127.0.0.1:8888` behind mcp-searxng, in Docker, from `tools/searxng/compose.yml`.

- Without Docker, `pnpm dev` says so and starts the app anyway. `pnpm search:up` starts it alone, and `pnpm search:down` stops it.
- It searches the real web, so use it by hand, never in a test or a scenario, which use the stand-in's `/mcp`.

To test the IMAP copy, start GreenMail first: `cargo run -p freeorbit-testdata -- greenmail start` prints the port, the sign-in, and the password.

- Use the `gmail-move-choosing` scenario, and connect to `127.0.0.1:<port>`.
- Stop it with `greenmail stop` when done.
- Put `expect This app will connect to 127.0.0.1` before you press "Allow and connect", so no test password goes to a real server:

```bash
pnpm -s app run 'go #/plugins/uplink/move' 'type Server 127.0.0.1:44681' \
  'type "App password" dlph-app-password-1' 'expect This app will connect to 127.0.0.1' 'click "Allow and connect"'
```

GreenMail also serves SMTP, on the port `greenmail start` prints as `smtp`. The Tell your contacts tab sends to the provider's own SMTP server, so to send into GreenMail, open the confirmation with the button and then start the send with `eval "window.__TAURI_INTERNALS__.invoke('uplink_tell_send',{server:'127.0.0.1',port:<smtp>})"`.

To test a model download, run `FREEORBIT_TEST_MODEL=1 pnpm -s app start --fresh`. The app then lists a 1.2 MB test model instead of the full ones. Do not download a full model unless the task is about that model.

## Stubs

The system pickers cannot be driven. Before a step that opens one, set its answer, as one quoted word with an absolute path: `"eval \"window.__freeorbitPickStub = { save: '$PWD/.cache/e2e/out.csv' }\""`, with `file` and `folder` for the others. An answer not set opens the real picker. Links and mail drafts go to `window.__freeorbitLinkStub = []` the same way.

## Look and compare

To look over many screens rather than test a flow, use the `screen-review` skill. To compare a screen with its frame, render it with `pnpm design:render <frame>`. Frames and the app share the ui-kit tokens and the same font, Noto Sans, so a difference is real. Frame names are in `docs/app/design/screens.md` and each plugin's `design/screens.md`.

## When something is wrong

A failed `Core::open` shows in `pnpm -s app logs`. The page shows "Freeorbit could not start" or "Something went wrong" with the stack on screen. A command's backend is in `apps/desktop/src-tauri/src/commands/`, and the core call behind it. Redirects belong in a route's `beforeLoad`, not in render. Known issues and their fixes are in [troubleshooting.md](../log/troubleshooting.md).
