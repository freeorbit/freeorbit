# Testing by hand

How to try the app yourself on synthetic data, at any point in a journey. Nothing here touches your real data folder or your real keychain entries.

## Open the app at a scenario

```bash
pnpm try                                               # asks: which plugin, which scenario, then which test archive
pnpm try uplink                                # that plugin's scenarios, then asks
pnpm try gmail-prepare-started                         # that scenario, then asks which archive
pnpm try gmail-prepare-started --archive d27-small --read  # no questions: load DS-GM-27 small and read it
pnpm try gmail-prepare-started --archive takeout-long-name   # an archive the reader refuses; press Read in the app
pnpm try gmail-move-choosing --keep                    # reopen last time's copy, as you left it
pnpm try --files                                       # every test archive and fixture, with what it is
pnpm try --dry-run                                     # ask the questions, then only say what it would do
```

`pnpm try` runs the workflow kit's `wf try`, so `npx wf try` does the same. Freeorbit's scenarios and its archive question come from `tools/testdata/try-hooks.mjs`.

It asks up to four questions. The first two are a live picker: arrow keys move, typing filters by name or description, Enter picks, and Esc clears the filter, then quits.

1. **Which plugin.** "The app, no plugin" holds the app's own scenarios that install nothing. Each plugin holds its own, with any app scenario built on its data, such as Uplink's `update-ready` and `restored`.
2. **Which scenario** in that plugin, grouped like the storyboard: under the screen-list section of the first frame it reaches, or else the part its screen opens, such as Prepare or Requests. One marked `[mail server]` needs GreenMail; see below. Outside a terminal, `pnpm try` prints the same groups and stops.
3. **Which test archive**, for a Gmail scenario that reads one. It is loaded as if you had chosen it with "Choose a Takeout archive" on Prepare: a profile (tiny to huge), an edge-case fixture, or a path. Press Enter to keep the scenario as it is. A missing profile is made for you.
4. **Whether to read it now.** Yes for a profile, no for a fixture, unless you say otherwise.

After the questions it prints the command that opens the same thing again with no questions (such as `npx wf try gmail-prepare-started --archive d27-small --read`), the `--keep` one that reopens it as you left it, and each step it runs, so you can repeat it or do it by hand. Then it runs:

1. It builds the scenario in its own folder under `~/.cache/freeorbit-try/<name>/`.
2. It loads the archive with `cargo run -p freeorbit-testdata -- archive uplink <file> --data <folder> [--read]`. You can also run that yourself on a folder a scenario built.
3. It starts the app with `pnpm dev` pointed at that folder.

Hot reload works as usual. Close the window to stop. Each run starts from a fresh copy unless you add `--keep`.

`--archive` takes a profile name (`d27-tiny`, `d27-small`, `d27-empty`, and the others `pnpm try --files` lists), a fixture name (`takeout-long-name`, `optout-newest-pick`, and the others `pnpm try --files` lists), or a path to any archive.

Because that folder is not your real one, the app also keeps its keychain entries apart: test folders use `freeorbit-test-<hash>` names (see [decisions](../log/decisions/)).

## Three kinds of test data

| Kind | What it is | Where it lives |
| --- | --- | --- |
| Scenario | A whole app state: plugins installed, an archive read, a provider picked, and so on. It is built by code, not stored as files. | Built into `~/.cache/freeorbit-try/<name>/` by `pnpm try` |
| Profile | A full synthetic Takeout archive, from `tiny` (25 messages) to `huge` (250,000). | `target/testdata/uplink/<profile>.zip`, made by `/make-test-files`. Not in git. |
| Fixture | One small file for one edge case, such as a cut-off zip or a filter file with an error. | `tools/testdata/fixtures/uplink/`, in git. Its `README.md` says what each file is. |

You can also choose any of these files yourself in the app, with "Choose a Takeout archive" on Prepare. `pnpm try --files` prints their paths.

The test-data spec, [test-data/](../plugins/uplink/test-data/README.md), lists more fixtures and journey states than exist yet. Each is built in the chunk whose stories need it.

## Mail servers

Some steps sign in to a mail server: the IMAP copy into the new mailbox (Move > Mail), Gmail over IMAP (Prepare, advanced mode), and sending to your contacts. In tests that server is GreenMail, a fake mail server in a Podman container on this computer. Nothing reaches a real provider.

**You do not start it yourself.** Pick a scenario marked `[mail server]`, such as `gmail-imap-offered` or `gmail-move-choosing`, and `pnpm try`:

1. starts GreenMail, with three mailboxes in it: DS-GM-28 `small` as Tomás's Gmail (`tomas.okafor@gmail.test`, with DS-GM-28's one app password: Inbox, All Mail, Sent Mail, Drafts, Spam, Trash, Starred, Important) an empty new mailbox (`mara.lindqvist@newmail.example.net`), and the watch mailbox (`watch@newmail.example.net`) with DS-GM-37's mail after the snapshot;
2. prints exactly what to type where in the app, with today's port, for example:

   ```text
   Move > Mail, to copy into the new mailbox:
      Server 127.0.0.1:46163   Sign in as mara.lindqvist@newmail.example.net   App password dlph-app-password-1
   ```

3. opens the app, and stops GreenMail when you close the window.

The port changes each time, so copy it from that terminal. It needs Podman (`sudo pacman -S podman`).

To run GreenMail on its own, for example to keep it up between several app runs, start and stop it by hand. `start` prints the ports and both sign-ins, and fills the Gmail-shaped mailbox. Starting it again replaces the running one, with fresh mailboxes.

```bash
cargo run -p freeorbit-testdata -- greenmail start
cargo run -p freeorbit-testdata -- greenmail stop
```
