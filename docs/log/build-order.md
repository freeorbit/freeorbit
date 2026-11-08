# Build order

The order every area's stories are built in, chunk by chunk. The status tables come first: [Areas](#areas), then [Chunks](#chunks). To work on a chunk, read those and its area's file in [build-order/](build-order), not the whole set. Its open questions are in [open-questions.md](open-questions.md).

- **Chunk:** one small piece of the build. A few whole stories, built, tested, reviewed, and committed together. It ends with every check passing, and leaves pieces the next chunks reuse.
- **Area:** the app or one plugin. Its order is made at the end of its Step 3 and refreshed at each chunk start.
- **Elsewhere:** other words are in [the docs index](../README.md#words-we-use). Story IDs are from [app stories](../app/user-stories.md) and each plugin's stories, such as [Gmail stories](../plugins/uplink/user-stories.md). How to run the checks is in [development.md](../workflow/development.md). Finished chunks are in [chunks-done.md](chunks-done.md).

## Areas

Each area has a row in this table and its own file in [build-order/](build-order) from its Step 1. A cell starts with one of four words: Done, Waiting on Ken, In progress, or Not started. Then comes the date, and what it waits on, if anything. `pnpm doc:check` holds each cell to those words. Update the cell when a step starts or finishes, and add a dated line to the History in the area's file. Build is Step 4: its chunks are in [Chunks](#chunks), and then in [chunks-done.md](chunks-done.md).

| Area | Stories | Frames | Architecture | Build |
| --- | --- | --- | --- | --- |
| [App](build-order/app.md) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-03 | In progress: 19j next, waiting on the update host |
| [Uplink](build-order/uplink.md) | Done 2026-11-07 | Done 2026-11-07 | Done 2026-11-02 | Done 2026-11-07 |
| [Downlink](build-order/downlink.md) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-06 |

## Chunks

What is left to build or check, by where it stands. A finished chunk moves to [chunks-done.md](chunks-done.md), with what it delivered. The detail is in [decisions.md](decisions.md) and the frames.

Status is one of the words below, and `pnpm doc:check` holds a row to its group. A chunk is In progress from its chunk start. It is Waiting when it is built and something about the chunk itself is left to check, named in Detail. It is Done when nothing is. A check that waits on real providers stays in [open-questions.md](open-questions.md), and does not hold a chunk at Waiting.

### In progress

None.

### Waiting

None.

### Not started

| Chunk | Stories | Area | What it builds | Likely new libraries | Status | Detail |
| --- | --- | --- | --- | --- | --- | --- |
| 35i. Live sign-ins for screens | APP-13, APP-14, APP-17, APP-32, GM-07, GM-10, GM-19 to GM-21, GM-26 | App | The screens a live mail or model connection holds: the GreenMail IMAP screens, refused passwords, a running copy, Tell your contacts and the watch step at Fastmail, the cloud screens on the stand-in, and a model or tool server on another computer. | None | Not started | After 35g (2026-11-09). Starts by asking how a scenario keeps a test sign-in. |
| 35j. Model files for screens | APP-13, APP-17 | App | A model download held partway and a downloaded model, for `app-settings-ai-download` and `app-settings-ai-local`. | None | Not started | After 35i (2026-11-09). Starts by asking how a test model file is served and checked. |
| 36. Looks and themes | APP-26, APP-39 to APP-43 | App | Looks over the themes and preferences, Breeze as the first look, community looks and themes as checked data in the catalog, and the theme author's format and check. | None | Not started | Waits on Step 2 frames and Step 3 architecture for APP-39 to APP-43, added 2026-11-08. The analysis and conventions are done (theming.md); 36a and 36b come first. |
| 19j. Update host | APP-38 | App | Copies a published release to the update host, feed last, and sets the update address and public key. | None | Not started | Waits on the host and on the repo going public. Last in the build order, after chunk 33 (2026-11-04). |

## Area details

Each area's History, its "Why this order", and its map are in its own file in [build-order/](build-order): [App](build-order/app.md), [Uplink](build-order/uplink.md), and [Downlink](build-order/downlink.md). A new area gets its file at its Step 1.

## How a build order is made

- **Shared before specific.** App pieces come before the plugins that need them. Every plugin needs the shell, the catalog, and the plugin lifecycle, and they produce the first ui-kit pieces.
- **A service is built with its first user.** A shared service arrives with the first story that needs it, not in a chunk of its own.
- **A stand-in comes with its first user.** A story that needs something outside the app, such as a mail server, a model, a tool server, an update feed, a sign-in, a file picker, or another computer, gets an app-usable stand-in in `tools/testdata` in the same chunk, so a scenario reaches its screens. A stub only plugin tests can use is not enough.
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
4. In the area's file in [build-order/](build-order), add a short "Why this order" and a map. An app chunk the area needs is a node in its map.
5. Ask Ken once about the order, along with any app chunks it adds.
6. At each [chunk start](../workflow/four-steps.md#chunk-start), put a new or changed story into a chunk or a new row, and ask in the same set of questions.
7. When Step 1 or Step 2 is reopened for an area past its Step 3, the change that accepts a new story also puts it in a chunk: an existing row, or a new Not started row. Ask about its place in the same set of questions as the story. `pnpm doc:check` flags a story a Build cell names that no chunk row lists.
