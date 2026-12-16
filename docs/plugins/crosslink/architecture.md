# Crosslink architecture

Step 3 for Crosslink. It says how the plugin is built on the app's plugin API, how it reads an export without keeping a password, what it stores, and where its shipped data comes from.

The app's side is in [the app architecture](../../app/architecture.md), and the folder rules in [project structure](../../app/project-structure.md). The stories are in [user-stories.md](user-stories.md), the frames in [screens.md](design/screens.md), and the tables in [data-model.md](data-model.md). Agreed choices are the `D-PW-` decisions.

Crosslink copies Downlink's shape. It needs no account, no network host, and no background job. Everything it does is local reads and writes to its own SQLite file, the shipped data, one file the user picks at a time, and links the user opens.

The user does the export, the import, and every sign-in. The plugin keeps the list of what is done.

## Shape

```text
plugins/crosslink/
  manifest.toml
  backend/src/
    lib.rs          The plugin trait, migrations, and what the app's commands call
    sources/        Sources, their steps (one Step enum), and the gates between them
    choice/         The manager, its set-up, and where codes go (PW-03, PW-04, PW-11)
    names.rs        The names a user types, and their limits
    day.rs          The page's day, checked
    export/         Reading an export: shapes, limits, groups (PW-06)
    codes/          Two-factor accounts, batch and site by site
    sites/          Strengthen: the list, its order, its tasks
    shipped/        Reads data/: managers, authenticators, sites, guides
    overview/       Block states and the next step (PW-01)
    handover.rs     Sends sites to Downlink (PW-21)
    assistant.rs    The step topic, AI on only (PW-24)
  ui/src/
    pages/overview/ The overview
    pages/prepare/  Sources, Manager, Set up, Where codes go
    pages/source/   One page per source: Move and Clean up steps
    pages/codes/    Batch and site-by-site lists
    pages/sites/    Strengthen
    parts/          Pieces several pages use, such as a card's facts
    text/           Lines worked out from the data, each tested
  data/
    managers.toml
    authenticators.toml
    sites/          One file per important site
    guides/         One file per guide
    assistant.md
```

- **Registration.** The backend is listed in `crates/builtin-plugins/src/lib.rs`, in debug builds only until CH-103 (D-PW-037), and the UI in `apps/desktop/src/plugins.ts`. Commands are in `src-tauri/src/commands/crosslink/`, one file per part, named `crosslink_*`.
- **Test data.** `plugins/crosslink/testdata/` holds the generator, the synthetic exports, and the scenario tests (D-APP-184). The generator is listed in `test_data_plugins()` (D-APP-075).
- **New crates.** `csv` reads the exports (D-PW-017) and `zeroize` wipes what the read held (D-PW-018). `zip` and `psl` are already in the workspace.

## Manifest

- Id `crosslink`, story prefix `PW`.
- No accounts and no hosts. A guide link, a site's settings page, and a provider's list of connected sites are `https` addresses handed to the system, as Uplink's guide links are.
- One file key, `export`, for the exports the user picks. It is marked as one the plugin may delete, after asking, so the permission prompt says so (D-PW-022).
- Storage lines, in plain words: the places your sign-ins are and the names you gave them, the manager and authenticator you chose, each step's status and date, and per site its address, usernames, the sources that held it, and its tasks. Never a password, a note, a code, or a passkey.
- Hands over `services` (name and domains) to Downlink (D-PW-020). Downlink's `takes` line names `crosslink` beside `uplink`.
- AI actions: none. With AI on, the shell's assistant gets the step topic, as below.

## Sources and their steps

A source is one browser profile, phone, or authenticator app the user ticked (PW-02). Each has its own row and its own steps, so Chrome can be removed while Firefox still waits.

- **A step is a row.** Each source keeps one row per step it has reached: the step, its status, and its day. The step's status is its row, so the history and the page cannot disagree.
- **Which steps a source has** comes from its kind. A browser has Export to Remove. A phone has Export as a guide and no file. An authenticator has Codes and End the cloud.
- **Gates are worked out on each read, never stored.** The page shows which part is missing.
  - Remove opens once the source is checked, its export deleted, and its passkeys not left for later (PW-16). Apple Passwords also waits for its codes.
  - End the cloud opens once the codes are moved and every site-by-site account is at New app added or later (PW-17).
- **Counts** typed by the user, and the count from a file, sit on the source. A check that differs keeps the difference on the source (PW-08).
- **The manager the import went into** is kept with the Imported step, so a later change of manager says where the earlier import went (PW-03).
- **Removing a source** (PW-02) deletes its rows in one transaction.
  - A site stays when another source holds it, or the user starred it, did a task on it, or sent it to Downlink; it is marked as from a removed source.
  - A brought-in export not yet deleted is named first, with its delete offered.

## Reading an export

PW-06. The one place the plugin touches a password. It reads, counts, and forgets (D-APP-189).

- **Picking.** The user picks one or more files in a dialog, under the `export` key. Core stores each path and gives the plugin the name, the size, and a read-only handle. The plugin never sees the path (D-APP-083).
- **One command, not a job.** `crosslink_bring_in` runs on the blocking pool while the step is open, and returns the counts (D-PW-023). A 10,000-entry file is under 2 MB and reads in well under a second, so it needs no progress or pause.
- **Limits.** At most 33,554,432 bytes a file, and the same for a Safari ZIP's CSV unpacked (D-PW-035); 100,000 rows; 64 KB a cell. Anything past a limit refuses that file with the row number.
- **A refused file** is named with its folder, with a reminder to delete it, and nothing of it is kept (D-PW-031).
- **All or nothing.** What a bring-in found is saved in one transaction at its end; if the app stops first, nothing is kept (D-PW-034).
- **Off a Mac,** a Safari or Apple Passwords source offers no file to pick (D-PW-033).
- **Shapes.** The header row picks the shape: Chromium's (`name,url,username,password,note`), Firefox's, Apple's (`Title,URL,Username,Password,Notes,OTPAuth`), or Safari's ZIP with that CSV inside, read through `zip` with Uplink's entry limits. Any other header refuses the file, naming the three shapes.
- **Parsing.** The `csv` crate, with strict quoting: a quote that never closes, or a row with the wrong number of cells, refuses the file with its row number.
- **What is kept per entry.** The host and the username. The host is lowercased, its international form turned to ASCII, and a leading `www.` and the default port dropped, so one site is one row (D-PW-028). No scheme, path, or query is kept.
  - An `android://` entry keeps its package name and shows as the app.
  - A Firefox entry with `httpRealm` keeps its host, marked as an HTTP sign-in.
  - An entry with no address is counted and named, and makes no site.
- **What is never kept.** The password, the note, the `OTPAuth` column, Firefox's guid and times, and anything made from a password. No hash, not even a keyed one, outlives the command.
- **Shared passwords.** Within one bring-in, every password is put in an in-memory map from the password, exactly as written (D-PW-027), to the sites that used it. Each set of two or more sites becomes a group, and only the group number and its sources are stored. The map is dropped when the command returns.
- **Wiping.** The file's bytes are read into a `Zeroizing<Vec<u8>>`, and each password and note is borrowed from it, never copied. The map holds those borrows. When the command returns, the buffer is overwritten before it is freed (D-PW-018). Copies the OS or the parser made in its own buffers are not covered; the threat model says so.
- **Several files.** Each file is read on its own, then groups are found across every file that passed. A refused file is named, and the rest still count (PW-06).
- **A newer export** (PW-23) is the same command. New sites join, kept sites keep their stars and statuses, and groups are worked out again only among the sources brought in together. A group that reached another source stays.
- **Nothing is logged.** The command's errors name the file, the row, and the reason, never a cell.

## Deleting the export

PW-10. Core deletes the file; the plugin asks for it.

- **The step.** The plugin returns a `DeleteFile { key, entry }` step, a new `CoreStep` beside `ForgetFile`. Core carries it out, then forgets the entry.
- **The same file.** At the pick, core records the file's id (device and inode, or Windows's file index), its size, and its modified time in `approved_file` (D-PW-022). The delete refuses when the file is missing or any of the three differs, and the plugin says so and deletes nothing (PW-10).
- **No hash.** A hash of the file's bytes could be checked against a guessed file, so core keeps none.
- **How.** A plain remove, not the trash, and not an overwrite. The step's words say a delete is not a secure wipe on most drives, and that a sync folder or backup may hold a copy.
- **Only that file.** Core deletes the one path it stored for that entry, and refuses a key the manifest does not mark as deletable.
- **The folder's name.** The page names the file and its folder (PW-10). Core's `file_place` command gives the UI the folder for display; the plugin backend never gets it.

## Shipped data

TOML in `data/`, compiled in by `build.rs`, as Uplink's catalog is. Each fact has a source link and the date it was checked. The files use snake_case and are read into the types the page gets.

- **Managers.** `managers.toml`: Bitwarden, KeePassXC, and Proton Pass in a fixed order, each with its plans and price, where it keeps passwords, open source, platforms, sync, codes and on which plan, and passkeys from another app (PW-03).
- **Authenticators.** `authenticators.toml`: Ente Auth, 2FAS, Aegis, and Proton Authenticator, with platforms, open source, backup, and the apps each takes codes from (PW-11).
- **Important sites.** One file per site in `data/sites/`, about 150 we pick and group by kind: email, money, government, health, shopping, social (D-PW-019).
  - Each names the site, its hosts, its kind, and, where we have one, a close-the-account guide.
  - Its two-factor and passkey facts, and its settings link, come from an importer in `plugins/crosslink/tools/sites`, a Rust crate beside the plugin, as Downlink's company list does.
  - The importer reads [2fa.directory](https://github.com/2factorauth/twofactorauth) (MIT) and its [passkeys list](https://github.com/2factorauth/passkeys) (CC BY 4.0) at a commit, and writes only the sites we picked.
  - The About text credits both, with the licence and that we changed the data.
- **Guides.** One file per guide in `data/guides/`: per browser and system to export, per shape and manager to import, per manager to set up, per source for passkeys and removing, and per authenticator to move codes and end its cloud. Each has ordered sections, link buttons, sources, and a checked date, as Uplink's guides do (APP-24).
- **Browser addresses.** `chrome://` and `about:` addresses show as text with Copy, to paste into the browser (D-PW-021). The opener still allows only `https`.
- **This computer.** The guide for this system comes from the OS the app runs on. Safari and Apple Passwords guides on another system say to export and import on the Mac (PW-02).

## Two-factor codes

- **Where codes go** (PW-11) is a choice row beside the manager. The manager's own codes are offered only when `managers.toml` says it holds them, with the plan.
- **Batch** (PW-12). The plugin never reads a code or a QR. It keeps the two counts the user typed and the accounts they named as not moved.
- **Site by site** (PW-13). Each account is a row with the name the old app shows, an optional site, and a status: To do, New app added, Old app removed. A name that matches a site's host or name offers it.

## Strengthen

- **The list** (PW-18) is every site once, by host. The order is worked out on each read: the important list by kind, then starred, then the rest by name; skipped sites last.
- **Matching the important list** is by registrable domain, with `psl`, against each site file's hosts, on each read. Nothing about the match is stored, so a newer list applies at once.
- **Tasks** are rows per site: change a reused password, turn on two-factor, add a passkey, close the account, and give a password of its own for a site signed in with another account (PW-15). A reused-password task is done when its group has one site left unchanged (PW-19).
- **Search** (PW-18) filters the loaded list in the UI by host and username.

## Hand-over to Downlink

PW-21, through the app's hand-over (APP-37), built for Uplink and Downlink (D-DR-028).

- Crosslink hands over `services`: the site's name and its host as the one domain. Never a username (PW-21).
- The offer is only shown when Downlink is installed and on, and core's pair rule allows it.
- The site keeps the day it was sent, so removing its source keeps it (PW-02).

## Overview

`crosslink_overview()` returns each block's state, the sources with their phase, the Strengthen counts, and the suggested next step in PW-01's order: an export not yet deleted, then Prepare, then the source furthest along in Move, then Clean up, then the most important site.

## Optional assistant

The helper's instructions are in `data/assistant.md`. With AI off, nothing shows. With AI on, the shell's assistant gets the step's name, its help, and its guide's text, and nothing else (PW-24, D-PW-004).

- **The subject is the step, not the source.** It is the step's id and the guide's id, such as `export/chrome-linux`. A source's name, a file name, a folder, a site, a username, a count, and a status never reach it.
- **No actions.** The assistant reads; it changes nothing.

## Outside things and their stand-ins

| What the stories need | Stand-in | Chunk |
| --- | --- | --- |
| A file picked in a dialog | A scenario that has picked a synthetic export already | CH-98 |
| A picked file deleted | The same, in a scenario's own folder | CH-99 |
| The system the app runs on | A debug build's start setting, so Linux shows the Mac and Windows guides | CH-98, whose export guides are the first to differ by system |
| Downlink installed and on | The base scenario with both plugins | CH-103 |
| A model, with AI on | The shell's assistant stand-in | CH-103 |

The synthetic exports live in `plugins/crosslink/testdata/`, generated from a seed. Apple Passwords and Safari are tested by hand on a Mac with CH-94.

## What the plugin never does

- It never reads a browser's own store, or any file the user did not pick.
- It never keeps, shows, or writes a password, a note, a two-factor secret, a passkey, or a recovery code.
- It never signs in to a site, imports for the user, or changes an account.
- It never judges a password's strength or checks it against a breach list.
- It never sends a site, a username, or a count to the assistant.

## Still open

These stay in [open-questions.md](../../log/open-questions.md), with the reason:

- **Guide reading.** Every browser, manager, and authenticator guide is a draft until a person follows it on that system. Apple's wait for a Mac (CH-94).
- **Firefox's menu labels.** Mozilla's pages refused automated fetches; they are checked by hand with the guide reading.
