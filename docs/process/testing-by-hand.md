# Testing by hand

How to try the app yourself on synthetic data, at any point in a journey. Nothing here touches your real data folder or your real keychain entries.

## Open the app at a scenario

```bash
pnpm try                                               # asks: which scenario, then which test archive
pnpm try gmail-prepare-started                         # that scenario, then asks which archive
pnpm try gmail-prepare-started --archive small --read  # no questions: load the small archive and read it
pnpm try gmail-prepare-started --archive takeout-truncated   # a broken archive; press Read in the app
pnpm try gmail-move-ready --keep                       # reopen last time's copy, as you left it
pnpm try --files                                       # every test archive and fixture, with what it is
```

`pnpm try` asks two questions. First the scenario, by number or name. Then, for a Gmail scenario, which test archive to load, as if you had chosen it with "Choose a Takeout archive" on Prepare: a profile (tiny to huge) or an edge-case fixture, and whether to read it now. Press Enter to keep the scenario as it is. A missing profile is made for you.

It builds the scenario in its own folder under `~/.cache/dealphabet-try/<name>/`, loads the archive, then starts the app with `pnpm dev` pointed at that folder. It loads the archive with `cargo run -p dealphabet-testdata -- archive degoogle-gmail <file> --data <folder> [--read]`, which you can also run yourself on a folder a scenario built. Hot reload works as usual. Close the window to stop. Each run starts from a fresh copy unless you add `--keep`.

`--archive` takes a profile name (`tiny`, `small`, `typical`, `large`, `huge`, `empty`), a fixture name (`takeout-truncated`, `takeout-no-mail`, and the others `pnpm try --files` lists), or a path to any archive.

Because that folder is not your real one, the app also keeps its keychain entries apart: test folders use `dealphabet-test-<hash>` names (see [decisions](../decisions.md)).

## Three kinds of test data

| Kind | What it is | Where it lives |
| --- | --- | --- |
| Scenario | A whole app state: plugins installed, an archive read, a provider picked, and so on. It is built by code, not stored as files. | Built into `~/.cache/dealphabet-try/<name>/` by `pnpm try` |
| Profile | A full synthetic Takeout archive, from `tiny` (25 messages) to `huge` (250,000). | `target/testdata/degoogle-gmail/<profile>.zip`, made by `/generate-test-data`. Not in git. |
| Fixture | One small file for one edge case, such as a cut-off zip or a filter file with an error. | `tools/testdata/fixtures/degoogle-gmail/`, in git. Its `README.md` says what each file is. |

You can also choose any of these files yourself in the app, with "Choose a Takeout archive" on Prepare. `pnpm try --files` prints their paths.

The test-data spec, [test-data.md](../plugins/degoogle-gmail/test-data.md), lists more fixtures and journey states than exist yet. Each is built in the chunk whose stories need it.

## Mail servers

The IMAP copy and the SMTP send need a mail server. Start the fake one first:

```bash
cargo run -p dealphabet-testdata -- greenmail start   # prints the IMAP and SMTP ports, the sign-in, and the password
cargo run -p dealphabet-testdata -- greenmail stop
```

Then `pnpm try gmail-move-imap-ready`, and connect to `127.0.0.1:<IMAP port>` on Move. It needs Podman.
