# Keeping tests in step with a growing plugin ecosystem

Raised 2026-11-17, after a full Rust run reached about 900 tests and 4.5 minutes. Chunks 37g to 37j take the first steps: a clock per app, test timings, cached scenario builds, and test data split per plugin. This note keeps the later step for when we come back to it.

## Where the tests are now

| Where | Tests |
| --- | --- |
| `tools/testdata` | 322 |
| `plugins/uplink` | 283 |
| `crates/core` | 184 |
| `plugins/downlink` | 94 |
| The rest | 20 |

## The idea

Each plugin owns and pays for its own tests. A change runs only what it reaches. Slow tests are few and guard the riskiest lines. Timings are measured, so growth shows early.

| Layer | Speed | For | How many |
| --- | --- | --- | --- |
| Unit, in a plugin | milliseconds | rules, parsing, checks | many |
| Scenario, a built app with stand-ins | seconds | high-risk acceptance lines, leak and loss guards | few per story |
| Screen | minutes | frames | chunk end only |

## Later: a plugin conformance suite and trace rules

Not yet in the build order. Parts of it may belong in the workflow kit.

- **Conformance suite in `plugin-api`.** One set of tests that every plugin runs:
  - migrations are fingerprinted
  - the manifest is valid, and no tool line goes undeclared
  - nothing leaves the stand-ins

  Core keeps one copy of each check, and no plugin writes its own. A third-party plugin brings its own tests, and the ecosystem runs only this suite on it.
- **Trace rules.** `wf testdata trace` already ties tests to acceptance lines. It could also report:
  - a scenario test that covers only low-risk lines, which belongs as a unit test
  - two tests that cite the same line, where one may go
- **A scenario-test budget per plugin**, counted by the tool like the fixture budget, so slow tests do not pile up.

## Open questions

- Which checks are the kit's, and which are Freeorbit's own?
- What does a third-party plugin have to pass before the Catalog lists it?
- Should a budget overage fail the check, or only warn?
