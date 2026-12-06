# Build order

The order every area's stories are built in, chunk by chunk. The status tables come first: [Areas](#areas), then [Chunks](#chunks). To work on a chunk, read those and its area's file in [build-order/](build-order), not the whole set. Its open questions are in [open-questions.md](open-questions.md).

- **How it is made:** the words, the status rules, and how an area's order is made and updated are in [build-order.md](../workflow/build-order.md).
- **Elsewhere:** other words are in [the docs index](../README.md#words-we-use). Story IDs are from [app stories](../app/user-stories.md) and each plugin's stories, such as [Gmail stories](../plugins/uplink/user-stories.md). How to run the checks is in [development.md](../workflow/development.md). Finished chunks are in [chunks-done.md](chunks-done.md).

## Areas

Each area has a row here and its own file in [build-order/](build-order). The status words and when to change a cell are in [Status](../workflow/build-order.md#status). A cell says where the area stands now and what is next, in one line, and is replaced, not added to. Build is Step 4: its chunks are in [Chunks](#chunks), and then in [chunks-done.md](chunks-done.md).

| Area | Stories | Frames | Architecture | Build |
| --- | --- | --- | --- | --- |
| [App](build-order/app.md) | Done 2026-11-04; APP-46 first-run setup added 2026-11-29 | Done 2026-11-04; APP-46's frames accepted 2026-11-29 (D-DS-185); the Nebula look approved on four key screens 2026-12-05 (D-DS-200) and built in CH-83 | Done 2026-11-03 | In progress 2026-12-06: CH-85 Solid panels done; next CH-82's launch posts |
| [Uplink](build-order/uplink.md) | Done 2026-11-26, with the importance order (GM-14, GM-15, GM-36, GM-42, GM-43) | Done 2026-11-26, with the importance frames; the other checklist frames take the row icons later | Done 2026-11-26, with the importance order (D-GM-197 to D-GM-203) | Done 2026-12-03: CH-81, 90 guides; CH-80 after CH-53 |
| [Downlink](build-order/downlink.md) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-04 | In progress 2026-12-06: the legal reading done (Q-079, Q-081 resolved); next CH-89's legal fixes |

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
| CH-87 | Screen fixes | none | App, Uplink, Downlink | The frame-to-app gaps and screen faults left open (Q-167, Q-131, Q-144): fix each the user sees, redraw each frame short of the app. | None | Not started | Ken, open-questions-dec, 2026-12-06. Starts with a chunk-start page. |
| CH-88 | Test data refresh | none | App, Uplink | Spam, Trash, and flags in the Takeout generator (Q-054), GT21 in DS-GM-40 (Q-150), and the three frame moments in scenarios (Q-155). | None | Not started | After CH-87 (Ken, open-questions-dec, 2026-12-06). |
| CH-89 | Legal fixes | DR-07, DR-09, DR-11, DR-12, DR-13 | Downlink | The legal reading's fixes: the GDPR ID pause, the post due date, fuller access and erasure letters, the ID reply by method, the UK s.164A reminder, language notes, and the law-file data (D-DR-074 to D-DR-083). | None | Not started | Before stable 0.2.0 (D-DR-082). The fixes and their sources are in [legal-reading.md](../research/legal-reading.md). |
| CH-80 | Count what matters | GM-16, GM-35 | Uplink | The no-guide nudge and "to find" count only key categories and lead with coverage; rows with an unsubscribe link are not gaps (D-GM-228). | None | Not started | After CH-53 (D-GM-232). Story change first (Step 1), then frames. |
| CH-70 | AUR package | none | App | Freeorbit in the AUR, built from the release source, with the AUR's updates in place of the app's (D-APP-152). | None | Not started | After CH-53's first public release. |
| CH-71 | Flatpak on Flathub | none | App | Freeorbit on Flathub: a Flatpak manifest, its permissions kept to what the app uses, and Flathub's updates in place of the app's (D-APP-152). | None | Not started | After CH-53's first public release; Flathub's review needs the public source. |
| 36 | Community looks and themes | APP-40 to APP-43 | App | Community looks and themes: find, install, update, remove, and make one, as checked data (D-APP-128). | None | Not started | After CH-53; waits on the community format (Q-044, Q-046, Q-078). |

## Area details

Each area's chunk notes are in its own file in [build-order/](build-order): [App](build-order/app.md), [Uplink](build-order/uplink.md), and [Downlink](build-order/downlink.md). A new area gets its file at its Step 1.
