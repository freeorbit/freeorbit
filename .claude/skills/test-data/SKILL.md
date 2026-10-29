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

When the rules file already exists and stories changed, run the same mode with the changed story IDs. The designer returns a delta of new or tightened lines, or `Need: none`. A `Need: none` result does not touch the file. Ask Ken which of the new lines to accept, then add those to the rules file. Do not add a line he has not accepted.

```text
Plugin id: degoogle-gmail
Mode: rules
Changed stories: GM-14, GM-16
```

## 2. Write or refresh the spec

Run the subagent in spec mode. Do not paste code, architecture, rules, or the current spec into its prompt. It reads the rules file itself, and on a refresh it reads the spec sections that cover the named stories. Name only the plugin id, the mode, and, for a refresh, the story IDs that changed.

```text
Plugin id: degoogle-gmail
Mode: spec
Changed stories: GM-14, GM-16
```

The agent is read-only and returns markdown.

A first draft, when no spec exists, is the whole file. Save it as `docs/plugins/<plugin-id>/test-data.md`.

A refresh is a delta. Apply it onto the existing spec. Do not replace a dataset, a mailbox, or a section with a rewritten one. Add or edit only the lines the delta names.

- `Need: none`. Stop. Do not change the spec, its `Updated` line, or the stamp.
- `Need: rules` or `both`. Leave the proposed rules in the spec until Ken accepts them, then move the accepted ones into `test-data-rules.md` and delete them from the spec.
- `Need: spec` or `both`. Apply the spec edits. Set `Updated: YYYY-MM-DD` to the day the spec changed. Then follow "When the spec or the format changes" in `docs/process/test-data.md`.

## 3. Check the spec and rules are blind

Send it back, or fix the line, when any of these is true, in either file:

- It names a table, a column, a function, a crate, a file under `plugins/` or `crates/`, or a library.
- A person has a real domain or a real name.
- A story the plugin builds has no dataset, or the AI-off path is missing.
- A dataset has no seed or no counts.
- The spec breaks a rule in `test-data-rules.md`.

Then ask Ken to review the spec, as for a story file. Ask him which lines in its "Proposed rules" section to accept. Move the accepted ones into `test-data-rules.md`, and delete them from the spec. A refresh that returned `Need: none` has nothing to review. Update the status table in `docs/process/approach.md`.

## 4. Build the data for the current chunk

The generator is the `dealphabet-testdata` crate in `tools/testdata/`.

- **Scenario** (a journey point to start the app from): add it in `src/<plugin-id>/scenarios.rs` and include that plugin's list from `src/scenarios.rs`. A shell state, with no plugin, goes in `src/scenarios.rs` itself. Hyphens in the plugin id are underscores in the folder name. Build it with core and plugin calls, from a generated archive when the point needs one, never raw SQL. Add a test that opens it.
- **Generated dataset**: add a module under `src/<plugin-id>/` that writes the format from a `Rng` seed, or the spec's enumerated mailbox. The same seed gives the same bytes. Test that two runs match. The test lives in this crate.
- **Fixture**: code in this crate writes it. Run `cargo run -p dealphabet-testdata -- fixtures <plugin-id> --out tools/testdata/fixtures/<plugin-id>` and commit the result. One line in that folder's `README.md` says what is wrong with it and which story it covers.

Plugin tests open those fixture files. They do not assemble their own mail. Data for a later chunk waits for that chunk.

When the spec or the archive format changes, follow "When the spec or the format changes" in `docs/process/test-data.md`. Set the spec's `Updated:` line if the spec changed. Then update this crate, set that plugin's spec date, generator date, and spec fingerprint, regenerate the fixtures, and point the tests at the new output. The stamp test fails until the dates and the fingerprint match.

## 5. Use it

```bash
cargo run -p dealphabet-testdata -- list
node .claude/skills/app-testing/scripts/app.mjs start --fresh --scenario gmail-fresh
```

`--scenario` needs `--fresh`. Follow the `app-testing` skill for the rest.

## Do not

- Do not let the designer agent read code or architecture.
- Do not pass plugin rules in the designer's prompt. They live in `test-data-rules.md`.
- Do not have a model write data files. Code writes them from a seed.
- Do not commit generated datasets. Only the generator and the fixtures it writes.
- Do not put a mailbox, contact file, or calendar in a plugin test. Use a fixture or a test in this crate.
- Do not read Ken's real data folder or real export. The shape check is a script Ken runs himself.
