# Rust test speed

Why the `rust tests` step of `pnpm check --all` took about 147 s, measured on 2026-11-14, and what to do about it. The machine is the dev VM: 8 cores, 21 GB, rustc 1.99.1, Podman installed. No nextest, sccache, or mold.

## Where the 147 s goes

`wf check` runs its steps one after another, and `cargo test --workspace` builds before it runs. Clippy before it only type-checks, so the test step always does the code generation itself.

| Part | Seconds | Note |
| --- | --- | --- |
| Cold build of every test binary (a new worktree) | 105 wall, 486 CPU | 814 units, 31 test binaries. The slowest: gtk 23, `freeorbit-testdata` test lib 17, `freeorbit-uplink` 16 twice (lib and test lib), tauri-utils 15 and 10, gio 13, rmcp 13, `freeorbit-desktop` 12. |
| Rebuild after a one-file change | 4 to 7 | Uplink backend 4.2, core 6.6, plugin-api 7.1. |
| Run, warm, before the fixes below | 47 | `freeorbit-testdata --lib` alone is 35 of it. |
| Run, warm, after the fixes | 31 | Two runs, 30.9 and 30.9. 795 passed, none failed. |

So the 147 s is a cold build plus the run: about 105 + 45. Each worktree has its own `target/`, so the first check in a new worktree pays the whole build. A second check in the same worktree is about 35 s now.

## The slowest tests

Each binary was run on its own with libtest's `--report-time` (`RUSTC_BOOTSTRAP=1`, `-Z unstable-options --format json`), from its package folder, under a 600 s timeout. Nothing hung. Seconds, before and after the two fixes:

| Test | Binary | Before | After |
| --- | --- | --- | --- |
| `u::prepared::tests::every_38e_state_builds_and_opens_on_its_fixed_today` | testdata lib | 21.5 | 6.6 |
| `u::plugin_tests::copy::a_dropped_connection_fails_the_folders_and_a_retry_finishes_without_duplicates` | testdata lib | 12.7 | 2.9 |
| `u::plugin_tests::gmail_imap::the_copy_reads_gmail_and_writes_the_new_mailbox` | testdata lib | 8.7 | 8.8 |
| `d::shared::tests::the_large_mix_opens_with_its_counts` | testdata lib | 8.6 | 9.2 |
| `u::assess::tests::every_state_leaves_its_archive_as_written` | testdata lib | 6.5 | 7.2 |
| `e2e_files::tests::uplink_writes_its_fixtures_and_the_quick_profiles` | testdata lib | 6.2 | 6.0 |
| `u::assess::tests::large_comes_in_three_parts_and_any_part_finds_the_others` | testdata lib | 5.5 | 5.4 |
| `u::discover::tests::every_state_leaves_its_archive_as_written` | testdata lib | 4.1 | 4.4 |
| `u::assess::tests::the_assess_states_hold_what_they_say_and_leave_the_archive_alone` | testdata lib | 3.9 | 3.7 |
| `u::retire::tests::the_watch_and_retire_states_hold_what_they_say` | testdata lib | 3.6 | 1.3 |
| `u::forwarding::tests::the_forward_states_hold_the_users_marks_and_send_or_read_nothing` | testdata lib | 3.1 | 0.7 |
| `the_panel_shows_the_instructions_and_says_where_text_goes` | core `chat` | 3.1 | 3.1 |
| `u::plugin_tests::finish::forwarded_mail_proposes_only_new_services_and_nothing_is_added_until_accepted` | testdata lib | 3.0 | 3.0 |
| `u::notify::tests::twelve_two_failed_sends_ten_and_retries_only_c2_and_c4` | testdata lib | 2.9 | 1.5 |
| `u::plugin_tests::tell::smtp_sends_one_each_and_a_retry_sends_only_the_failed` | testdata lib | 2.9 | 2.8 |
| `u::discover::tests::the_discover_states_hold_what_they_say` | testdata lib | 2.8 | 3.2 |
| `u::plugin_tests::copy::a_paused_copy_resumes_where_it_stopped` | testdata lib | 2.5 | 2.5 |
| `u::plugin_tests::copy::a_new_archive_forgets_the_copy_but_keeps_the_sign_in` | testdata lib | 2.3 | 2.3 |
| `a_backup_can_hold_nothing_outside_the_data` | core `data_folder` | 2.2 | 2.2 |
| `e2e_files::tests::downlink_writes_its_fixtures_and_each_profile_as_json` | testdata lib | 2.1 | 1.9 |

`u::` is `uplink::`, `d::` is `downlink::`. 39 tests take over a second, 137 s of the 189 s summed test time.

By binary, the run's wall seconds before and after: `freeorbit-testdata` lib (302 tests) 35.0 → 18.6, core `chat` (30) 3.2, core `data_folder` (21) 2.2, core `model_download` (9) 1.5, `freeorbit-uplink` lib (157) 1.3, core lib (25) 0.6. The other 25 binaries take under 0.2 s each.

Inside the testdata lib, summed test time by module after the fixes: `uplink::plugin_tests` 38.8 s over 91 tests, `uplink::assess` 17.8 over 12, `downlink::shared` 10.2 over 8, `uplink::discover` 8.0 over 9, `e2e_files` 7.9 over 3, `uplink::prepared` 6.6 over 1. The 118 s summed over 8 test threads is 15 s, so the binary's 18.6 s is now set by its total work more than by one long test.

## Why the slow ones are slow

Comparing `time`'s real and user seconds for a test alone sorts them into two kinds.

- **Waiting on loopback, fixed.** The all-states test took 21.3 s on 4.2 s of CPU, and the dropped-connection test 12.6 s on 0.18 s. Their threads sat in `epoll_wait` and socket reads. The in-process mailbox stand-in writes each IMAP reply line as its own write, and `DropProxy` forwards each read as its own write, on sockets without `TCP_NODELAY`. Nagle's algorithm then holds each small write until the client's delayed ACK, about 40 ms. The plugin's own IMAP socket already had the setting since 2026-10-30, and this is the same issue on the test side. The retire, forwarding, and notify state tests got faster by the same fix.
- **Waiting on GreenMail, open.** 26 tests in `plugin_tests` (`copy`, `gmail_imap`, `tell`, `finish`) still use the Podman GreenMail container when Podman is installed, as it is here: 34.6 s of summed test time. The Gmail copy test spends 7.2 s of its 9.6 s in the copy job on 0.2 s of CPU, so GreenMail answers slowly. The client side already sets `TCP_NODELAY`, so the delay is probably GreenMail's own (its JVM, or Nagle on its side), which the tests cannot set. The container starts in about 1 s once the image is pulled.
- **Computing in a debug build.** The large mix, the assess states, the e2e files, and the large archive in three parts each use about as much CPU as wall time. They write and read generated archives and datasets in unoptimized code.
- **A connect timeout.** The core chat panel test sets the model address to `http://192.168.1.20:11434` and asks for the panel, which waits about 3 s for a LAN address that does not answer. It uses no CPU, and it reaches past loopback.
- **Not a cause here.** fsync: `/tmp` is tmpfs, and moving the temp folders to `/dev/shm` changed nothing. Sleeps in the code: the polling loops sleep 10 to 50 ms and were not on the slow paths. The 4.5 GB and 64 MiB cases are `#[ignore]` and do not run. Serial locks: no test takes one.

## Flaky tests

None failed in six full runs here. Two likely causes of the one-off failures seen on 2026-11-14:

- **A second run kills the first run's GreenMail.** `greenmail::shared()` removes every `dlph-greenmail-test-*` container before it starts its own. When two worktrees run `cargo test` at the same time, the later one removes the earlier one's container, and its GreenMail tests fail. This fits a one-off `freeorbit-testdata --lib` failure while another session was testing. The fix is to remove only containers whose run has ended, for example by putting the process id in a label and checking that it is gone.
- **Timing asserts under a cold build.** Some core tests assert that a reply came within a bound or sleep a fixed 400 ms for a background thread. A cold build loads all 8 cores, which can stretch them. Not reproduced.

## Approaches

Savings are for a warm run unless the row says cold. The two marked Done are in this change.

| Approach | Saving | Cost | Risk |
| --- | --- | --- | --- |
| **Done.** `TCP_NODELAY` on the mailbox stand-in's and `DropProxy`'s sockets | 16 s a run (47 → 31) | Two lines | None: test code only |
| Move the 26 GreenMail tests to the in-process stand-in, which already takes CREATE and APPEND with faults | About 10 s a run, and no Podman | Medium: port four test files; the `testdata/round2-cuts` session works there | Low; the stand-in is not GreenMail, so keep one GreenMail smoke test in the full check |
| A test address for the chat panel that fails at once, such as a closed loopback port behind a test host name | 3 s off the core tests | Small | Low |
| Fast first (CS-TEST): `pnpm check` runs the tests of the crates a change touches, the full check runs all | Per-change check gets Rust tests at all; today `rust tests` is `slow` and skipped | A step with `paths` per crate | `cargo test -p` builds a different feature set than `--workspace` (it rebuilt `thiserror` and others here), so it costs a second set of build files. Use `cargo test --workspace <filter>` or one `paths` step that runs the whole binary set |
| Share one build folder across worktrees: `build.target-dir` in `~/.cargo/config.toml`, or `CARGO_TARGET_DIR` | Cold build 105 → 4 to 7 s in a new worktree | One line, per machine | Two sessions building at once wait on cargo's lock, and switching branches rebuilds what differs. Worktrees on far-apart branches rebuild often |
| sccache, local disk cache | Cold build of dependencies near zero in a new worktree; the workspace crates still build (an estimate: about 40 s, not measured) | Install: `sudo pacman -S sccache`, then `RUSTC_WRAPPER=sccache` | Low. Needs incremental builds off for the workspace crates to cache, which slows rebuilds |
| mold as linker | A few seconds per rebuild over 31 test binaries; not measured | Install: `sudo pacman -S mold`, and a `.cargo/config.toml` linker line | Low on Linux; release builds keep the default linker |
| Fewer test binaries: core's 10 and the catalog's 8 integration test files as one binary each | Less linking on every rebuild, about 1 s each; not measured | Small, moves files | Low; the catalog tool is to be removed (D-GM-064) |
| Dependencies at `opt-level = 1` in the dev profile | Run 31 → 23 s (testdata 18.6 → 14.7, `data_folder` 2.2 → 0.2) | One profile line | Cold build 105 → 189 s, and every dev build of the app pays it. Not worth it while most checks start cold. `opt-level` for a few hot crates, such as age's scrypt, could keep most of the gain; not measured |
| nextest, a process per test and test groups | Wall time near the longest test; retries show flakes | Install: `cargo install cargo-nextest --locked` | Medium: a process per test re-starts GreenMail per test unless it is in a group, and `OnceLock`-shared fixtures stop being shared |
| Share built scenarios between tests | Some of the 18 s in the state tests | Medium | Medium: a test that changes a shared state breaks others |
| Heavy cases behind a feature or `#[ignore]` for the full check only | Up to 20 s per change | Small per test | The full check must then run them, or they rot |

## Recommended plan

1. Land the `TCP_NODELAY` fix (this change): 47 → 31 s warm.
2. Share one build folder across worktrees on this machine, for the cold build that is two thirds of the 147 s. It needs no install. If parallel sessions wait on its lock too often, sccache next.
3. Move the GreenMail tests to the in-process stand-in once `testdata/round2-cuts` lands, keeping one GreenMail smoke test, and fix `shared()` removing another run's container.
4. Give the chat panel test an address that fails at once.
5. Then, for the per-change check, add fast first: the touched crates' tests with each change, the whole suite in the full check.

After 1 to 4, a check in a worktree that has built before should run the Rust tests in about 25 s, and a new worktree should not pay the 105 s build.
