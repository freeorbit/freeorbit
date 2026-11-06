# Uplink test data: Assess

Flows: Assess, Advanced options (the IMAP door). Shared rules and personas are in [core.md](core.md).

## Rules

- Any connect token is the literal `TEST-TOKEN-<seed>-<n>`. (2026-10-28)
- Localized Takeout folder names use placeholders until Ken's shape check confirms the real ones. No localized name is guessed and then trusted. (2026-10-28)
- A split-archive fixture is picked by one part. The other parts sit beside it in the same folder unless the fixture says otherwise (GM-01; 2026-11-06).

## Datasets

### D01. Takeout archive, main path

Covers: GM-01 (all lines, Takeout door), GM-02, GM-07, GM-08, GM-09, GM-10.

Starts from: `gmail-prepare-started`, `gmail-archive-noted`, `gmail-assessed`, `gmail-move-ready`.

**What it holds.** Mara's archive at `typical` size, as a `.zip`. It holds three parts:

- mail as one mbox for all mail, including Spam and Trash, with `X-Gmail-Labels`, `X-GM-THRID`, and an RFC 4155 `From ` line on each message;
- contacts as a vCard 3.0 file, with groups;
- four `.ics` calendars.

The folder layout follows Takeout's `Takeout/Mail/`, `Takeout/Contacts/`, and `Takeout/Calendar/`, pending the shape check. A `small` copy is used for app-testing.

**A passing run shows:**

- Loading the archive does not change it. The file hash is the same before and after.
- The read-only statement names what is read: messages, contacts, and calendars.
- The summary matches the manifest's mailbox size, contact count, and calendar count. The service estimate is labeled as an estimate.
- The folder list for GM-07 matches the manifest's labels.
- Copy counts in GM-10 match the manifest when nothing is excluded.
- Excluding one user label lowers the expected count by exactly the manifest's figure for that label.
- Cancelling at the load step leaves no checklist and no copied mail.

### D02. Archive packaging variants

Covers: GM-01, GM-02.

Starts from: `gmail-prepare-started`.

**What it holds.** The same logical mailbox as D01 `small`, packaged four ways:

- a single `.zip`;
- a single `.tgz`;
- a `large` mailbox split into 3 numbered `.zip` parts in one folder;
- the same 3 parts, where the user picks part 1, then part 2, then part 3, each on its own.

Part names follow Takeout's numbered-part shape, pending the shape check.

**A passing run shows:**

- Every packaging gives the same counts as the manifest.
- Picking any one of the 3 parts on its own finds the other two in the same folder. Each pick gives the same counts, and no part is asked for again.
- For a split archive, which file name and size show before the read is not asserted (see Gaps).
- The archive files are unchanged, by hash, after each read.

### D03. Partial Takeout selections

Covers: GM-02, GM-08, GM-09, GM-19.

Starts from: `gmail-prepare-started`.

**What it holds.** Four archives of Mara's `small` data:

- mail only, with no Contacts or Calendar folder;
- contacts and calendar, with no Mail folder;
- mail and contacts, with no calendar;
- everything, but with zero calendars, because the folder exists and is empty.

**A passing run shows:**

- The summary says plainly what is missing. It does not show a zero as if the item had been counted.
- The user can skip contacts or calendars and still continue.
- With contacts skipped, GM-19 lists contacts from the archive.
- An archive with no mail says what the mail move cannot do yet.

### D14. IMAP source variant

Covers: GM-01 (IMAP door), GM-26, and the IMAP lines of GM-02, GM-07, GM-08, GM-09, and GM-13.

Starts from: `gmail-prepare-started`, `gmail-imap-ready`, `gmail-advanced-imap`, `gmail-imap-copied`.

**What it holds.** A local fake Gmail IMAP server for `tomas.okafor@gmail.test`. It serves the same logical mailbox as D01 `small` from the same seed:

- the `[Gmail]/` special folders with RFC 6154 flags;
- `X-GM-LABELS`, `X-GM-MSGID`, and `X-GM-THRID`;
- an older `[Google Mail]/` folder-name variant.

The same server can also serve the D17 mailbox, which already has an IMAP door. It has one more mode, `rotated`, which accepts only `zzzz yyyy xxxx wwww`.

The app password is `fake fake test pass`, and the rotation value is `zzzz yyyy xxxx wwww`. Each is recorded with `DLPH-CANARY-SECRET-<n>`. The server rejects every write command, including STORE, APPEND, EXPUNGE, COPY, MOVE, and CREATE, and logs any it receives. Its modes are:

- the wrong password;
- the password with its spaces removed;
- IMAP disabled;
- a dropped connection mid-fetch;
- the TLS certificate is self-signed and must be refused unless the test trusts it.

**A passing run shows:**

- From `gmail-prepare-started` (Mara) and from `gmail-imap-ready`, "Bring in your mail" offers the Takeout archive and IMAP. IMAP has the Advanced tag.
- Before anything connects, the step names `imap.gmail.com` and says the connection is read-only and nothing in Gmail is changed, moved, or deleted. The fake server has received no connection yet. The check finds the server name and the read-only statement, not the wording.
- Entering `zzzz yyyy xxxx wwww` against the normal mode is refused. The step says so and gives an example in the app-password shape. The refusal does not use the danger color. The typed value is not shown back. The example is checked for shape only.
- Once connected, every folder shows with the message count the fake server holds, matching the manifest for D01 `small`.
- The summary's mailbox size matches D01 `small`. It says plainly that contacts and calendars need a Takeout archive. It does not show a zero as if they had been counted.
- The scan over IMAP finds the same rows as the Takeout door. On D17 that means the same 20 rows, counts, first and last years, and kinds.
- The mail copy to D08 copies from this connection. Its GM-10 counts match the Takeout door for the same folders.
- The Move steps for contacts and calendars say they need a Takeout archive, and each can be skipped. The journey goes on.
- The fake server logs no write command at any point.
- After it is saved, the password is never shown again. `fake fake test pass`, its no-space form, and `DLPH-CANARY-SECRET-1` appear in no checklist export, backup, or log, in plain text or in any other form.
- From `gmail-imap-copied`, Disconnect forgets the password. Reconnecting asks for it again with an empty field, and no store holds `DLPH-CANARY-SECRET-1`. The scanned rows and their statuses stay. D08 still holds the copied Inbox, and its log has no delete, expunge, or move.
- With the server in `rotated` mode, reconnecting with `zzzz yyyy xxxx wwww` works and `fake fake test pass` is refused.
- Every step above finishes with AI off.

## Edge-case fixtures

| Fixture | What is wrong or unusual | Covers | Reach |
| --- | --- | --- | --- |
| `takeout-truncated` | Zip cut off halfway through the mbox, like a download that stopped | GM-01 | typed at `gmail-prepare-started`, pick it as the archive |
| `takeout-split-missing-part` | Part 2 of 3 is missing. Whether part 1 or part 3 is picked, the step names part 2 as missing. There is no checklist and no copied mail | GM-01 | typed at `gmail-prepare-started`, pick part 1, then part 3 |
| `takeout-split-part-elsewhere` | Parts 1 and 3 are in one folder, and part 2 is in another. Picking part 1 names part 2 as missing. Nothing is read, and there is no checklist and no copied mail | GM-01 | typed at `gmail-prepare-started`, pick part 1 |
| `takeout-split-two-exports` | The folder also holds a 3-part export with a different seeded timestamp. Picking part 2 of the first export reads only its own parts, and the counts match its manifest | GM-01 | typed at `gmail-prepare-started`, pick part 2 of the first export |
| `takeout-split-last-missing` | Part 3 of 3 is missing. Asserts nothing yet (see Gaps) | GM-01 | typed at `gmail-prepare-started`, pick part 1 |
| `takeout-not-takeout` | A valid zip of unrelated files with no Takeout folder | GM-01 | typed at `gmail-prepare-started`, pick it as the archive |
| `takeout-no-mail-folder` | Takeout with only Drive-like folders | GM-02 | typed at `gmail-prepare-started`, pick it as the archive |
| `takeout-localized` | Folder and mbox names in a non-English account language, with placeholder names until the shape check | GM-01, GM-02 | typed at `gmail-prepare-started`, pick it as the archive |
| `takeout-path-traversal` | A zip entry named `../../outside.txt` | GM-01 | typed at `gmail-prepare-started`, pick it as the archive |
| `takeout-zip64` | An archive part over 4 GB, using zip64 | GM-01 | typed at `gmail-prepare-started`, pick it as the archive |
| `mbox-empty` | A zero-byte mbox inside a valid archive | GM-02, GM-07 | typed at `gmail-prepare-started`, pick the archive that holds it |
| `imap-source-auth` | Wrong app password, IMAP disabled, and a write command attempted | GM-26 | typed at `gmail-imap-ready`, enter `zzzz yyyy xxxx wwww`. The IMAP-disabled and write-attempt parts are server modes. |
| `imap-folder-count-changed` | One Inbox message is added on the fake Gmail server after the folder list was first shown. Reopening the step shows Inbox one higher, and no other count changes | GM-26 | stored in `gmail-advanced-imap`, with the message added on the server, then reopen the step |

## Journey states

| State | What is already done |
| --- | --- |
| `gmail-fresh` | The plugin is installed and on. Nothing is connected or loaded, and the journey has not started. |
| `gmail-archive-noted` | A tiny Takeout archive is picked. The name and size are shown. It has not been read, and there is no summary. |
| `gmail-archive-read` | The tiny Takeout has been read and the summary is shown. This is the tiny stand-in for `gmail-assessed`, which waits on the `small` profile. |
| `gmail-stopped-after-assess` | The user stopped at the summary and asked for the plugin's copy to be deleted (GM-02, APP-08). |
| `gmail-empty-account` | Ines, with the `empty` profile loaded and the summary shown. |
| `gmail-advanced-imap` | Tomás, connected by D14 with the app password saved. The summary is shown. |
| `gmail-imap-ready` | Tomás, on "Bring in your mail". The D14 fake Gmail server is running in its normal mode. Nothing is entered and nothing has connected. |
| `gmail-imap-copied` | From `gmail-advanced-imap`, the scan has finished over IMAP, and Inbox is copied to the D08 fake mailbox. Contacts and calendars were skipped. The app password is still saved. |

## Gaps

- **Prepare.** GM-26 now names Prepare's first step, 'Bring in your mail'. The stories still do not say where Prepare ends. I assumed it covers Assess, Choose provider, and Set up. I also assumed `gmail-prepare-started` stops before any archive is loaded. If Prepare means something else, the state needs redefining.
- **Takeout as the default input.** Resolved 2026-10-28. GM-01 is the Takeout archive. GM-25 is removed. A bare mbox is not a separate door. Read, forget, and a failed read are the acceptance lines.
- **Service estimate tolerance.** GM-02 says the service count is an estimate. Nothing sets how close it must be to the manifest.
- **The shown IMAP server.** GM-26 shows `imap.gmail.com`, but tests connect to a local fake with the network blocked. How the test points the plugin at the fake without changing the shown name is an implementation question. Data asserts only the shown name and the connection to the fake.
- **Live counts.** GM-26 says the folder counts are read live. It does not say whether they refresh while the step stays open. `imap-folder-count-changed` checks only on reopen.
- **Password without spaces.** GM-26 does not say whether the no-space form of the app password is accepted or refused. D14's mode has no expected result.
- **Reconnecting after disconnect.** GM-26 keeps what was scanned. It does not say whether a scan over a new connection merges with those rows or repeats them. Data asserts nothing about it.
- **GM-25 in D02 and D03.** Resolved 2026-11-06. The GM-25 tags and the bare-mbox variant are gone.
- **Split archive names.** GM-01 names the missing part. If Takeout's part names do not state how many parts there are, a missing last part cannot be told apart from a whole archive. `takeout-split-last-missing` asserts nothing until the shape check confirms the naming.
- **Split archive shown name and size.** GM-01 shows the file name and size before reading. For a split archive it does not say whether that is the picked part or all parts together. D02 does not assert it.

## Proposed rules

- `imap.gmail.com` may appear as the server name the step shows. No test connects to it. Tests use the local fake with the network blocked (GM-26).
- The example in the refused-password message is checked for the four-groups-of-four shape only. It never equals the typed value, a stored password, or a canary (GM-26).
- The IMAP door's checks run against both the D01 `small` mailbox and the D17 mailbox, from the same seed, so counts and scan rows can be compared with the Takeout door (GM-26).
