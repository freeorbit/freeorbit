# Test data

How Freeorbit is developed and tested without anyone's real data. It applies to the app and to every plugin. The Gmail plugin is the first user: it reads a whole mailbox, so a real one must never be the test case.

## The idea

Test data has two authors who never share context.

- **The blind side decides what to test.** A data-design agent, [.claude/agents/test-data-designer.md](../../.claude/agents/test-data-designer.md), writes the spec.
  - It reads the plugin's `overview.md`, `user-stories.md`, `user-flows.md`, `test-data-rules.md`, and public format specs.
  - It never reads code or `architecture.md`, so the data does not copy the implementation's assumptions.
  - A first draft writes the plugin's `test-data.md`: personas, datasets, size profiles, and edge cases, each tied to story IDs.
  - A refresh reads the changed stories and the spec sections that already cover them. It returns only the lines to add or edit, or says the spec already covers the change.
- **The code side makes it.** A seeded Rust generator in `tools/testdata/` implements that spec, including the edge fixtures. The same seed gives the same bytes, so a failing test fails the same way every time. Development and tests use that output. They do not invent a second mailbox, contact file, or calendar beside it.

```mermaid
flowchart LR
  docs["Stories, flows, overview"] --> agent[BlindDataAgent]
  specs["Public format specs"] --> agent
  rules["docs/plugins/id/test-data-rules.md"] --> agent
  agent --> spec["docs/plugins/id/test-data.md"]
  spec -.->|"accepted proposed rules"| rules
  spec --> gen["tools/testdata generator, seeded"]
  gen --> fix["Fixtures the generator writes"]
  gen --> tests[cargo tests and the app]
  fix --> tests
  gen --> scen["Seeded app states"]
  scen --> appTesting["app-testing start --scenario"]
  shape["Shape-only report of a real export, run by Ken"] -.->|"checks layout only"| gen
```

An AI does not write the data files itself. Data written by a model cannot be reproduced, goes wrong at scale (an mbox with 20,000 messages), and costs a model call every run. The agent writes the spec. Code writes the data.

Blindness is kept by the agent's instructions, and checked at review: the spec cites only story IDs, flows, and public specs. A line that names a table, a function, or a file in `plugins/` sends the spec back.

## Plugin rules

Each plugin touches different personal data, so the generic guardrails below are not enough. A Photos plugin would need generated images with no faces. A password plugin would need secrets that cannot be mistaken for real ones.

Those rules live in `docs/plugins/<plugin-id>/test-data-rules.md`. They are not passed in the agent's prompt, because the agent running the skill has seen the code and could leak it.

The rules file is never written from scratch by hand:

1. The designer drafts it once, in rules mode, from the overview and stories. Ken reviews it.
2. When the designer writes or refreshes the spec, any rule it had to assume goes in the spec's "Proposed rules" section. At review, Ken accepts or drops each one. Accepted rules move into the rules file. There is no separate rules refresh.

Where a plugin rule is stricter or more specific than a generic one, the plugin rule wins.

## Kinds of data

| Kind | What it is | Where it lives | Committed |
| --- | --- | --- | --- |
| Fixture | A small archive the generator writes for a malformed or edge case the spec names, such as a cut-off zip, a path that leaves the archive, or an archive with no mail. | `tools/testdata/fixtures/<plugin-id>/`, rewritten by `cargo run -p freeorbit-testdata -- fixtures <plugin-id> --out <that folder>` | Yes. A generator change rewrites them in the same change. |
| Generated dataset | A profile or a named mailbox from the spec, such as `tiny` or the enumerated scan mailbox. | Written when a test or scenario builds it. `cargo run -p freeorbit-testdata -- generate <plugin-id> <profile>` writes one to a folder the caller picks. | No. Only the generator is. |
| Seeded app state (scenario) | A throwaway data folder set to a journey point, such as "Gmail installed, Prepare opened". Built through core and plugin calls, from a generated archive when the point needs one, never raw SQL. | Shell states in `tools/testdata/src/scenarios.rs`. A plugin's states in `tools/testdata/src/<plugin-id>/scenarios.rs`. | The code is |
| Fake service | A local server that stands in for a real one, such as IMAP and SMTP for the new mailbox. | Chosen in the chunk that first needs it | Its setup is |

## Guardrails

- **Reserved domains for people.** Every person, including the user, uses a reserved domain: `example.com`, `example.org`, `example.net`, or a `.test` or `.invalid` name (RFC 2606, RFC 6761). Service senders may use real public service domains, such as `netflix.com`, so sender-grouping rules can be tested. No real person's address, name, or message appears anywhere.
- **No real data folder.** Agents and tests use the throwaway folder. The app-testing skill already defaults to it. `--real` is only used when Ken asks.
- **No generated output in git.** Generated datasets go under `target/` or `/tmp`, which are ignored.
- **No real keychain entries.** Test runs use `MemorySecrets`, or a separate keychain service name. Which one the running app uses in a test run is decided when the first secret is stored (Gmail chunk 14).
- **Shape check of a real export.** Some formats, such as the Takeout folder layout, are not fully documented. Ken may run `cargo run -p freeorbit-testdata -- shape-check <plugin-id> <archive>` on his own export.
  - It prints folder paths, file names, counts, header names, charsets, encodings, and line endings. It never prints a header value.
  - Ken reads the output before sharing it. It corrects the generator's layout, and is never committed as data.

## Per plugin

1. **At Step 3**, run the blind agent for the plugin. How to run it is in the `design-test-data` skill, `.claude/skills/design-test-data/SKILL.md`.
   - First in rules mode for `test-data-rules.md`, then in spec mode for `docs/plugins/<plugin-id>/test-data.md`.
   - Ken reviews both like a story file, and accepts or drops the spec's proposed rules.
   - The same day, `covered` records every story's acceptance hash in `docs/plugins/<plugin-id>/test-data-coverage.toml`.

   A later story edit does not start the agent. It makes the story stale: its Acceptance block no longer has the hash the coverage file holds.

   - **When.** Stale stories are refreshed in one run, at the start of the chunk that builds them or the chunk before. A change to a story the current chunk builds is refreshed before the work that depends on it. Ken can ask for a refresh at any time.
   - **How.** The agent reads the spec sections those stories already cover and returns a delta. The main agent applies it and marks the stories covered.
   - **No change.** The spec, its `Updated` line, and the stamp stay as they are. Only the coverage file changes.
   - **Review.** The refresh is reviewed in the chunk-start question in [four-steps.md](four-steps.md#chunk-start), not in a separate round.
2. **In each chunk of Step 4**, teach `tools/testdata` the data that chunk needs, before or with the code. Then develop and test against what it writes:
   - a scenario for each new journey point, so app-testing can start there;
   - generator support for each dataset and profile the spec gives that chunk;
   - a fixture writer for each edge case the spec lists, and a fresh run of the fixtures command.
3. **When the spec or the rules change**, update the generator in the same change, regenerate the fixtures, and point the tests and the scenarios at that output. A test that still expects the old bytes is updated to the new output. It is not given a private copy of the old mail.

Each spec has one `Updated: YYYY-MM-DD` line, the day that spec last changed. The plugin's generator records three things: that date, the day the generator was brought in line with it, and a fingerprint of the spec file.

- **Stamp test.** It fails when the line, the recorded date, and the file disagree. Update the generator, set the three records, and regenerate the fixtures.
- **Format change.** A change to the archive layout or another data format does the same, even when the spec date did not move.
- **Fixture test.** It fails until the committed files match a fresh write.

The spec lists data by story. A story's data is due in the chunk that builds the story. Data for a later chunk can wait.

## What uses it

The app, a plugin test, and a scenario all read data the tool produced. A test does not assemble its own mail, contacts, calendar, or archive to stand in for a dataset. That second copy drifts from the spec, and a later spec change never reaches it.

`tools/testdata` depends on the plugin, so the plugin does not depend on the tool. A plugin test opens a fixture file the tool wrote. A test that must build a profile or a named mailbox lives in `tools/testdata`, which can call the plugin. The running app reaches the same bytes through a scenario.

A plugin test may keep a very small parser string inline: a few lines that exercise one parsing rule and stand for no dataset, or the few lines around a cap test's filler. A mailbox, a contact file, a calendar, or an archive goes through the tool, as a fixture or a test in `tools/testdata`.

## When the spec or the format changes

A refresh that says no change does not start this list.

1. If the spec changed, set its `Updated:` line to that day.
2. Update the generator so the profile, the named mailbox, or the fixture matches. A format change with no spec edit still starts here.
3. In the plugin's testdata module, set the spec date, the generator date, and the spec fingerprint. The generator date is the day of this change. The fingerprint is the one the stamp test prints when it fails.
4. Regenerate the committed fixtures.
5. Run the tests and the app from that output. Add a scenario when the chunk needs to open the app on that data.

The stamp test and the fixture test are the drift checks. Either one failing is the point to regenerate.

## Using it

```sh
cargo run -p freeorbit-testdata -- list
cargo run -p freeorbit-testdata -- scenario gmail-fresh --data /tmp/freeorbit-test/org.freeorbit.desktop
cargo run -p freeorbit-testdata -- generate uplink tiny --format zip --out /tmp/takeout-tiny.zip
cargo run -p freeorbit-testdata -- archive uplink /tmp/takeout-tiny.zip --data /tmp/freeorbit-test/org.freeorbit.desktop --read
cargo run -p freeorbit-testdata -- shape-check uplink /tmp/takeout-tiny.zip
node .claude/skills/app-testing/scripts/app.mjs start --fresh --scenario gmail-fresh
```

`scenario` refuses a folder that already holds an `app.sqlite`. A scenario always starts from an empty folder. Tests call the same scenario functions directly, with `MemorySecrets`.
