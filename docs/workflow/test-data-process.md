<!-- From the freeorbit-workflow kit's docs/workflow/test-data-process.md. Change this project's parts in place, between their wf:local lines; change the rest in the kit, then run wf docs sync. -->
# Test data

How the project's synthetic test data is designed, made, and kept in step with the stories. It applies to every area that uses it.

<!-- wf:local intro -->
Freeorbit is developed and tested without anyone's real data, in every area.

The Gmail plugin, now Uplink, is the first user: it reads a whole mailbox, so a real one must never be the test case. Freeorbit's areas are the app and each plugin, and an area's docs folder is `docs/app` or `docs/plugins/<plugin-id>`.
<!-- /wf:local intro -->

## The idea

Test data has two authors who never share context.

- **The stories say what to test.** A story's acceptance lines are its checks, each with an ID by its place, such as `GM-07.3`. A test or a scenario cites the line it proves.
- **The blind side designs the data.** A data-design agent, the kit's `test-data-designer`, writes the spec: what data a run needs to show those lines. It writes no checks.
  - It reads the area's `overview.md`, `user-stories.md`, `user-flows.md`, its test-data rules, and public format specs.
  - It never reads code or architecture, so the data does not copy the implementation's assumptions.
  - A story check reads changed stories and returns a few ranked questions, and at most two acceptance lines a story that it thinks the story forgot, for the story's owner. It is cheap, so it runs whenever stories change.
  - A first draft writes the area's `test-data/` folder: personas, datasets, rules, journey states, input classes, and edge cases, as tables tied to story IDs and rule IDs, one flow area per file or folder.
  - It covers the stories of this chunk and the next. A later chunk's flow areas are written when it starts, so no spec is refreshed for code not yet begun.
  - A refresh reads the changed stories, `core.md`, and only the area files those stories reach. It returns only the rows to add or edit, each naming its file, or says the spec already covers the change.
- **The code side makes it.** The project's seeded generator implements that spec, including the edge fixtures. The same seed gives the same bytes, so a failing test fails the same way every time. Development and tests use that output.

<!-- wf:local generator -->
Each plugin's test data is in `plugins/<plugin-id>/testdata/`: the seeded generator crate in `generator/`, its committed data in `fixtures/`, and the behaviour tests on that data in `scenario-tests/` (D-APP-184). Shared parts are in `testdata/`, and the tool in `tools/testdata-cli/` (D-APP-187). It runs through `npx wf testdata`, with the commands in `testdata.commands` in `.workflow/config.json`.

Its fixtures feed the cargo tests, and its seeded states start the app through `app-testing start --scenario`. A shape-only report of a real export, run by the data owner, checks the layout only.
<!-- /wf:local generator -->

```mermaid
flowchart LR
  docs["Stories, flows, overview"] --> agent[BlindDataAgent]
  specs["Public format specs"] --> agent
  core["test-data/core.md and formats.md"] --> agent
  agent --> areas["test-data/&lt;flow&gt;: rules, datasets, input classes, fixtures, states, as tables"]
  agent -.->|"story check: questions, proposed lines"| docs
  docs -->|"acceptance lines, cited by ID"| tests
  areas -.->|"accepted proposed rules"| areas
  areas --> gen["Seeded generator"]
  gen --> fix["Fixtures the generator writes"]
  gen --> tests[Tests and the app]
  fix --> tests
  gen --> scen["Seeded app states"]
```

## Budgets

The designer's volume is counted by the tool, not left to its judgement: a budget goes into its prompt, its return is held to caps, and a refresh that takes a story over its fixture cap does not close. The `design-test-data` skill has the three commands. An exception is the owner's, named in `testdata.limits.allow`.

An AI does not write the data files itself. Data written by a model cannot be reproduced, goes wrong at scale, and costs a model call every run. The agent writes the spec. Code writes the data.

Blindness is kept by the agent's instructions, and checked at review: the spec cites only story IDs, flows, and public specs. A line that names a table, a function, or a code file sends the spec back.

## Area rules

Each area touches different personal data, so the generic guardrails below are not enough. A photos area would need generated images with no faces. A password area would need secrets that cannot be mistaken for real ones.

Those rules live in the area's `test-data/` folder, each with an ID, a category from the kit's list or `testdata.categories`, and a Type.

- The owner accepts `product` rules one by one and `safety` rules as one list.
- The team accepts `craft` rules a category at a time.
- In a solo project that is one page, with the craft rules as one row.

The designer writes `craft` and `safety` rules. How the app behaves is the stories' to say, so it proposes that as an acceptance line.

They are not passed in the agent's prompt, because the agent running the skill has seen the code and could leak it.

Where the rules come from depends on the project's kind, as [project-kinds.md](project-kinds.md) says. A domain product's rules about its domain come from its sources and an outside owner, through Step 0, not from the designer.

## The folder

An area's test data is the `test-data/` folder in its docs folder, one flow area per file, so a story change touches only the files that cover it. The shape of each file, table, and category is in [test-data-formats.md](test-data-formats.md).

- **About a page a file.** A flow area that fits in about 100 lines is one file. One past it becomes a folder of files of up to about 100 lines: rules, data, states, gaps, and a topic file per part, with its input classes and edge cases. The index takes one row, for the folder's README.
- **Rules sit beside their data.** A rule about one flow area is in its rules table, and a rule two need is in `core.md`. Each row has an ID, a category, its stories, and the day the reviewer accepted it.
- **Risk decides depth.** Every story gets its datasets and states. Input classes and edge-case fixtures are only for what is high-risk: an acceptance line that ends `Risk: high (<why>)`, or a story whose own Risk line says high.
- **Risk is rationed.** Tag the line, not the story. `npx wf doc:check` warns when more than `testdata.limits.highShare` of an area's acceptance lines are high, since a tier most stories have says nothing.
- **The owner reviews what is theirs.** Product rules and safety rules, in plain words, with the area's `glossary.md`. The team reviews the craft rules. `npx wf testdata review <area>` builds each page.
- **Classes once.** The classes of an input, such as a pasted address or an imported file, are listed once, for the input, and tested once, where its rule lives.
- **Fixtures few.** Edge-case fixtures are only for what a flow alone can show: five for a high-risk story, two for each high-risk line, none for a low-risk story.
- **A story reaches the files that name it.** `npx wf testdata route <area> <ids>` lists them, from their `Covers` lines, rule tags, and other mentions. A refresh reads `core.md`, `formats.md`, and only those.
- **Areas follow the flows**, which change less than the stories. A story in two flows reaches two files. Dataset ids, fixtures, and states are unique across the folder, so one file can name another's.
- **An area stays reviewable.** The refresh that touches an area proposes the split or the merge that `npx wf doc:check` warns for:
  - a file past `testdata.limits.lines`, or a flow area past `testdata.limits.areaKB`;
  - a folder that would fit in one file (`folder`), or a file too small to stand alone (`small`), each with the `wf testdata merge` or `fold` command that does it;
  - fixtures past `testdata.limits.fixtures`.

  A file not yet split goes on `testdata.limits.loose` until it is.
- **Spec and code point at each other.** A test cites the acceptance line or the rule it proves, such as `// GM-07.3` ([ids.md](ids.md)). `npx wf testdata trace [area]` lists the spec rows no code names, and the tests that name no row and no story.
  - A row may wait for its chunk, and a test of plain code needs no row; each is judged, nothing fails.

<!-- wf:local folder-checks -->
- **The checks.** `cargo test -p freeorbit-testdata` fails when the index is out of date or a story has no `Covers` line. The generator stamp fingerprints the folder without its `## Rules` and `## Gaps`, so an accepted rule or a dispute row does not ask for a new generator.
<!-- /wf:local folder-checks -->

The rules are never written from scratch by hand:

1. The data designer drafts `core.md` and `formats.md` once, in rules mode, from the overview and stories, every rule Accepted `new`. The owner reviews the product and safety rules, and the team the craft rules, a category at a time; each rule answered Fine then gets that day in Accepted.
2. When the data designer writes or refreshes the spec, any rule it had to assume goes in the area's `## Proposed rules`. At review, the owner accepts or drops the safety ones, with any product rule from an older spec, and the team the craft ones. Accepted rows move into that file's rules table, or `core.md`.
3. The owner can drop a rule at any review, as not worth testing: the Drop verdict, applied with `npx wf testdata drop`. It needs no proposal, since the owner decides it.
   - It goes in the area's `## Dropped` table.
   - The code that cited it loses the citation, or the test when proving that row was all it did.
4. A change to an accepted rule is proposed too, with Accepted `edit` and the rule's own ID, and never made in place. Accepting it replaces the row and sets Accepted to that day, so the date always covers the words. A test that shows a rule is wrong gets a `dispute` row, as a check does.

Where an area rule is stricter or more specific than a generic one, the area rule wins.

## Kinds of data

Fixtures are small committed files for the edge cases the spec names. Generated datasets are the profiles and named sets the spec gives, written when a test or a scenario needs them and never committed. Seeded app states start the app at a journey point. Fake services stand in for real ones.

Input classes are not fixtures: a test reads their values from the spec's table, or restates the table as its own, and stores no file.

<!-- wf:local kinds -->
| Kind | What it is | Where it lives | Committed |
| --- | --- | --- | --- |
| Fixture | A small archive the generator writes for an edge case the spec names.<br>• Such as a cut-off zip, a path leaving the archive, or no mail | `plugins/<plugin-id>/testdata/fixtures/`, rewritten by `cargo run -p freeorbit-testdata -- fixtures <plugin-id> --out <that folder>` | Yes. A generator change rewrites them in the same change. |
| Generated dataset | A profile or a named mailbox from the spec, such as `tiny` or the enumerated scan mailbox. | Written when a test or scenario builds it. `cargo run -p freeorbit-testdata -- generate <plugin-id> <profile>` writes one to a folder the caller picks. | No. Only the generator is. |
| Seeded app state (scenario) | A throwaway data folder set to a journey point, such as "Gmail installed, Prepare opened".<br>• Built through core and plugin calls, never raw SQL<br>• From a generated archive when the point needs one | Shell states in `testdata/app/src/scenarios.rs`. A plugin's states in its generator, `plugins/<plugin-id>/testdata/generator/src/scenarios.rs`. | The code is |
| Fake service | A local server that stands in for a real one, such as IMAP and SMTP for the new mailbox. | Chosen in the chunk that first needs it | Its setup is |
<!-- /wf:local kinds -->

## Guardrails

- **Reserved domains for people.** Every person, including the user, uses a reserved domain: `example.com`, `example.org`, `example.net`, or a `.test` or `.invalid` name (RFC 2606, RFC 6761). Service senders may use real public service domains.
- **No real data folder.** Agents and tests use a throwaway data folder, never the user's, unless the owner asks.
- **No generated output in git.** Generated datasets go to ignored folders.

<!-- wf:local guardrails -->
- **No real keychain entries.** Test runs use `MemorySecrets`, or a separate keychain service name. Which one the running app uses in a test run is decided when the first secret is stored (Gmail chunk 14).
- **Shape check of a real export.** Some formats, such as the Takeout folder layout, are not fully documented. The owner may run `cargo run -p freeorbit-testdata -- shape-check <plugin-id> <archive>` on their own export.
  - It prints folder paths, file names, counts, header names, charsets, encodings, and line endings. It never prints a header value.
  - The owner reads the output before sharing it. It corrects the generator's layout, and is never committed as data.
<!-- /wf:local guardrails -->

## Per area

1. **When stories change**, at any step, the blind agent's story check returns its questions and proposed lines. The story's owner answers them, and tags each high-risk acceptance line.
2. **At Step 3**, run the blind agent for the area, as the `design-test-data` skill says: first in rules mode for `core.md` and `formats.md`, then in spec mode for the rest. The reviewer reviews both like a story file, and the same day `npx wf testdata covered` records every story's acceptance hash.
   - A later story edit does not start the agent. It makes the story stale: its acceptance no longer has the hash the coverage file holds.
   - **When.** Stale stories are refreshed in one run, at the start of the chunk that builds them or the chunk before. A change to a story the current chunk builds is refreshed before the work that depends on it. The reviewer can ask for a refresh at any time.
   - **How.** `route` names the area files those stories reach. The agent reads `core.md`, `formats.md`, and those files, and returns a delta. The main agent applies it and runs `refresh-close`.
   - **Review.** The refresh is reviewed in the chunk-start question in [four-steps.md](four-steps.md#chunk-start), not in a separate round: the owner sees only their rows and one line for the rest.
3. **In each chunk of Step 4**, teach the generator the data that chunk needs, before or with the code: a scenario for each new journey point, support for each dataset and profile the spec gives that chunk, and a writer for each edge fixture. Then develop and test against what it writes.
4. **When a test shows an acceptance line or a rule is wrong**, add a `dispute` row to the area's gaps table naming it, with what the test found and no code. Do not edit it to make a test pass. The next refresh answers it, and its owner reviews that edit like any other.
5. **When the spec or the rules change**, update the generator in the same change, regenerate the fixtures, and point the tests and the scenarios at that output. A test that still expects the old bytes is updated to the new output.

The spec lists data by story. A story's data is due in the chunk that builds the story. Data for a later chunk can wait.

<!-- wf:local drift -->
Each spec has one `Updated: YYYY-MM-DD` line, in its `README.md`, the day that spec last changed. The plugin's generator records three things: that date, the day the generator was brought in line with it, and a fingerprint of the spec folder without its `## Rules` and `## Gaps` sections.

- **Stamp test.** It fails when the line, the recorded date, and the folder disagree. Update the generator, set the three records, and regenerate the fixtures.
- **Format change.** A change to the archive layout or another data format does the same, even when the spec date did not move.
- **Fixture test.** It fails until the committed files match a fresh write.
<!-- /wf:local drift -->

## What uses it

The app, a test, and a scenario all read data the generator produced. A test does not assemble its own copy of a dataset. That second copy drifts from the spec, and a later spec change never reaches it.

<!-- wf:local uses -->
The plugin's test-data crate depends on the plugin, so the plugin does not depend on it. A plugin test opens a fixture file the crate wrote. A test that must build a profile or a named mailbox lives in the plugin's test-data crate, which can call the plugin. The running app reaches the same bytes through a scenario.

A plugin test may keep a very small parser string inline: a few lines that exercise one parsing rule and stand for no dataset, or the few lines around a cap test's filler. A mailbox, a contact file, a calendar, or an archive goes through the tool, as a fixture, or a test in the plugin's `testdata/`.
<!-- /wf:local uses -->

## When the spec or the format changes

A refresh that says no change does not start this list.

1. If the spec changed, set its `Updated:` line to that day.
2. Update the generator so the dataset or fixture matches. A format change with no spec edit still starts here.
3. Regenerate the committed fixtures. A project whose generator fingerprints the spec leaves out `## Rules` and `## Gaps`: an accepted rule or a gap or dispute row is a question for the next refresh, not a change the generator must follow.
4. Run the tests and the app from that output. Add a scenario when the chunk needs to open the app on that data.

<!-- wf:local change-steps -->
In Freeorbit, step 2 also sets, in the plugin's testdata module, the spec date, the generator date (the day of this change), and the spec fingerprint the stamp test prints when it fails.

The stamp test and the fixture test are the drift checks. Either one failing is the point to regenerate.
<!-- /wf:local change-steps -->

## Check rows from before v0.69.0

Until v0.69.0 the designer also wrote checks, `C-GM-41`, in tables beside the data. Those tables are still read, and a test that cites one still names it. Nothing gates, budgets, or reviews them, and none is added.

`npx wf testdata prune <area>` takes out the check rows no code cites, for stories already built. It is a dry run until `--write`, and never touches a rule, a fixture, or an input class.

<!-- wf:local building -->
## Building it in the test-data crates

Each plugin's generator is its crate, `freeorbit-testdata-<plugin-id>`, in `plugins/<plugin-id>/testdata/generator/`. The shared parts are in `testdata/base/` and `testdata/app/`, and the tool, `freeorbit-testdata`, in `tools/testdata-cli/`. The `design-test-data` skill's last step builds what the current chunk needs here.

- **Scenario** (a journey point to start the app from): add it in the plugin crate's `src/scenarios.rs`, or its flow's `states.rs`, which the tool lists through `test_data_plugins()`. Add a test that opens it, through the crate's `testkit::build`.
  - A shell state, with no plugin, goes in `testdata/app/src/scenarios.rs`. An app state on both plugins' data goes in `testdata/app/src/app/`.
  - Build it with core and plugin calls, from a generated archive when the point needs one, never raw SQL.
- **Generated dataset**: add a module in the plugin's crate that writes the format from a `Rng` seed, or the spec's enumerated mailbox. The same seed gives the same bytes. Test that two runs match. The test lives in that crate, since it tests the generator.
- **Fixture**: code in the plugin's generator crate writes it, into `plugins/<plugin-id>/testdata/fixtures/`, through the `make-test-files` script: `.claude/skills/make-test-files/scripts/generate.sh <plugin-id> none all`. Commit the result.
  - One line in that folder's `README.md` says what is wrong with it and which story it covers.
- **Plugin tests** open those fixture files. A test of the plugin's behaviour on a scenario goes in `plugins/<plugin-id>/testdata/scenario-tests/`. A test of the generator itself, such as same seed same bytes, stays in the generator crate. They do not assemble their own mail. A very small parser string may stay inline, as `docs/app/project-structure.md` says.
- **Try it**: `cargo run -p freeorbit-testdata -- list`, then `pnpm -s app start --fresh --scenario gmail-fresh` (`--scenario` needs `--fresh`), and the `app-testing` skill for the rest.

## Using it

```sh
cargo run -p freeorbit-testdata -- list
cargo run -p freeorbit-testdata -- scenario gmail-fresh --data /tmp/freeorbit-test/org.freeorbit.desktop
cargo run -p freeorbit-testdata -- generate uplink tiny --format zip --out /tmp/takeout-tiny.zip
cargo run -p freeorbit-testdata -- archive uplink /tmp/takeout-tiny.zip --data /tmp/freeorbit-test/org.freeorbit.desktop --read
cargo run -p freeorbit-testdata -- shape-check uplink /tmp/takeout-tiny.zip
pnpm -s app start --fresh --scenario gmail-fresh
```

`scenario` refuses a folder that already holds an `app.sqlite`. A scenario always starts from an empty folder.

Tests build a scenario once a run and copy it for each test that starts from it (37i):

- A cached build keeps its sign-ins in its folder's `test-secrets.json`.
- A copy has each path into the built folder rewritten to its own.
- A scenario whose copy would differ from its build is built fresh for each test.
<!-- /wf:local building -->
