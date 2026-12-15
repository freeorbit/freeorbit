# Build order

The order every area's stories are built in, chunk by chunk. The status tables come first: [Areas](#areas), then [Chunks](#chunks). To work on a chunk, read those and its area's file in [build-order/](build-order), not the whole set. Its open questions are in [open-questions.md](open-questions.md).

- **How it is made:** the words, the status rules, and how an area's order is made and updated are in [build-order.md](../workflow/build-order.md).
- **Elsewhere:** other words are in [the docs index](../README.md#words-we-use). Story IDs are from [app stories](../app/user-stories.md) and each plugin's stories, such as [Gmail stories](../plugins/uplink/user-stories.md). How to run the checks is in [development.md](../workflow/development.md). Finished chunks are in [chunks-done.md](chunks-done.md).

## Areas

Each area has a row here and its own file in [build-order/](build-order). The status words and when to change a cell are in [Status](../workflow/build-order.md#status). A cell says where the area stands now and what is next, in one line, and is replaced, not added to. Build is Step 4: its chunks are in [Chunks](#chunks), and then in [chunks-done.md](chunks-done.md).

| Area | Stories | Frames | Architecture | Build |
| --- | --- | --- | --- | --- |
| [App](build-order/app.md) | Done 2026-11-04; APP-46 first-run setup added 2026-11-29 | Done 2026-11-04; APP-46's frames accepted 2026-11-29 (D-DS-185); the Nebula look approved on four key screens 2026-12-05 (D-DS-200) and built in CH-83 | Done 2026-11-03 | In progress 2026-12-13: CH-96 test data split done; next CH-94 on a Mac, with CH-82's launch posts open |
| [Uplink](build-order/uplink.md) | Done 2026-11-26, with the importance order (GM-14, GM-15, GM-36, GM-42, GM-43) | Done 2026-11-26, with the importance frames; the other checklist frames take the row icons later | Done 2026-11-26, with the importance order (D-GM-197 to D-GM-203) | Done 2026-12-13: CH-80 count what matters; next none planned |
| [Downlink](build-order/downlink.md) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-04 | Done 2026-12-09: CH-89 legal fixes; next none planned |
| [Crosslink](build-order/crosslink.md) | Done 2026-12-14: PW-01 to PW-24 read by Ken | Done 2026-12-14: 36 frames approved by Ken | Done 2026-12-15: architecture, data model, threat model, test data, CH-97 to CH-103 | Not started: next CH-97 |

## Chunks

What is left to build or check, by where it stands. A finished chunk moves to [chunks-done.md](chunks-done.md), with what it delivered. The detail is in [decisions](decisions/) and the frames. Each group's meaning is in [Status](../workflow/build-order.md#status).

### In progress

| Chunk | Title | Stories | Area | What it builds | Likely new libraries | Status | Detail |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CH-82 | Launch posts | none | App | Where to post and what each post says, researched first (Q-162), then posted by Ken. | None | In progress | After CH-53. |

### Waiting

None.

### Not started

In build order: the top row is next. The scope lists behind a row are in its area's file, under Chunk notes.

| Chunk | Title | Stories | Area | What it builds | Likely new libraries | Status | Detail |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CH-94 | macOS on a Mac | APP-34, APP-39 | App | The desktop checklist and keychain on a real Mac, the title bar (Q-154), Solid panels (Q-168), and the steps to allow an app that is not notarized (D-APP-175), checked against a released Mac app. | None | Not started | After CH-95; waits on a Mac. |
| CH-71 | Flatpak on Flathub | none | App | Freeorbit on Flathub: a Flatpak manifest, its permissions kept to what the app uses, and Flathub's updates in place of the app's (D-APP-169). | None | Not started | After CH-53's first public release; Flathub's review needs the public source. |
| 36 | Community looks and themes | APP-40 to APP-43 | App | Community looks and themes: find, install, update, remove, and make one, as checked data (D-APP-128). | None | Not started | After CH-53; waits on the community format (Q-044, Q-046, Q-078). |
| CH-97 | Crosslink start | PW-01 to PW-04, PW-11 | Crosslink | The plugin, its manifest and store, sources, the overview, and Prepare: managers, setup, and where codes go, with their shipped data; the catalog's Coming later (Q-070). | None | Not started | After Crosslink's Step 3 (D-PW-024). |
| CH-98 | Crosslink export and import | PW-05 to PW-08 | Crosslink | The export reader for every shape, shared-password groups, limits and fuzzing, and the export, import, and check guides. | csv, zeroize (D-PW-017, D-PW-018) | Not started | After CH-97. |
| CH-99 | Crosslink passkeys and deleting the export | PW-09, PW-10 | Crosslink | Passkey steps, and core's checked DeleteFile step with the file's id and time kept at the pick (D-PW-022). | None | Not started | After CH-98. |
| CH-100 | Crosslink two-factor codes | PW-12, PW-13 | Crosslink | The batch move's counts, and the site-by-site list of accounts. | None | Not started | After CH-99. |
| CH-101 | Crosslink clean up | PW-14 to PW-17 | Crosslink | What stays behind, sites signed in with another account, removing from a browser, and ending the old clouds, with their gates. | None | Not started | After CH-100. |
| CH-102 | Crosslink Strengthen | PW-18 to PW-20, PW-22, PW-23 | Crosslink | The site list in order, its tasks, the important-sites importer and data (D-PW-019), and newer exports. | None | Not started | After CH-101. |
| CH-103 | Crosslink close accounts, Downlink, and the assistant | PW-21, PW-24 | Crosslink | Closing accounts, the hand-over of sites to Downlink as services (D-PW-020), and the step topic with AI on. | None | Not started | After CH-102. |

## Area details

Each area's chunk notes are in its own file in [build-order/](build-order): [App](build-order/app.md), [Uplink](build-order/uplink.md), and [Downlink](build-order/downlink.md). A new area gets its file at its Step 1.
