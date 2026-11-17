# Rust test speed

Its figures are from 2026-11-14 and are older than the code. The current measurements and plan are in [test-speed-plan.md](test-speed-plan.md).

Why the `rust tests` step of `pnpm check --all` took about 147 s, measured on 2026-11-14, and what to do about it. The machine is the dev VM: 8 cores, 21 GB, rustc 1.99.1, Podman installed. No nextest or mold; sccache 0.19.0 was installed later the same day, measured below. The first measurements were on the branch before #149 and #150; the last ones are after merging them.

## Where the 147 s goes

`wf check` runs its steps one after another, and `cargo test --workspace` builds before it runs. Clippy before it only type-checks, so the test step always does the code generation itself.

| Part | Seconds | Note |
| --- | --- | --- |
| Cold build of every test binary (a new worktree) | 105 wall, 486 CPU | 814 units, 31 test binaries. The slowest: gtk 23, `freeorbit-testdata` test lib 17, `freeorbit-uplink` 16 twice (lib and test lib), tauri-utils 15 and 10, gio 13, rmcp 13, `freeorbit-desktop` 12. |
| Rebuild after a one-file change | 4 to 7 | Uplink backend 4.2, core 6.6, plugin-api 7.1. |
| Run, warm, before #149 and before the fixes | 47 | `freeorbit-testdata --lib` alone is 35 of it. |
| Run, warm, with the `TCP_NODELAY` fix, before #149 | 31 | 795 passed. |
| Run, warm, after merging #149 and #150 | 33 | Two runs, 33.0 and 33.1. 801 passed. The new AI-off walk adds about 15 s of work. |

So the 147 s is a cold build plus the run: about 105 + 45. Each worktree has its own `target/`, so the first check in a new worktree pays the whole build. A second full check in the same worktree takes 38 s for every step.

## The slowest tests

Each binary was run on its own with libtest's `--report-time` (`RUSTC_BOOTSTRAP=1`, `-Z unstable-options --format json`), from its package folder, under a 600 s timeout. Nothing hung. Seconds before the `TCP_NODELAY` fix, after it, and after merging #149 and #150 (blank: renamed or gone):

| Test | Binary | Before | Fix | Merged |
| --- | --- | --- | --- | --- |
| `scenarios::ai_off::every_state_but_the_ai_ones_opens_with_ai_off` (new in #149) | testdata lib | | | 21.7 |
| `u::prepared::tests::every_38e_state_builds_and_opens_on_its_fixed_today` | testdata lib | 21.5 | 6.6 | 8.9 |
| `u::plugin_tests::copy::a_dropped_connection_fails_the_folders_and_a_retry_finishes_without_duplicates` | testdata lib | 12.7 | 2.9 | |
| `u::plugin_tests::gmail_imap::the_copy_reads_gmail_and_writes_the_new_mailbox` | testdata lib | 8.7 | 8.8 | |
| `d::shared::tests::the_large_mix_opens_with_its_counts` | testdata lib | 8.6 | 9.2 | 15.4 |
| `u::assess::tests::every_state_leaves_its_archive_as_written` (now `each_way_in_…`) | testdata lib | 6.5 | 7.2 | 9.4 |
| `e2e_files::tests::uplink_writes_its_fixtures_and_the_quick_profiles` | testdata lib | 6.2 | 6.0 | 7.9 |
| `u::assess::tests::large_comes_in_three_parts_and_any_part_finds_the_others` | testdata lib | 5.5 | 5.4 | 7.2 |
| `u::discover::tests::every_state_leaves_its_archive_as_written` (now `a_stopped_scan_…`) | testdata lib | 4.1 | 4.4 | 5.3 |
| `u::assess::tests::the_assess_states_hold_what_they_say_and_leave_the_archive_alone` | testdata lib | 3.9 | 3.7 | 5.3 |
| `e2e_files::tests::downlink_writes_its_fixtures_and_each_profile_as_json` | testdata lib | 2.1 | 1.9 | 4.6 |
| `u::retire::tests::the_watch_and_retire_states_hold_what_they_say` | testdata lib | 3.6 | 1.3 | 1.5 |
| `u::forwarding::tests::the_forward_states_hold_the_users_marks_and_send_or_read_nothing` | testdata lib | 3.1 | 0.7 | |
| `the_panel_shows_the_instructions_and_says_where_text_goes` | core `chat` | 3.1 | 3.1 | under 0.1 |
| `u::plugin_tests::finish::forwarded_mail_proposes_only_new_services_and_nothing_is_added_until_accepted` | testdata lib | 3.0 | 3.0 | |
| `u::notify::tests::twelve_two_failed_sends_ten_and_retries_only_c2_and_c4` | testdata lib | 2.9 | 1.5 | 1.6 |
| `u::plugin_tests::tell::smtp_sends_one_each_and_a_retry_sends_only_the_failed` | testdata lib | 2.9 | 2.8 | |
| `u::discover::tests::the_discover_states_hold_what_they_say` | testdata lib | 2.8 | 3.2 | 3.6 |
| `a_backup_can_hold_nothing_outside_the_data` | core `data_folder` | 2.2 | 2.2 | 2.3 |

`u::` is `uplink::`, `d::` is `downlink::`. In a full run the tests share 8 cores, so a CPU-bound test reads slower there than alone: the AI-off walk takes 14.7 s alone and 21.7 s in the run.

By binary, wall seconds before, with the fix, and merged: `freeorbit-testdata` lib 35.0, 18.6, 23.6; core `chat` 3.2, 3.2, 1.0; core `data_folder` 2.2 each time; core `model_download` 1.5; `freeorbit-uplink` lib 1.3; core lib 0.6. The other binaries take under 0.2 s each.

## Why the slow ones are slow

Comparing `time`'s real and user seconds for a test alone sorts them by kind.

- **Waiting on loopback, fixed.** Before the fix, the 38e all-states test took 21.3 s on 4.2 s of CPU, and the dropped-connection test 12.6 s on 0.18 s. Their threads sat in `epoll_wait` and socket reads. The in-process mailbox stand-in writes each IMAP reply line as its own write, and `DropProxy` forwards each read as its own write, on sockets without `TCP_NODELAY`. Nagle's algorithm then holds each small write until the client's delayed ACK, about 40 ms. The plugin's own IMAP socket has had the setting since 2026-10-30, so this was the same issue on the test side.
- **Waiting on GreenMail, done in #149.** 26 tests used the Podman GreenMail container, 34.6 s of summed test time, and the Gmail copy test spent 7.2 s of 9.6 s waiting on GreenMail. #149 moved them to the in-process stand-in; only the live screens keep GreenMail.
- **A connect timeout, fixed here.** The core chat panel test set the model address to `http://192.168.1.20:11434`, and the panel's model lookup waited about 3 s for a LAN address that does not answer. It now uses `models.home.arpa` (RFC 8375), still a home-network address, which fails in milliseconds.
- **Computing in a debug build.** The AI-off walk (over 100 states, built in parallel inside the test: 14.7 s alone on 33 s of CPU), the large mix, the assess states, the e2e files, and the large archive in three parts each spend their time computing. They write and read generated archives, datasets, and app states in unoptimized code.
- **Not a cause here.** fsync: `/tmp` is tmpfs, and moving the temp folders to `/dev/shm` changed nothing. Sleeps in the code: the polling loops sleep 10 to 50 ms and were not on the slow paths. The 4.5 GB and 64 MiB cases are `#[ignore]` and do not run. Serial locks: no test takes one.

## Flaky tests

None failed in ten full runs here. Two likely causes of the one-off failures seen on 2026-11-14:

- **A second run killed the first run's GreenMail.** `greenmail::shared()` removed every `dlph-greenmail-test-*` container before it started its own, so two worktrees testing at once could break each other. Since #149 the tests no longer use GreenMail, so this should not recur in `cargo test`.
- **Timing asserts under a cold build.** Some core tests assert that a reply came within a bound, or sleep a fixed 400 ms for a background thread. A cold build loads all 8 cores, which can stretch them. Not reproduced.

## Approaches

Savings are for a warm run unless the row says cold. Done marks what is in this change or on main.

| Approach | Saving | Cost | Risk |
| --- | --- | --- | --- |
| **Done.** `TCP_NODELAY` on the mailbox stand-in's and `DropProxy`'s sockets | 16 s a run (47 → 31) | Two lines | None: test code only |
| **Done in #149.** The GreenMail tests on the in-process stand-in | No Podman in `cargo test` | | |
| **Done.** The chat panel test's address fails at once | 2 s off the core tests | One line | None |
| **Done.** Fast first: `rust tests (changed)` in `pnpm check` | The per-change check now runs the tests of each touched package; before, it ran no Rust tests | A script, `tools/check/rust-changed.mjs`, with a test | See below |
| sccache, local disk cache (**installed**, `rustc-wrapper` in `~/.cargo/config.toml`) | None for a new worktree: 105 → 107 s. 68 s (105 → 37) only when the same build folder is built again, such as after `cargo clean` | Done | It costs about 790 MB of cache per build folder's set of crates. See [sccache and new worktrees](#sccache-and-new-worktrees) |
| Share one build folder across worktrees: `build.target-dir` in `~/.cargo/config.toml`, or `CARGO_TARGET_DIR` as [development.md](../workflow/development.md) suggests for disk space | Cold build 105 → 4 to 7 s in a new worktree; the one approach measured here that saves it | One line, per machine | Two sessions building at once wait on cargo's lock, and each branch switch rebuilds what differs. Not chosen |
| mold as linker | A few seconds per rebuild over 31 test binaries; not measured | Install: `sudo pacman -S mold`, and a `.cargo/config.toml` linker line | Low on Linux; release builds keep the default linker |
| Fewer test binaries: core's 10 and the catalog's 8 integration test files as one binary each | Less linking on every rebuild, about 1 s each; not measured | Small, moves files | Low; the catalog tool is to be removed (D-GM-064) |
| Dependencies at `opt-level = 1` in the dev profile | Run 31 → 23 s (testdata 18.6 → 14.7, `data_folder` 2.2 → 0.2), before #149 | One profile line | Cold build 105 → 189 s, and every dev build of the app pays it. Not worth it while most checks start cold. `opt-level` for a few hot crates, such as age's scrypt, could keep most of the gain; not measured |
| nextest, a process per test and test groups | Wall time near the longest test; retries show flakes | Install: `cargo install cargo-nextest --locked` | Medium: `OnceLock`-shared fixtures stop being shared |
| Share built scenarios between tests | Some of the state tests' time: the AI-off walk and the 38e test build many of the same states | Medium | Medium: a test that changes a shared state breaks others |
| Heavy cases behind a feature or `#[ignore]`, for the full check only | Up to 20 s per change | Small per test | The full check must then run them, or they rot |

### How fast first works

`rust tests (changed)` runs in `pnpm check` when the branch changes a file in a Rust package (its `paths`). The script:

- lists the branch's changed files since its merge-base with `origin/main`, committed or not, and maps each to the workspace package whose folder holds it. The workspace `Cargo.toml` or `Cargo.lock` touches every package.
- builds with `cargo test --workspace --no-run`, the same build as the full check. `cargo test -p` builds a different feature set for each set of packages: `-p core -p uplink` rebuilt both crates in 11 s after a workspace build, and each new set would do it again.
- runs only the touched packages' test binaries, each from its package folder.
- runs nothing under `wf check --all`, where `rust tests` runs the whole suite. The kit tells a step nothing about `--all`, so the script looks for it in its parent processes' arguments under `/proc`. Elsewhere it runs, and the full check repeats the touched tests. A kit flag for this, such as `WF_CHECK_ALL=1` in a step's environment, would replace that.

It tests only the touched packages, not the packages that depend on them: a change to `core` runs core's tests, and the testdata tests that build on core run in the full check. Measured on this branch (core and testdata touched): `pnpm check` 101 s with a cold lint, `rust tests (changed)` 31 s with 453 tests; `pnpm check --all` 38 s, with `rust tests (changed)` at 0 s and `rust tests` at 33 s.

## sccache and new worktrees

Measured after Ken installed sccache 0.19.0. Each run is a cold `cargo test --workspace --no-run` into an empty build folder, on an sccache server of its own (its own port and cache folder), so the shared cache was not touched:

| Build | Seconds | Cache hits |
| --- | --- | --- |
| Empty cache | 105 | 0 of 589 |
| Warm cache, another build folder in the same worktree | 93 | 31 (5%) |
| Warm cache, a second worktree at another path, `SCCACHE_BASEDIRS` set to each worktree | 107 | 31 (5%) |
| Warm cache, the same build folder again | 37 | 589 (all) |

The cache key holds the absolute paths of a crate's dependencies, since rustc is given them as `--extern name=<build folder>/debug/deps/…`. A new worktree's build folder is at a new path, so only the 31 crates with no dependencies hit. `SCCACHE_BASEDIRS` did not change that for Rust. 190 calls per build are never cached (build scripts run, proc macros, binaries), and the 37 s left on a full hit is them, the workspace crates, and linking.

So sccache saves time only when a build folder is rebuilt at the same path. A new worktree pays the full 105 s with or without it. Keeping it costs little; it is Ken's call whether to.

## Recommended plan

1. Land this change: the `TCP_NODELAY` fix, the chat panel address, and fast first.
2. For the cold build in a new worktree, two thirds of the 147 s: sccache does not help (above). The one measured fix is a shared build folder, where parallel sessions wait on each other's builds. Until the cold build is solved, it stays: about 105 s for a worktree's first check.
3. Then, if the full check is still too slow: share built states between the AI-off walk and the 38e test, or `opt-level` for a few hot dependencies, measured one at a time.

On a worktree that has built before, the full check's Rust tests take about 33 s. A new worktree still pays about 105 s to build.
