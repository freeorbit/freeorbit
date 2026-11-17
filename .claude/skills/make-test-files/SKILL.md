---
name: make-test-files
description: >-
  Runs freeorbit-testdata to write one Freeorbit plugin's synthetic size
  profiles and edge fixtures. It changes no design or generator code. Use when
  the user asks to generate or make a plugin's test files, a size profile, or
  fixtures, or invokes /make-test-files.
argument-hint: "<plugin> [profile=all|none] [fixtures=all|none] [--profile-out target/testdata/<plugin>] [--fixtures-out plugins/<plugin>/tools/testdata/fixtures] [--format zip|tgz] [--seed N]"
---

# Make test files

Run the script. Do not assemble the `cargo` commands yourself. The design of the data stays in the `design-test-data` skill.

```bash
.claude/skills/make-test-files/scripts/generate.sh <plugin> [profile] [fixtures] [options]
```

Words typed after `/make-test-files` are the script arguments, in that order. They arrive as `$ARGUMENTS`. A flag the user names replaces the matching default.

| Argument | Omitted | Passed |
| --- | --- | --- |
| `plugin` | Required | one plugin id from `cargo run -p freeorbit-testdata -- plugins` |
| `profile` | every profile that plugin declares | `all`, `none`, or one or more comma-separated profile names |
| `fixtures` | every fixture for that plugin | `all` or `none` |
| `--profile-out` | `target/testdata/<plugin>/<profile>.zip` | a directory, or a `.zip`/`.tgz` file when one profile is selected |
| `--fixtures-out` | `plugins/<plugin>/tools/testdata/fixtures` | the output folder for that plugin |
| `--format` | `zip` | `zip` or `tgz` |
| `--seed` | `20261028` | a number |

`none` skips that side. Both `none` is an error. Profiles land under `target/`, which is gitignored, and each archive gets a `.manifest.json` beside it. Fixture files under each `plugins/<plugin>/tools/testdata/fixtures/` are the committed set.

For example, `/make-test-files uplink d27-tiny none` writes only the Uplink DS-GM-27 tiny archive. DS-GM-27 `large` is 60,000 messages and `huge` is 250,000. Bodies are one line, so the files stay far under the spec's gigabyte notes, and the run still takes a while. Let the command finish.
