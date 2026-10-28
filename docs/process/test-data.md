# Test data

How Dealphabet is developed and tested without anyone's real data. It applies to the app and to every plugin. The Gmail plugin is the first user: it reads a whole mailbox, so a real one must never be the test case.

## The idea

Test data has two authors who never share context.

- **The blind side decides what to test.** A data-design agent reads only the plugin's `overview.md`, `user-stories.md`, `user-flows.md`, `test-data-rules.md`, and public format specs. It writes the plugin's `test-data.md`: personas, datasets, size profiles, and edge cases, each tied to story IDs. It never reads code or `architecture.md`, so the data does not copy the implementation's assumptions. The agent is [.cursor/agents/test-data-designer.md](../../.cursor/agents/test-data-designer.md).
- **The code side makes it.** A seeded Rust generator in `tools/testdata/` and a few hand-written fixtures implement that spec. The same seed gives the same bytes, so a failing test fails the same way every time.

```mermaid
flowchart LR
  docs["Stories, flows, overview"] --> agent[BlindDataAgent]
  specs["Public format specs"] --> agent
  rules["docs/plugins/id/test-data-rules.md"] --> agent
  agent --> spec["docs/plugins/id/test-data.md"]
  spec -.->|"accepted proposed rules"| rules
  spec --> gen["tools/testdata generator, seeded"]
  spec --> fix["Hand-written edge fixtures"]
  gen --> tests[cargo tests]
  fix --> tests
  gen --> scen["Seeded app states"]
  scen --> appTesting["app-testing start --scenario"]
  shape["Shape-only report of a real export, run by Ken"] -.->|"checks layout only"| gen
```

An AI does not write the data files itself. Data written by a model cannot be reproduced, goes wrong at scale (an mbox with 20,000 messages), and costs a model call every run. The agent writes the spec. Code writes the data.

Blindness is kept by the agent's instructions, and checked at review: the spec cites only story IDs, flows, and public specs. A line that names a table, a function, or a file in `plugins/` sends the spec back.

## Plugin rules

Each plugin touches different personal data, so the generic guardrails below are not enough. A Photos plugin would need generated images with no faces. A password plugin would need secrets that cannot be mistaken for real ones. Those rules live in `docs/plugins/<plugin-id>/test-data-rules.md`. They are not passed in the agent's prompt, because the agent running the skill has seen the code and could leak it.

The rules file is never written from scratch by hand:

1. The designer drafts it once, in rules mode, from the overview and stories. Ken reviews it.
2. When the designer writes or refreshes the spec, any rule it had to assume goes in the spec's "Proposed rules" section. At review, Ken accepts or drops each one. Accepted rules move into the rules file.

Where a plugin rule is stricter or more specific than a generic one, the plugin rule wins.

## Kinds of data

| Kind | What it is | Where it lives | Committed |
| --- | --- | --- | --- |
| Fixture | Small, hand-written files for malformed and edge cases, such as a broken mbox `From ` line, a non-UTF-8 header, an empty label, or an archive with no mail. | `tools/testdata/fixtures/<plugin-id>/` | Yes |
| Generated dataset | Bulk, realistic data made from a seed and a size profile, such as 20,000 messages across many senders, threads, and labels. | Written to a folder the caller picks. `target/testdata/` by default. | No. Only the generator is. |
| Seeded app state (scenario) | A throwaway data folder set to a journey point, such as "Gmail installed, Prepare opened". Built through core and plugin APIs, not raw SQL, so it keeps working after migrations. | `tools/testdata/src/scenarios.rs` | The code is |
| Fake service | A local server that stands in for a real one, such as IMAP and SMTP for the new mailbox. | Chosen in the chunk that first needs it | Its setup is |

## Guardrails

- **Reserved domains for people.** Every person, including the user, uses a reserved domain: `example.com`, `example.org`, `example.net`, or a `.test` or `.invalid` name (RFC 2606, RFC 6761). Service senders may use real public service domains, such as `netflix.com`, so sender-grouping rules can be tested. No real person's address, name, or message appears anywhere.
- **No real data folder.** Agents and tests use the throwaway folder. The app-testing skill already defaults to it. `--real` is only used when Ken asks.
- **No generated output in git.** Generated datasets go under `target/` or `/tmp`, which are ignored.
- **No real keychain entries.** Test runs use `MemorySecrets`, or a separate keychain service name. Which one the running app uses in a test run is decided when the first secret is stored (Gmail chunk 13).
- **Shape check of a real export.** Some formats, such as the Takeout folder layout, are not fully documented. Ken may run `cargo run -p dealphabet-testdata -- shape-check <archive>` on his own export. It prints folder paths, file names, counts, header names, charsets, encodings, and line endings. It never prints a header value. Ken reads the output before sharing it. It is used to correct the generator's layout, and is never committed as data.

## Per plugin

1. **At Step 3**, run the blind agent for the plugin: first in rules mode for `test-data-rules.md`, then in spec mode for `docs/plugins/<plugin-id>/test-data.md`. Ken reviews both like a story file, and accepts or drops the spec's proposed rules. How to run the agent is in the `test-data` skill, `.cursor/skills/test-data/SKILL.md`.
2. **In each chunk of Step 4**, build the data that chunk needs, before or with the code:
   - a scenario for each new journey point the chunk adds, so app-testing can start there;
   - generator support for each new input format the chunk reads;
   - fixtures for the edge cases the spec lists for that chunk's stories.
3. **When stories, flows, or rules change**, run the agent again on the changed stories, and update the spec and the generator in the same change.

The spec lists data by story. A story's data is due in the chunk that builds the story. Data for a later chunk can wait.

## Using it

```sh
cargo run -p dealphabet-testdata -- list
cargo run -p dealphabet-testdata -- scenario gmail-fresh --data /tmp/dealphabet-test/app.dealphabet.desktop
cargo run -p dealphabet-testdata -- generate tiny --format zip --out /tmp/takeout-tiny.zip
cargo run -p dealphabet-testdata -- shape-check /tmp/takeout-tiny.zip
node .cursor/skills/app-testing/scripts/app.mjs start --fresh --scenario gmail-fresh
```

`scenario` refuses a folder that already holds an `app.sqlite`. A scenario always starts from an empty folder. Tests call the same scenario functions directly, with `MemorySecrets`.
