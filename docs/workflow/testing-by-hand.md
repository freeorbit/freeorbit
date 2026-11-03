# Testing by hand

How to try the app yourself on synthetic data, at any point in a journey. Nothing here touches your real data folder or your real keychain entries.

## Open the app at a scenario

```bash
pnpm try                                               # asks: which plugin, which scenario, then which test archive
pnpm try degoogle-gmail                                # that plugin's scenarios, then asks
pnpm try gmail-prepare-started                         # that scenario, then asks which archive
pnpm try gmail-prepare-started --archive small --read  # no questions: load the small archive and read it
pnpm try gmail-prepare-started --archive takeout-truncated   # a broken archive; press Read in the app
pnpm try gmail-move-ready --keep                       # reopen last time's copy, as you left it
pnpm try --files                                       # every test archive and fixture, with what it is
pnpm try --dry-run                                     # ask the questions, then only say what it would do
```

`pnpm try` asks up to three questions, each by number or name:

1. **Which plugin.** "The app, no plugin" holds the app's own scenarios. Each plugin holds its own.
2. **Which scenario** in that plugin. One marked `[mail server]` needs GreenMail; see below.
3. **Which test archive**, for a Gmail scenario that reads one. It is loaded as if you had chosen it with "Choose a Takeout archive" on Prepare: a profile (tiny to huge) or an edge-case fixture, and whether to read it now. Press Enter to keep the scenario as it is. A missing profile is made for you.

After the questions it prints the command that opens the same thing again with no questions (such as `pnpm try gmail-prepare-started --archive small --read`), the `--keep` one that reopens it as you left it, and each step it runs, so you can repeat it or do it by hand.

It builds the scenario in its own folder under `~/.cache/dealphabet-try/<name>/`, loads the archive, then starts the app with `pnpm dev` pointed at that folder. It loads the archive with `cargo run -p dealphabet-testdata -- archive degoogle-gmail <file> --data <folder> [--read]`, which you can also run yourself on a folder a scenario built. Hot reload works as usual. Close the window to stop. Each run starts from a fresh copy unless you add `--keep`.

`--archive` takes a profile name (`tiny`, `small`, `typical`, `large`, `huge`, `empty`), a fixture name (`takeout-truncated`, `takeout-no-mail`, and the others `pnpm try --files` lists), or a path to any archive.

Because that folder is not your real one, the app also keeps its keychain entries apart: test folders use `dealphabet-test-<hash>` names (see [decisions](../log/decisions.md)).

## Three kinds of test data

| Kind | What it is | Where it lives |
| --- | --- | --- |
| Scenario | A whole app state: plugins installed, an archive read, a provider picked, and so on. It is built by code, not stored as files. | Built into `~/.cache/dealphabet-try/<name>/` by `pnpm try` |
| Profile | A full synthetic Takeout archive, from `tiny` (25 messages) to `huge` (250,000). | `target/testdata/degoogle-gmail/<profile>.zip`, made by `/make-test-files`. Not in git. |
| Fixture | One small file for one edge case, such as a cut-off zip or a filter file with an error. | `tools/testdata/fixtures/degoogle-gmail/`, in git. Its `README.md` says what each file is. |

You can also choose any of these files yourself in the app, with "Choose a Takeout archive" on Prepare. `pnpm try --files` prints their paths.

The test-data spec, [test-data.md](../plugins/degoogle-gmail/test-data.md), lists more fixtures and journey states than exist yet. Each is built in the chunk whose stories need it.

## Mail servers

Some steps sign in to a mail server: the IMAP copy into the new mailbox (Move > Mail), Gmail over IMAP (Prepare, advanced mode), and sending to your contacts. In tests that server is GreenMail, a fake mail server in a Podman container on this computer. Nothing reaches a real provider.

**You do not start it yourself.** Pick a scenario marked `[mail server]`, such as `gmail-imap-ready` or `gmail-move-imap-ready`, and `pnpm try`:

1. starts GreenMail, with two mailboxes in it: a Gmail-shaped one (`tomas.okafor@gmail.test`: Inbox, Sent Mail, All Mail, Receipts, Spam) and an empty new mailbox (`mara.lindqvist@newmail.example.net`);
2. prints exactly what to type where in the app, with today's port, for example:

   ```text
   1. Prepare > Bring in your mail > Or connect to Gmail with IMAP:
      Server 127.0.0.1:46163   Sign in as tomas.okafor@gmail.test   App password dlph-app-password-1
   2. Move > Mail, to copy into the new mailbox:
      Server 127.0.0.1:46163   Sign in as mara.lindqvist@newmail.example.net   App password dlph-app-password-1
   ```

3. opens the app, and stops GreenMail when you close the window.

The port changes each time, so copy it from that terminal. It needs Podman (`sudo pacman -S podman`).

To run GreenMail on its own, for example to keep it up between several app runs, start and stop it by hand. `start` prints the ports and both sign-ins, and fills the Gmail-shaped mailbox. Starting it again replaces the running one, with fresh mailboxes.

```bash
cargo run -p dealphabet-testdata -- greenmail start
cargo run -p dealphabet-testdata -- greenmail stop
```
