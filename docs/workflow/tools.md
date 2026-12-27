<!-- From the freeorbit-workflow kit's docs/workflow/tools.md. Change this project's parts in place, between their wf:local lines; change the rest in the kit, then run wf docs sync. -->
# Tools

Every program the workflow and this project need outside their own lockfiles, why each is here, and what happens without it. To add a tool, add its row in the same change as the code that calls it.

`npx wf tools` reads both tables under [The list](#the-list), says what is missing on this computer, and fails only for a required one.

<!-- wf:local intro -->
`pnpm check:tools` runs the kit's `wf tools`.

Everything here was run on Arch Linux. The install lines for other systems are written from each project's own instructions and have not been run. A contributor who runs one corrects it here.
<!-- /wf:local intro -->

## The list

Need is `required` for building and checking, `review` for the code review, or `optional`. Runs on is `all`; `unix` for Linux and macOS, where a part of the kit that does not run on Windows needs it; or `linux` for a tool that exists only there.

### The kit's

What the workflow kit's own commands call. A feature the project has off needs none of its tools.

| Tool | What it is for | Need | Runs on | Without it |
| --- | --- | --- | --- | --- |
| `node` | Node 24 or later: every `wf` command. | required | all | Nothing in the kit runs. |
| `git` | The repo.<br>• `wf doc:check` reads its file list, and the hooks and reviews read its history.<br>• `wf review check` needs 2.38 or later with `--base` or after a merge.<br>• On Windows, Git for Windows, whose `sh` runs the project's commands and the hooks. | required | all | The docs check stops. |
| `python3` | Python 3.10 or later: the review ledger and its scans, and their tests. On Windows it is the `py` launcher. | required | all | `wf ledger` and `wf scan` stop. |
| `gh` | Pull requests, squash merges, `wf github`, `wf signoffs` reading a pull request, and it and `wf done chunk` confirming an admin's bypass. | optional | all | Open and merge pull requests on the website. |
| `chromium` | Design frames and the web driver: draws frames to PNG, checks them, and runs the web app. Chrome counts, in macOS's Applications too, and on Windows Chrome or Edge. | required | all | No frame renders; set `design.browser` to a browser's program. |
| `magick` | ImageMagick 7: design's question sheets, and the screen review's contact sheets and crops. On Windows its `magick.exe`, on the PATH or under Program Files. | optional | all | No sheet is made; read the pictures one at a time. |
| `systemd-run` | `wf app`: starts the servers and the app as user units, under a memory cap. | optional | linux | `wf app` runs them as process groups instead, or on Windows process trees, with the time limit and no memory cap, as on macOS. |
| `kwin_wayland` | A screen run set to `virtual` (`screens.runs`): each app on its own virtual display. | optional | linux | One app at a time, on the user's screen. A web app's run is headless and needs none. |
| `sqlite3` | `wf app db` on a SQLite database in the throwaway data. | optional | all | Read the database with another tool. |
| `psql` | `wf app db` on a PostgreSQL database `app.databases` names. | optional | all | Query it with another client. |
| `journalctl` | `wf app logs`, from the app's systemd unit. | optional | linux | `wf app logs` shows nothing; the app still runs. |
| `notify-send` | The ask pages' desktop notices on Linux, and `wf view notify`. macOS uses `terminal-notifier` or `osascript`, and Windows PowerShell. | optional | linux | The page falls back to the browser's notices. |
| `opencode` | The second agent tool, in [ai-tools.md](ai-tools.md). | optional | all | Use Claude Code. |

### This project's

<!-- wf:local list -->
| Tool | What it is for | Need | Runs on | Without it |
| --- | --- | --- | --- | --- |
| `cargo` | Rust 1.99 or later: builds and tests the app. | required | all | Nothing builds. |
| `pnpm` | The JavaScript packages, and every `pnpm` command here. | required | all | Nothing builds. |
| `shellcheck` | `pnpm check`: reads every shell script for mistakes. | required | all | The check stops at its shell scripts step. |
| `podman` | Runs GreenMail, the fake mail server for app runs and the live screens. | optional | all | The live mail-server scenarios cannot be built. The tests use the in-process mailbox stand-in and need no Podman. |
| `sqlite3` | `pnpm app db`. | optional | all | It stops. |
| `Xvfb` | `pnpm media:capture`: the hidden display the app is shot on. | optional | linux | The capture script stops and names it. |
| `ffmpeg` | `pnpm media:capture`: grabs the shots and records and encodes the clips; `pnpm media:video` joins them into the videos. | optional | all | The capture and video scripts stop and name it. |
| `cargo-audit` | Known advisories in Rust crates. | review | all | The review stops and asks for it. |
| `cargo-deny` | Advisories, licenses, and where crates come from. | review | all | The review stops and asks for it. |
| `osv-scanner` | Advisories across both lockfiles. | review | all | The review stops and asks for it. |
| `cargo-machete` | Rust dependencies nothing uses. | review | all | The review stops and asks for it. |
| `gitleaks` | Secrets in the code and its history. | review | all | The review stops and asks for it. |
| `cargo-fuzz` | Fuzzes the mbox and archive readers, in full reviews. | review | all | The review stops and asks for it. |

The Tauri system libraries are not programs, so `pnpm check:tools` cannot see them. A build says when one is missing.
<!-- /wf:local list -->

## Missing packages

What an agent does when a program is missing. The person at this computer installs system packages themself. Do not install them.

- **Not allowed:** sudo, a system package manager, npm -g, pip outside a project, cargo install, or a download-and-unpack into a system folder or the home directory. A temporary install under `/tmp` is not a substitute for asking.
- **Allowed:** checking whether a tool exists (`which`, `--version`, `npx wf tools`).
- **Where:** what the project uses, and how to install it on each system, is in [The list](#the-list) and [Installing](#installing).

- **Required.** The task cannot be done without a missing program (a CLI, a library, a browser, a font, a language runtime). Stop.
  - Name what is missing and why, and give the exact install command for this computer's system.
  - If it is not in the system's own packages, say so and give the command for where it comes from.
  - Wait until they say it is installed, then continue.
- **Easier, not required.** The job can be done without it, but a missing dependency would make it clearly easier. Ask if it can be installed, even though the job can proceed without it.
  - Name the package, why it helps, and the install command. Recommend it when the gain is real.
  - If no, continue without it. If yes, wait until it is installed. Do not install it either way.
  - A tool the project keeps gets a row in [The list](#the-list).

<!-- wf:local system -->
The owner's computer runs Arch Linux; a teammate on another system gets the install line for theirs. On Arch, prefer `sudo pacman -S <pkg>`, and say when a package is only in the AUR.
<!-- /wf:local system -->

## Installing

<!-- wf:local installing -->
Install Rust and Node first. On any system, these need only Rust:

```sh
cargo install --locked cargo-audit cargo-deny cargo-machete cargo-fuzz
```

| System | The rest |
| --- | --- |
| Arch Linux, as used here | `sudo pacman -S rust nodejs pnpm git python chromium podman sqlite github-cli cargo-audit cargo-deny cargo-machete cargo-fuzz osv-scanner gitleaks shellcheck webkit2gtk-4.1 gtk3 libappindicator-gtk3 librsvg openssl libsoup3` |
| Debian or Ubuntu | `sudo apt install git python3 chromium podman sqlite3 gh shellcheck`, then the libraries in [Tauri's prerequisites](https://tauri.app/start/prerequisites/). |
| Fedora | `sudo dnf install git python3 chromium podman sqlite gh ShellCheck`, then the libraries in Tauri's prerequisites. |
| macOS | `brew install git python chromium podman sqlite gh pnpm osv-scanner gitleaks shellcheck`, and Xcode's command line tools. |
| Windows | `winget install Git.Git Python.Python.3 Chromium Podman GitHub.cli pnpm.pnpm koalaman.shellcheck`, and the WebView2 and Visual Studio parts in Tauri's prerequisites. Get `osv-scanner` and `gitleaks` from their release pages. |
<!-- /wf:local installing -->

## Linux only

The kit's commands below work with more on Linux, and what they do elsewhere. CI runs the tests and `dev/smoke.mjs` on Linux, macOS, and Windows.

- **Agent app testing.** `npx wf app` uses `systemd-run` for its memory cap where it can. On macOS, or without a user systemd, it runs each server and the browser as a process group, and on Windows as a process tree, with the time limit and no memory cap.
- **The screen review.** `npx wf screens` drives the app through `wf app`, so it needs the same, plus `magick` and Chromium to render frames. Virtual displays, for an app with a window, are KWin's, on Linux.
- **A tauri app** runs on Linux and macOS. On Windows `wf app`, `screens`, and `try` run a web app, as `docs/platforms/windows.md` in the kit says.
- **The disk check.** `npx wf disk` uses `pgrep` and `systemctl` to see a running build and test app, and on Windows `tasklist`.

<!-- wf:local linux -->
- **`pnpm fuzz`.** It sets `RUSTC_BOOTSTRAP` in the shell's Unix form.

The app itself is meant to run on Windows too, and [open-questions.md](../log/open-questions.md) says what is untested there.
<!-- /wf:local linux -->

<!-- wf:local more -->
## Why not something else

Checked on 2026-11-03, on 8 cores and 21 GB, from 63 session logs holding 3,256 shell commands. Measure again before adding one of these.

| Tool | Finding | Decision |
| --- | --- | --- |
| `mold`, `sccache` | A rebuild after a change takes 3 to 5 seconds. | Not needed. There is nothing to win. |
| `cargo-nextest` | The test run is 50 seconds, and the build is not the cost.<br>• It runs each test in its own process | Not used. |
| `jq` | Agents read JSON with `python3`, which is already required. | Not needed. |
| `rg`, `fd`, `bat`, `eza`, `fzf` | Run 1 or 2 times each. The agent's own search tool does this work. | Not needed here. Keep them for yourself if you like. |
| `cargo-outdated` | It reports everything up to date here, as [troubleshooting.md](../log/troubleshooting.md) says. `direct-outdated.py` does the job. | Not used. |
<!-- /wf:local more -->
