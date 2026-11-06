# Build order

The order every area's stories are built in, chunk by chunk. The status tables come first: [Areas](#areas), then [Chunks](#chunks). To work on a chunk, read those and its area's details, not the whole file. Its open questions are in [open-questions.md](open-questions.md).

- **Chunk:** one small piece of the build. A few whole stories, built, tested, reviewed, and committed together. It ends with every check passing, and leaves pieces the next chunks reuse.
- **Area:** the app or one plugin. Its order is made at the end of its Step 3 and refreshed at each chunk start.
- **Elsewhere:** other words are in [the docs index](../README.md#words-we-use). Story IDs are from [app stories](../app/user-stories.md) and each plugin's stories, such as [Gmail stories](../plugins/uplink/user-stories.md). How to run the checks is in [development.md](../workflow/development.md). Finished chunks are in [chunks-done.md](chunks-done.md).

## Areas

Each area has a row in this table and a section under [Area details](#area-details) from its Step 1. A cell starts with one of four words: Done, Waiting on Ken, In progress, or Not started. Then comes the date, and what it waits on, if anything. `pnpm doc:check` holds each cell to those words. Update the cell when a step starts or finishes, and add a dated line to the area's History. Build is Step 4: its chunks are in [Chunks](#chunks), and then in [chunks-done.md](chunks-done.md).

| Area | Stories | Frames | Architecture | Build |
| --- | --- | --- | --- | --- |
| [App](#app) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-03 | In progress: APP-37 waits on the screen review |
| [Uplink](#uplink) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-02 | In progress: GM-33 waits on the screen review |
| [Downlink](#downlink) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-04 | In progress: chunk 26 waits on the screen review |

## Chunks

What is left to build or check, by where it stands. A finished chunk moves to [chunks-done.md](chunks-done.md), with what it delivered. The detail is in [decisions.md](decisions.md) and the frames.

Status is one of the words below, and `pnpm doc:check` holds a row to its group. A chunk is In progress from its chunk start. It is Waiting when it is built and something about the chunk itself is left to check, named in Detail. It is Done when nothing is. A check that waits on real providers stays in [open-questions.md](open-questions.md), and does not hold a chunk at Waiting.

### In progress

| Chunk | Stories | Area | What it builds | Likely new libraries | Status | Detail |
| --- | --- | --- | --- | --- | --- | --- |

### Waiting

| Chunk | Stories | Area | What it builds | Likely new libraries | Status | Detail |
| --- | --- | --- | --- | --- | --- | --- |
| 26. Hand-over | APP-37, GM-33, DR-05 | App, Uplink, Downlink | The app's hand-over between plugins, with Uplink sending its services and Downlink receiving them. | None | Waiting | Built and deep reviewed 2026-11-06 on `app/chunk-26-handover`, with 13 findings fixed or in hand. Waits on the chunk-end screen review, which Ken paused to change the process. The seven hand-over screens were checked and accepted. |

### Not started

| Chunk | Stories | Area | What it builds | Likely new libraries | Status | Detail |
| --- | --- | --- | --- | --- | --- | --- |
| 33. Downlink assistant | DR-18, DR-19, DR-20 | Downlink | Reading a reply, questions about rights, and a reworded letter checked against its required lines. | None | Not started | After chunk 26. |
| 19j. Update host | APP-38 | App | Copies a published release to the update host, feed last, and sets the update address and public key. | None | Not started | Waits on the host and on the repo going public. Last in the build order, after chunk 33 (2026-11-04). |

## Area details

Each area's History, its "Why this order", and its map. The Areas table links each area here.

### App

History:

- 2026-10-27: [architecture](../app/architecture.md) done.
- 2026-10-29: stories done, and [frames](../design/frames/app) accepted.
- 2026-10-30: APP-25 and APP-29 to APP-32 accepted, and the chunk 19, 19b, and 20 frames.
- 2026-10-31: the chunk 20b frames accepted.
- 2026-11-03: APP-32, APP-33, and the chunk 25 frames accepted. APP-27 split into APP-27 and APP-34 to APP-36, stories accepted, no frames, and the [release architecture](../app/architecture.md#releases) done.
- 2026-11-04: APP-37 and `app-handover` accepted.
- 2026-11-04: chunk 19i done: the app icon, concept N, with its frames accepted.
- 2026-11-04: 19e split: 19e publishes on GitHub (APP-27), and 19j sets up the update host (APP-38). Both stories accepted, no frames.
- 2026-11-04: 19j moved to last in the build order, after Downlink's chunks.
- 2026-11-04: chunk 19e started.
- 2026-11-04: chunk 19e built and reviewed. It waits on its first real run, `v0.1.0-rc.2`.
- 2026-11-04: chunk 19e done: `v0.1.0-rc.2` signed, staged, and published as a pre-release.
- 2026-11-06: the `release` skill and `pnpm release:check` walk each release, and the notes have a template.
- 2026-11-06: `app-handover` redrawn with every row in a scrolling list, and `app-handover-sent` accepted, with an after-send line in APP-37.

Why this order:

- The shell, the catalog, and the plugin lifecycle come first, because every plugin stands on them.
- Appearance came with the settings page in chunk 6, not in a later chunk that redraws every screen, since plugin screens use the shared color tokens.
- Chunks 15b and 17b apply to every screen built so far, so they depend on no one chunk.
- Chunks 20 to 20f come after a plugin's journey is complete, and are on that plugin's map. They run in order of outside dependencies: what is on this computer, then downloads, then the panel, then the cloud.

```mermaid
flowchart TD
  c1[1 Skeleton] --> c2[2 Shell and first run]
  c2 --> c3[3 Catalog and install]
  c3 --> c4[4 Turn off, uninstall, delete data]
  c3 --> c5[5 Journey state and plugin overview]
  c5 --> c6[6 Settings basics]
  c4 --> c19[19 Backup, restore, storage move]
  c4 --> c19b[19b Updates]
  c19b --> c19c[19c Versions and build]
  c19c --> c19d[19d Sign, stage, pre-release]
  c19d --> c19e[19e Publish on GitHub]
  c19e --> c19j[19j Update host]
  c6 --> c21[21 Appearance customization]
```

### Uplink

History:

- 2026-10-29: stories accepted, and [architecture](../plugins/uplink/architecture.md) done.
- 2026-10-30: [frames](../design/frames/uplink) accepted.
- 2026-11-01: the chunk 20d and 20e frames accepted.
- 2026-11-02: the [test-data spec](../plugins/uplink/test-data.md) accepted.
- 2026-11-03: GM-29 and `gm-ai-tool-ask` accepted.
- 2026-11-04: GM-33 and `gm-accounts-send` accepted.
- 2026-11-05: test data refreshed for GM-24 and GM-26 before the first Uplink E2E run. Every journey has its `Starts from:` states and every fixture its Reach, each scenario names its state, and `gmail-notify-ready` and `gmail-imap-copied` were added. The D14 `rotated` server mode and the `imap-folder-count-changed` server step are not built yet.
- 2026-11-06: the first E2E run's findings E2E-022 to E2E-045 and E2E-047 fixed or settled. GM-01, GM-13, and APP-30 changed. The test-data refresh for E2E-048 to E2E-051 and GM-33 is drafted and waits for Ken.
- 2026-11-06: test data refreshed for GM-01, GM-13, GM-33, and E2E-048 to E2E-051, and its rules accepted. D19's and D20's shipped-guide lines moved to unit tests. A contact's preferred email is the one told (GM-20). Five fixtures added. D21's Downlink states wait for chunk 26, and the D09 provider move waits on a question.
- 2026-11-06: E2E-050 fixed. D09's Monitor and finished states are at Fastmail, with a GreenMail watch mailbox that `greenmail start` fills, and a Proton variant.

Why this order: the scan and the checklist need only the archive, so they come before moving mail, which also needs the new mailbox, IMAP, and TLS. The advanced IMAP door comes after the move because it reuses the move's client.

```mermaid
flowchart TD
  c5[5 App: journey state and plugin overview] --> c7[7 Choose a provider]
  c5 --> c8[8 Takeout archive and jobs]
  c6[6 App: settings basics] --> c8
  c8 --> c9[9 Scan]
  c9 --> c10[10 Categories and order]
  c10 --> c11[11 Checklist status]
  c11 --> c12[12 Service guide]
  c7 --> c13[13 New mailbox setup]
  c13 --> c14[14 Move mail, contacts, calendar]
  c8 --> c14
  c14 --> c15[15 Forwarding and filters]
  c11 --> c16[16 Notify contacts]
  c13 --> c16
  c12 --> c17[17 Monitor and retire]
  c14 --> c17
  c6 --> c18[18 Advanced doors]
  c14 --> c18
  c17 --> c20[20 App: AI setting and local runner]
  c20 --> c20b[20b App: model download]
  c20 --> c20c[20c App: panel and plugin helper]
  c20b --> c20c
  c20c --> c20d[20d Gmail questions and drafts]
  c20c --> c20e[20e Guide proposals]
  c20c --> c20f[20f App: cloud models]
  c12 --> c22[22 Catalog tool]
```


### Downlink

History:

- 2026-11-04: [stories](../plugins/downlink/user-stories.md) and [flows](../plugins/downlink/user-flows.md) accepted, with APP-37 and GM-33 for the hand-over from Uplink. [Frames](../design/frames/downlink) accepted, with `app-handover` and `gm-accounts-send`.
- 2026-11-04: Step 3, architecture, started on `downlink/architecture`.
- 2026-11-04: [architecture](../plugins/downlink/architecture.md), [test-data rules](../plugins/downlink/test-data-rules.md), and [spec](../plugins/downlink/test-data.md) accepted, with five acceptance lines in DR-03, DR-05, DR-08, DR-09, and DR-16, and chunks 27 to 33. Story coverage is recorded at chunk 27's start, once Downlink is in the test-data tool.
- 2026-11-04: chunk 27 started. `dr-prepare-germany` accepted, with a State line in DR-02, and three test-data rules for German states.
- 2026-11-05: chunk 27 done: the plugin, the law files, the deadline rule, Where you live, and the start overview. Deep review run, with ten findings fixed in the chunk.
- 2026-11-05: chunk 28 done: the company importer and list, search with the user's country first, and adding, editing, and removing own companies. `dr-prepare-companies-list` accepted. Light review, three findings fixed in the chunk.
- 2026-11-05: chunk 29 done: the Requests page with choosing what to ask, the letter from the law's template, the details offer, sending by draft, form, or saved letter, Mark sent, and requests kept by hand. `dr-requests-letter-offer` and `dr-requests-letter-by-hand` accepted. Light review, four findings fixed in the chunk.
- 2026-11-05: chunk 30 done: due dates by the law's rule, the progress timeline, marks with their dates, part answers and their ticks, extensions capped by the law, the ID pause with the too-much reply, Change the dates, and the whole overview with late and due soon. The frame check (`frames.mjs`) and the fixed scenario day came out of it. Deep review: sixteen findings fixed in the chunk, MOD-065 deferred to chunk 31.
- 2026-11-05: chunk 31 done: the reminder and the complaint from the law files' templates, marked sent with their letters and the regulator's reference, two weeks from reminder to complaint, close and reopen, the Closed filter, and the check after an erasure with "Ask for a copy now". The overview names the follow-up ("Remind Brightcart"), counts the closed, and lists a due check. MOD-065's folder split and DR-01's earliest-due suggestion came with it. Review deferred, now twice.
- 2026-11-05: chunk 32 started. Export first in the remove dialog exports one request or company, Remove sits on every request panel, secure delete is on for every database, and the dialog says earlier backups keep what was removed.
- 2026-11-05: chunk 32 done: the CSV export of every request or what a removal takes, Remove on every request and company with its dialog, and secure delete for every database. Light review, with MOD-073 and ERR-014 fixed in the chunk.
- 2026-11-05: chunk 34 done: every Uplink and app frame checked beside the app with the one screen check. The Uplink overview gained its state lines, Accounts progress, and named next steps; Move opens on the step waiting on you; tabs, group heads, the scan list, and part panels match their frames. The catalog, IMAP, and setup frames were redrawn from the app. Review deferred.
- 2026-11-05: the second E2E run's 19 findings fixed (E2E-003 to E2E-021): letter autosave and date, late part answers, ID dates and a second ask, dated reminder and reply marks, the reference and refusal reason in later letters, the header counts, and Add a company checks. Four frames redrawn, and the test-data spec says D3 and D6 run on the shipped list.
- 2026-11-06: chunk 26 started, the hand-over from Uplink.
- 2026-11-06: `dr-prepare-from-uplink` redrawn and accepted: no skipped row arrives, and an added row has no domain.
- 2026-11-06: chunk 26 built: the declared hand-over in core, Uplink's offer, Downlink's receiver with domain-then-name matching, the dialog and the sent line, and three scenarios. Deep review: twelve findings fixed in the chunk, DEP-012 accepted as risk, and MOD-081's Downlink part left as its own task. Waits on the screen review.

Why this order: the plugin and where the user lives come first, because every deadline needs a law. Companies come next, then the letter, then the wait, because each needs the one before. The overview is whole once requests can be late. Follow-up and records reuse the request history. The hand-over waits until Downlink's journey works without it. The assistant is last, as an opt-in.

```mermaid
flowchart TD
  c27[27 Downlink: plugin and where you live] --> c28[28 Company list and own companies]
  c28 --> c29[29 Choose, letter, send]
  c29 --> c30[30 Due dates, replies, ID check, overview]
  c30 --> c31[31 Reminder, complaint, close, check later]
  c31 --> c32[32 Export and remove]
  c32 --> c26[26 App: hand-over, with Uplink and Downlink]
  c26 --> c33[33 Downlink assistant]
```

## How a build order is made

- **Shared before specific.** App pieces come before the plugins that need them. Every plugin needs the shell, the catalog, and the plugin lifecycle, and they produce the first ui-kit pieces.
- **A service is built with its first user.** A shared service arrives with the first story that needs it, not in a chunk of its own.
- **Fewest outside dependencies first.** A part that needs only local data comes before one that needs the network, an account, or a new library.
- **Whole stories.** A chunk ships whole stories, and leaves pieces the next chunks reuse.
- **Opt-in extras last.** Every story works with AI off, so the opt-in and a plugin's AI tools come after its journey is complete.
- **A new library is asked about at the start of its chunk**, as the rules require. The chunk lists the ones it is likely to need.
- **Test data with the chunk.** Each chunk adds the synthetic data its stories need, in `tools/testdata`. Tests and the app use that output, and real personal data is never used.
  - That means scenarios for new journey points, generator support for the spec's datasets, and fixtures the generator writes for edge cases.
  - The process is in [test-data-process.md](../workflow/test-data-process.md).

## Making or updating an area's order

1. At the end of the area's Step 3, list its stories and what each needs: app pieces, libraries, the network, and other stories. An app piece that does not exist yet is an app story, and gets an app chunk.
2. Group whole stories into chunks, and order them by the rules above.
3. Add the rows to [Chunks](#chunks) with the area and the next free numbers, counting those in [chunks-done.md](chunks-done.md). Numbers name a chunk and are not always the build sequence: chunk 21 was built before 19. A row that goes ahead of a not-started chunk says so.
4. In the area's section under [Area details](#area-details), add a short "Why this order" and a map. An app chunk the area needs is a node in its map.
5. Ask Ken once about the order, along with any app chunks it adds.
6. At each [chunk start](../workflow/four-steps.md#chunk-start), put a new or changed story into a chunk or a new row, and ask in the same set of questions.
7. When Step 1 or Step 2 is reopened for an area past its Step 3, the change that accepts a new story also puts it in a chunk: an existing row, or a new Not started row. Ask about its place in the same set of questions as the story. `pnpm doc:check` flags a story a Build cell names that no chunk row lists.
