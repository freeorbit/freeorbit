---
name: test-data
description: >-
  Designs and builds synthetic test data for Dealphabet plugins, so
  development never uses real personal data. Runs the blind
  test-data-designer agent to draft a plugin's test-data-rules.md and write
  its test-data.md, reviews both for blindness, merges accepted proposed rules, and keeps the seeded generator, fixtures, and scenarios in
  tools/testdata in step. Use when a plugin reaches Step 3, when a chunk needs
  data or a journey state to test from, when stories change, or when the user
  mentions test data, fixtures, synthetic data, or scenarios.
---

# Test data

The process is in `docs/process/test-data.md`. Read it first.

## 1. Draft the rules, once per plugin

If `docs/plugins/<plugin-id>/test-data-rules.md` does not exist, run the `test-data-designer` subagent in rules mode:

```text
Plugin id: degoogle-gmail
Mode: rules
```

Save the result as `docs/plugins/<plugin-id>/test-data-rules.md` and ask Ken to review it. The rules are drafted, never written from scratch by hand. Do not add rules to it yourself from what you know of the code: you are not blind.

## 2. Write or refresh the spec

Run the subagent in spec mode. Do not paste code, architecture, rules, or the current spec into its prompt. It reads the rules file itself. Name only the plugin id, the mode, and, for a refresh, the story IDs that changed.

```text
Plugin id: degoogle-gmail
Mode: spec
Changed stories: all
```

The agent is read-only and returns markdown. Save it as `docs/plugins/<plugin-id>/test-data.md`. For a refresh, merge only the sections for the changed stories.

## 3. Check the spec and rules are blind

Send it back, or fix the line, when any of these is true, in either file:

- It names a table, a column, a function, a crate, a file under `plugins/` or `crates/`, or a library.
- A person has a real domain or a real name.
- A story the plugin builds has no dataset, or the AI-off path is missing.
- A dataset has no seed or no counts.
- The spec breaks a rule in `test-data-rules.md`.

Then ask Ken to review the spec, as for a story file. Ask him which lines in its "Proposed rules" section to accept. Move the accepted ones into `test-data-rules.md`, and delete the section from the spec. Update the status table in `docs/process/approach.md`.

## 4. Build the data for the current chunk

The generator is the `dealphabet-testdata` crate in `tools/testdata/`.

- **Scenario** (a journey point to start the app from): add a function in `src/scenarios.rs` and a row in `SCENARIOS`. Build it with core and plugin calls, never raw SQL. Add a test that opens it.
- **Generated dataset**: add a module that writes the format from a `Rng` seed. The same seed gives the same bytes. Test that two runs match.
- **Fixture**: a small hand-written file in `tools/testdata/fixtures/<plugin-id>/`, with one line in that folder's `README.md` saying what is wrong with it and which story it covers.

Data for a later chunk waits for that chunk.

## 5. Use it

```bash
cargo run -p dealphabet-testdata -- list
node .cursor/skills/app-testing/scripts/app.mjs start --fresh --scenario gmail-fresh
```

`--scenario` needs `--fresh`. Follow the `app-testing` skill for the rest.

## Do not

- Do not let the designer agent read code or architecture.
- Do not pass plugin rules in the designer's prompt. They live in `test-data-rules.md`.
- Do not have a model write data files. Code writes them from a seed.
- Do not commit generated datasets. Only the generator and the fixtures.
- Do not read Ken's real data folder or real export. The shape check is a script Ken runs himself.
