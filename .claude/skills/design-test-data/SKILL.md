---
name: design-test-data
description: >-
  Designs synthetic test data for Freeorbit plugins and builds the generator
  that writes it, so development never uses real personal data. Runs the blind
  test-data-designer agent to draft a plugin's test-data-rules.md and write
  its test-data.md, refreshes the spec at chunk start for stale stories,
  reviews both for blindness, merges accepted proposed rules, and keeps the
  seeded generator, fixtures, and scenarios in tools/testdata in step. Use
  when a plugin reaches Step 3, at the start of each build chunk, when a chunk
  needs data or a journey state to test from, or when the user mentions test
  data, fixtures, synthetic data, or scenarios.
---

# Design test data

The process is in `docs/workflow/test-data-process.md`. Read it first.

## 1. Draft the rules, once per plugin

If `docs/plugins/<plugin-id>/test-data-rules.md` does not exist, run the `test-data-designer` subagent in rules mode:

```text
Plugin id: uplink
Mode: rules
```

Save the result as `docs/plugins/<plugin-id>/test-data-rules.md` and ask Ken to review it. The rules are drafted, never written from scratch by hand. Do not add rules to it yourself from what you know of the code: you are not blind.

Rules mode runs only for this first draft. Later, a spec refresh returns any new rule under "Proposed rules", and Ken accepts or drops each one.

## When to refresh

A story edit does not start the designer. Each story's Acceptance block is hashed, and `docs/plugins/<plugin-id>/test-data-coverage.toml` keeps the hash the spec last covered. A story whose hash differs, or that has no entry, is stale. Spacing and a final period do not count. Any other wording change does. A flow-only change does not make a story stale.

```bash
cargo run -p freeorbit-testdata -- stale uplink                 # every stale story
cargo run -p freeorbit-testdata -- stale uplink --chunks 13,14  # only what those chunks build
cargo run -p freeorbit-testdata -- covered uplink GM-06,GM-24   # record them as covered
```

Refresh at these points, and only these:

- **Chunk start.** Run `stale --chunks <this>,<next>`, the chunk numbers from `docs/log/build-order.md`. If it lists stories, run one spec refresh for exactly those. Other stale stories wait for a later chunk start.
- **During a chunk**, when a story this chunk builds changes. Refresh before building the part that depends on it.
- **When Ken asks** ("refresh test data now"). Refresh every story `stale` lists.

After the delta is applied, or after `Need: none`, run `covered` for the same stories. Commit the coverage file with the spec.

Then see what each journey of the chunk can start from:

```bash
cargo run -p freeorbit-testdata -- journeys <plugin-id> --chunks <this>,<next>
```

It prints each journey's `Starts from:` states with the scenario that holds each, and each fixture's `Reach`. A state or a stored fixture with "no scenario" is built in this chunk, as a scenario in `tools/testdata` that names the state in its `states`, so the chunk's journeys can be walked end to end. "Not set" means the spec has no `Starts from:` line or `Reach` cell yet: ask the designer for them in the next refresh.

## 2. Write or refresh the spec

Run the subagent in spec mode. Do not paste code, architecture, rules, or the current spec into its prompt. It reads the rules file itself, and on a refresh it reads the spec sections that cover the named stories. Name only the plugin id, the mode, and, for a refresh, the stale story IDs.

```text
Plugin id: uplink
Mode: spec
Changed stories: GM-14, GM-16
```

The agent is read-only and returns markdown.

A first draft, when no spec exists, is the whole file. Save it as `docs/plugins/<plugin-id>/test-data.md`.

A refresh is a delta. Apply it onto the existing spec. Do not replace a dataset, a mailbox, or a section with a rewritten one. Add or edit only the lines the delta names.

- `Need: none`. Stop. Do not change the spec, its `Updated` line, or the stamp.
- `Need: rules` or `both`. Leave the proposed rules in the spec until Ken accepts them, then move the accepted ones into `test-data-rules.md` and delete them from the spec.
- `Need: spec` or `both`. Apply the spec edits. Set `Updated: YYYY-MM-DD` to the day the spec changed. Then follow "When the spec or the format changes" in `docs/workflow/test-data-process.md`.

## 3. Check the spec and rules are blind

Send it back, or fix the line, when any of these is true, in either file:

- It names a table, a column, a function, a crate, a file under `plugins/` or `crates/`, or a library.
- A person has a real domain or a real name.
- A story the plugin builds has no dataset, or the AI-off path is missing.
- A dataset has no seed or no counts.
- The spec breaks a rule in `test-data-rules.md`.

Then ask Ken to review. A first draft gets its own review, as for a story file. A refresh is reviewed in the chunk-start question in `docs/workflow/four-steps.md`, with any story and frame drift, so there is one ask per chunk: the spec edits in a line each, and each line in "Proposed rules" to accept or drop. Move the accepted ones into `test-data-rules.md`, and delete them from the spec. A refresh that returned `Need: none` has nothing to review. Update the plugin's row in the Areas table in `docs/log/build-order.md`, and add a line to the History in `docs/log/build-order/<plugin-id>.md`.

## 4. Build the data for the current chunk

The generator is the `freeorbit-testdata` crate in `tools/testdata/`.

- **Scenario** (a journey point to start the app from): add it in `src/<plugin-id>/scenarios.rs` and include that plugin's list from `src/scenarios.rs`. A shell state, with no plugin, goes in `src/scenarios.rs` itself. Hyphens in the plugin id are underscores in the folder name. Build it with core and plugin calls, from a generated archive when the point needs one, never raw SQL. Add a test that opens it.
- **Generated dataset**: add a module under `src/<plugin-id>/` that writes the format from a `Rng` seed, or the spec's enumerated mailbox. The same seed gives the same bytes. Test that two runs match. The test lives in this crate.
- **Fixture**: code in this crate writes it. Run `cargo run -p freeorbit-testdata -- fixtures <plugin-id> --out tools/testdata/fixtures/<plugin-id>` and commit the result. One line in that folder's `README.md` says what is wrong with it and which story it covers.

Plugin tests open those fixture files. They do not assemble their own mail. A very small parser string may stay inline, as `docs/app/project-structure.md` says. Data for a later chunk waits for that chunk.

When the spec or the archive format changes, follow "When the spec or the format changes" in `docs/workflow/test-data-process.md`.

## 5. Use it

```bash
cargo run -p freeorbit-testdata -- list
node .claude/skills/app-testing/scripts/app.mjs start --fresh --scenario gmail-fresh
```

`--scenario` needs `--fresh`. Follow the `app-testing` skill for the rest.

## Do not

- Do not let the designer agent read code or architecture.
- Do not pass plugin rules in the designer's prompt. They live in `test-data-rules.md`.
- Do not have a model write data files. Code writes them from a seed.
- Do not commit generated datasets. Only the generator and the fixtures it writes.
- Do not put a mailbox, contact file, calendar, or archive in a plugin test. Use a fixture or a test in this crate. A very small parser string is not a mailbox.
- Do not read Ken's real data folder or real export. The shape check is a script Ken runs himself.
