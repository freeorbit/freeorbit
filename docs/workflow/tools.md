# Tools

Every program this project needs outside its own lockfiles, why it is here, and what happens without it. `pnpm check:tools` reads the table under [The list](#the-list) and says what is missing on this computer. To add a tool, add its row in the same change as the code that calls it.

Everything here was run on Arch Linux. The install lines for other systems are written from each project's own instructions and have not been run. A contributor who runs one corrects it here.

## The list

Need is `required` for building and checking the app, `review` for the code review, or `optional`. Runs on is `all`, or `linux` for a tool that exists only there.

| Tool | What it is for | Need | Runs on | Without it |
| --- | --- | --- | --- | --- |
| `cargo` | Rust 1.99 or later: builds and tests the app. | required | all | Nothing builds. |
| `node` | Node 24: the shell's build, and the scripts in `tools/`. | required | all | Nothing builds. |
| `pnpm` | The JavaScript packages, and every `pnpm` command here. | required | all | Nothing builds. |
| `git` | The repo. `pnpm doc:check` reads its file list. | required | all | The docs check stops. |
| `python3` | Renders the design frames, and runs the ledger and its tests. | required | all | `pnpm check` fails at tools, and no frame renders. |
| `chromium` | Draws frames to PNG, and checks them for overflow. | required | all | No frame renders. The app itself does not use it. |
| `podman` | Runs GreenMail, the fake mail server for tests. | optional | all | Tests that need mail say so and pass, and the mail-server scenarios cannot be built. |
| `sqlite3` | `pnpm app db`. | optional | all | It stops. |
| `magick` | ImageMagick: the screen review's contact sheets and crops. | optional | all | Read the pictures one at a time. |
| `gh` | Pull requests, squash merges, and GitHub from the command line. | optional | all | Open and merge pull requests on the website. |
| `opencode` | The second agent tool, in [ai-tools.md](ai-tools.md). | optional | all | Use Claude Code. |
| `systemd-run` | Starts the app for agent testing, under a memory cap. | optional | linux | `pnpm app` cannot start the app. See [Linux only](#linux-only). |
| `cargo-audit` | Known advisories in Rust crates. | review | all | The review stops and asks for it. |
| `cargo-deny` | Advisories, licenses, and where crates come from. | review | all | The review stops and asks for it. |
| `osv-scanner` | Advisories across both lockfiles. | review | all | The review stops and asks for it. |
| `cargo-machete` | Rust dependencies nothing uses. | review | all | The review stops and asks for it. |
| `gitleaks` | Secrets in the code and its history. | review | all | The review stops and asks for it. |
| `cargo-fuzz` | Fuzzes the mbox and archive readers, in full reviews. | review | all | The review stops and asks for it. |

The Tauri system libraries are not programs, so `pnpm check:tools` cannot see them. A build says when one is missing.

## Missing packages

What an agent does when a program is missing. The person at this computer installs system packages themself. Do not install them. The owner's computer runs Arch Linux; a teammate on another system gets the install line for theirs.

- **Not allowed:** sudo, a system package manager, npm -g, pip outside a project, cargo install, or a download-and-unpack into a system folder or the home directory. A temporary install under `/tmp` is not a substitute for asking.
- **Allowed:** checking whether a tool exists (`which`, `--version`, `pnpm check:tools`).
- **Where:** what the project uses, and how to install it on each system, is in [The list](#the-list) and [Installing](#installing).

- **Required.** The task cannot be done without a missing program (a CLI, a library, a browser, a font, a language runtime). Stop.
  - Name what is missing and why, and give the exact install command. On Arch, prefer `sudo pacman -S <pkg>`.
  - If it is not in the official repos, say so and give the AUR or `npm install -g` command.
  - Wait until they say it is installed, then continue.
- **Easier, not required.** The job can be done without it, but a missing dependency would make it clearly easier. Ask if it can be installed, even though the job can proceed without it.
  - Name the package, why it helps, and the install command. Recommend it when the gain is real.
  - If no, continue without it. If yes, wait until it is installed. Do not install it either way.
  - A tool the project keeps gets a row in [The list](#the-list).

## Installing

Install Rust and Node first. On any system, these need only Rust:

```sh
cargo install --locked cargo-audit cargo-deny cargo-machete cargo-fuzz
```

| System | The rest |
| --- | --- |
| Arch Linux, as used here | `sudo pacman -S rust nodejs pnpm git python chromium podman sqlite github-cli cargo-audit cargo-deny cargo-machete cargo-fuzz osv-scanner gitleaks webkit2gtk-4.1 gtk3 libappindicator-gtk3 librsvg openssl libsoup3` |
| Debian or Ubuntu | `sudo apt install git python3 chromium podman sqlite3 gh`, then the libraries in [Tauri's prerequisites](https://tauri.app/start/prerequisites/). |
| Fedora | `sudo dnf install git python3 chromium podman sqlite gh`, then the libraries in Tauri's prerequisites. |
| macOS | `brew install git python chromium podman sqlite gh pnpm osv-scanner gitleaks`, and Xcode's command line tools. |
| Windows | `winget install Git.Git Python.Python.3 Chromium Podman GitHub.cli pnpm.pnpm`, and the WebView2 and Visual Studio parts in Tauri's prerequisites. Get `osv-scanner` and `gitleaks` from their release pages. |

## Linux only

These work on Linux and have not been tried elsewhere. The app itself is meant to run on Windows too, and [open-questions.md](../log/open-questions.md) says what is untested there.

- **Agent app testing.** `pnpm app` (the kit's `wf app`) uses `systemd-run` for its memory cap, and `/tmp`. Without systemd, an agent can run every check but cannot drive the app.
- **The screen review.** `.claude/skills/screen-review/scripts/screens.mjs` drives the app through `wf app`, so it needs the same, plus `magick` and Chromium to render frames.
- **`chromium` by name.** `pnpm design:render` and `pnpm design:check` (the kit's `wf design`) call `chromium`, so it has to be on the path under that name.
- **The disk check.** `pnpm disk` (the kit's `wf disk`) uses `pgrep` and `systemctl` to see a running build and test app.
- **`pnpm fuzz`.** It sets `RUSTC_BOOTSTRAP` in the shell's Unix form.

## Why not something else

Checked on 2026-11-03, on 8 cores and 21 GB, from 63 session logs holding 3,256 shell commands. Measure again before adding one of these.

| Tool | Finding | Decision |
| --- | --- | --- |
| `mold`, `sccache` | A rebuild after a change takes 3 to 5 seconds. | Not needed. There is nothing to win. |
| `cargo-nextest` | The test run is 50 seconds, and the build is not the cost. It runs each test in its own process, and the tests share one GreenMail per process, so it would start one per test. | Not used. |
| `jq` | Agents read JSON with `python3`, which is already required. | Not needed. |
| `rg`, `fd`, `bat`, `eza`, `fzf` | Run 1 or 2 times each. The agent's own search tool does this work. | Not needed here. Keep them for yourself if you like. |
| `cargo-outdated` | It reports everything up to date here, as [troubleshooting.md](../log/troubleshooting.md) says. `direct-outdated.py` does the job. | Not used. |
