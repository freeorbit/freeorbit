# Test speed: a plan for 37h to 37j, and 37l

How the three test-speed chunks fit together and how each would be built, from measurements on 2026-11-17 on main at `36660f51`. It follows [rust-test-speed.md](rust-test-speed.md) (2026-11-14) and [test-growth.md](test-growth.md). Ken's choices are under [Decided](#decided).

## Where the time goes now

A full `cargo test --workspace` run takes about 80 s on a warm build: about 67 s running tests and the rest building and linking.

| Test binary | Tests | Wall time |
| --- | --- | --- |
| `freeorbit-testdata` | 320 | 58.4 s |
| core's `data_folder` | 25 | 2.2 s |
| `freeorbit-uplink` | 189 | 2.0 s |
| The other 30 binaries | 369 | 4.0 s together |

So the test-data binary is almost all of it, and the question is what inside it is slow.

## What inside the test-data binary is slow

Each test's own time comes from libtest's `--report-time`, as in the earlier note.

- **The stand-in Claude's delay.** It sleeps 1.5 s on every guide reply, so a screen can catch a run in flight (gm-guides-run).
  - The Guides scenarios run up to 30 services each, 3 at a time, so a scenario sleeps 15 s or more.
  - With the delay at 0, the 12 Guides tests took 0.46 s instead of 38 s, and the whole binary 36 s instead of 58 s.
- **Scenario builds repeated.** One run builds 489 scenarios, of which 184 are different.
  - 243 CPU seconds go into building, and 128 of them rebuild a scenario that was already built in the same run.
  - The AI-off walk builds every state once; other tests then build many of the same states again.
- **Two heavy scenarios.** They set the floor for the binary's wall time.
  - `downlink-large-mix` builds 1,200 requests and takes 27 s; it is built twice.
  - `gmail-move-copy-paused` copies half of the `large` archive over the IMAP stand-in and takes 23 s, built once, by the AI-off walk.
- **Not slow: compiling.** A one-file change to the test-data crate rebuilds in under 2 s, and an Uplink plugin change rebuilds the workspace's tests in under 5 s.

## A gap found on the way

`rust tests (changed)` runs only the packages whose own folders changed. A change to `plugins/uplink` runs the plugin's 189 unit tests, but not the test-data scenarios that drive Uplink. Those run only in the full check. A Guides change can pass the per-change check and fail the full one.

## The plan, chunk by chunk

| Chunk | As written | What I propose | Expected effect |
| --- | --- | --- | --- |
| 37h | Timings, and stand-in delays off in tests | As written | Test-data binary about 58 → 36 s; a full run about 80 → 60 s |
| 37i | Built scenarios cached | A cache for one run, and the two heavy scenarios made lighter | Test-data binary about 36 → 20 to 25 s, measured after 37h |
| 37j | Test data split into one crate per plugin | As written, with the per-change check running each changed package's dependents | A plugin change runs its own scenario tests, about 10 to 20 s, and each plugin owns its test data |

Done in that order, each chunk's numbers come from the one before it.

### 37h: timings, and stand-in delays off in tests

1. **The delay only where a screen needs it.**
   - Who asks decides, not where the stand-in runs: one stand-in can be the systemd service and still answer a test that finds it running.
   - The app's `test-env.json` names `http://127.0.0.1:11435/paced`, where each guide reply sleeps 1.5 s, so `gm-guides-run` still catches a run in flight.
   - Tests set the root address in their own environment and get replies at once.
   - The other sleeps were checked: the slow IMAP pass-through serves only the live screens, and the 50 ms waits are polling loops off the slow paths.
2. **A timing step.** A small script, `tools/check/test-times.mjs`, runs each test binary with libtest's JSON report and per-test times.
   - It writes every test's time to `.cache/test-times.json` and prints the slowest ten.
   - It needs `RUSTC_BOOTSTRAP=1` for that run only, as the earlier note did, because per-test times are an unstable libtest option.
   - It runs on its own (`pnpm test:times`), not in every check, so the check stays as it is.
3. **A budget, as a warning.** A scenario test over 5 s is named in the step's output; nothing fails.

**Result, 2026-11-17.** The test-data binary took 35.6 s, down from 58.4 s. A full warm `cargo test --workspace` took 46 s, down from 80 s. `pnpm test:times` ran 904 tests, one binary at a time, in 47.9 s, and named 13 tests over 5 s. The slowest three were `downlink-large-mix` at 33 s, the AI-off walk at 31.6 s, and the Downlink e2e at 20.6 s, which is what 37i takes on.

Risk is low: test code and one new script. What would show it is not worth keeping: the slowest ten stop changing, and nobody reads them.

### 37i: scenarios built once a run, and the heavy two made lighter

1. **A cache for one test run.** `scenarios::build(name)` builds a scenario the first time it is asked for in the run, keeps its data folder, and gives each test its own copy.
   - Copy on use: a test that changes its state changes only its copy.
   - The cache lives in memory for that run only. No disk cache across runs, so nothing stale can be read.
2. **What a copy must carry.** Today three things live outside the data folder.
   - **Sign-ins.** Tests keep them in memory (`MemorySecrets`), so a copied folder would lose them. A cached build uses the file the app already reads (`test-secrets.json`), which copies with the folder.
   - **The day.** Since 37g it is on the Core, not the folder. The cache records the scenario's day with its folder and sets it on the copy's Core.
   - **Open database files.** The building Core is closed before its folder is copied.
3. **The heavy two.**
   - **`downlink-large-mix`:** built once through the cache, not twice. Its 27 s may also come down: it writes 1,200 requests, and why it takes that long is not measured yet.
   - **`gmail-move-copy-paused`:** the AI-off walk is its only builder, and that walk checks only AI settings. The walk could take the settings from the scenario's own declaration for states marked slow to build, or the state could pause after a fixed count on the `small` archive instead of half of `large`. This is a test-data change, so it goes to the test-data designer and to Ken.

Risk is medium. A scenario whose state lives anywhere else is copied wrong, so every scenario is checked once: its cached copy must match a fresh build. That check is the first test the chunk writes.

**As built, 2026-11-17.**

- **The check runs on every build, at no extra build.** A probe copy is compared with the building Core before it closes: settings, plugins, jobs, day, and every table's row count. A copy that differs, or that still names the built folder, is built fresh for each test, and says so on stderr. Two of 156 states fall back, both with a job left running.
- **Paths are rewritten.** Most Uplink states keep absolute paths into their own folder, such as the Takeout archive's. A copy rewrites them in every text value of its databases and in its UTF-8 files.
- **Downlink's state descriptions** for its fixtures and e2e files use the cache in tests too, so `downlink-large-mix` is built once a run.
- **The AI-off walk** takes the next state as each thread frees up.
- **`gmail-move-copy-paused`** starts from DS-GM-32 `small`, by Ken's choice over the designer's new `halves` profile and `hold-at` fault; R-GM-237 keeps `large` for rows about size, parts, or time.

**Result.** The test-data binary takes 24.7 s, down from 35.6 s; a full warm `cargo test --workspace` takes 33 s, down from 46 s. The floor is now `downlink-large-mix`, at 14 s on its own: about 7.6 s of that is Downlink's `save_own` reading the whole company list on each add, which is product code, left for its own chunk.

### 37j: one test-data crate per plugin

For the long run each plugin owns and runs its own scenario tests, as a third-party plugin will have to. Ken chose to do the split now rather than later.

1. **The crates.** The per-plugin modules already use only shared parts, so they move as they are.

   | Crate | Holds | Depends on |
   | --- | --- | --- |
   | `freeorbit-testdata-base` | `Rng`, the stand-ins, GreenMail, `open`, the `Scenario` and `TestDataPlugin` types, and building a scenario from a list | core, plugin-api, both plugins |
   | `freeorbit-testdata-uplink` | today's `src/uplink`: Uplink's scenarios, generators, and their tests | base |
   | `freeorbit-testdata-downlink` | today's `src/downlink` | base |
   | `freeorbit-testdata` | the CLI, the app's own states, the registry of every plugin's scenarios, and the tests that cross plugins (the AI-off walk, the e2e files, the stamp) | the three above |

2. **The registry.** `TestDataPlugin` is already how the tool lists a plugin's scenarios, profiles, and today. Each plugin crate exports its one `TestDataPlugin`, and the top crate lists them. A plugin's tests look scenarios up in its own list, through base's `build_from(list, name)`.
3. **The per-change check.** `rust tests (changed)` adds each changed package's dependents in the workspace, from `cargo metadata`.
   - A change under `plugins/uplink` runs the plugin's tests, `freeorbit-testdata-uplink`, and the top crate.
   - A change to `core` runs everything, as it should.
   - This also closes the gap above.
4. **Paths that move.** 21 `include_str!` and manifest-folder paths in the plugin modules, the fixtures folder each plugin writes, and 6 docs that name `tools/testdata/src/...`.
5. **No behaviour change.** Every test name and count is the same before and after, checked by listing the tests both times.

Risk is medium: a large move, but mechanical, and the test list shows anything lost.

**As built, 2026-11-17 (D-APP-075).**

- **Where.** Each plugin's crate is at `plugins/<id>/tools/testdata`, beside its catalog or companies tool, with its `fixtures/` and `model.toml`. The base is `tools/testdata-base`, and the tool stays `tools/testdata`.
- **The registry.** The stand-in model and GreenMail serve the plugins registered in the process. The tool registers every plugin when it starts; a plugin's tests register their own through `testkit`.
- **The cache across crates.** Downlink's state descriptions use the cache in its own tests, and in the tool's through the `scenario-cache` feature its dev dependency turns on.
- **The test list.** 906 tests before and after, as on main at `46fb5e2f`; the only names that differ from the 37h timing list are the ones 37h, 37i, and 37k added or renamed.
- **The per-change check.** It runs each changed package's dependents. The base opens both plugins, as the app does, so a change to either plugin runs both plugins' test data, the tool's tests, and the catalog tool's.

**Result.** A warm full `cargo test --workspace` takes about 39 s, up from 33 s, since the test binaries run one after another and each crate builds its own scenarios: Uplink's 62 CPU-s, the tool's 24, Downlink's 19. Running the binaries side by side, as `test-times.mjs` already lists them, would bring the run near the slowest binary; that is a step for its own chunk.

### 37l: test binaries side by side

After 37j, a warm full `cargo test --workspace` took 46 s, because cargo runs test binaries one after another. `pnpm test:times` gave 45.3 s of binaries, of which the three test-data binaries took 35.5 s (top crate 13.5 s, Uplink 12.5 s, Downlink 9.5 s), and every other binary 2.5 s or less.

1. **The riskiest assumption, tried first.** The three test-data binaries run at once, unchanged, took 23 s, and `app-model-partial` failed: "The file was bigger than expected".
   - A test binary served the stand-in on the fixed port `11435`, and a second binary found it answering and used it.
   - That stand-in served only the first binary's registered plugins' scripts, and a runner file built from the first binary's own executable, so sizes and answers differed. It also stopped when the first binary ended.
2. **Each test binary its own stand-in** (Ken's choice over one lane for the stand-in's users). In a test binary the stand-in binds a free port on first use; `stand_in::address()`, `tools()`, `paced_claude()`, `remote_address()`, `remote_tools()`, and `update_feed()` name it. Each request reads the scripts of the plugins registered so far, so registering late still works. The `freeorbit-testdata` tool keeps `11435` and its user unit, so the app and screens are unchanged. A side effect: tests no longer use a stand-in unit left running from an older build.
3. **A runner.** `tools/check/rust-tests.mjs` builds as before, runs up to 4 binaries at once, slowest first by the last `pnpm test:times`, and prints each binary's output whole when it ends. The full check's `rust tests` step runs it, and `rust-changed.mjs` runs its binaries through it. No doc-test pass, as the workspace has none (Ken's choice).

**Result, 2026-11-17.** A warm full Rust step takes 22 to 24 s, down from 46 s (plain `cargo test --workspace` took 39 to 46 s in the same session); 3, 4, and 6 at once all took 21 to 22 s, so 4 stays the default. The three test-data binaries side by side take 19 to 20 s, with each test binary on 8 threads, so the floor is now CPU, not order. Every test passed in five full runs in a row.

## Decided

Ken's answers, 2026-11-17:

- **37h's timings:** libtest's JSON report with `RUSTC_BOOTSTRAP=1` for that run only; nothing to install.
- **37i's heavy state:** make `gmail-move-copy-paused` lighter, through the test-data designer.
- **37j's shape:** the crate split now, since it is the long-run shape.
- **The order:** 37h, then 37i, then 37j, measuring after each.
