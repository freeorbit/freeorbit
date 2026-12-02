# Build order

The order every area's stories are built in, chunk by chunk. The status tables come first: [Areas](#areas), then [Chunks](#chunks). To work on a chunk, read those and its area's file in [build-order/](build-order), not the whole set. Its open questions are in [open-questions.md](open-questions.md).

- **How it is made:** the words, the status rules, and how an area's order is made and updated are in [build-order.md](../workflow/build-order.md).
- **Elsewhere:** other words are in [the docs index](../README.md#words-we-use). Story IDs are from [app stories](../app/user-stories.md) and each plugin's stories, such as [Gmail stories](../plugins/uplink/user-stories.md). How to run the checks is in [development.md](../workflow/development.md). Finished chunks are in [chunks-done.md](chunks-done.md).

## Areas

Each area has a row here and its own file in [build-order/](build-order). The status words and when to change a cell are in [Status](../workflow/build-order.md#status). A cell says where the area stands now and what is next, in one line, and is replaced, not added to. Build is Step 4: its chunks are in [Chunks](#chunks), and then in [chunks-done.md](chunks-done.md).

| Area | Stories | Frames | Architecture | Build |
| --- | --- | --- | --- | --- |
| [App](build-order/app.md) | Done 2026-11-04; APP-46 first-run setup added 2026-11-29 | Done 2026-11-04; APP-46's frames accepted 2026-11-29 (D-DS-185) | Done 2026-11-03 | Done 2026-12-02: CH-75, the review backlog's shared UI styles; next CH-76 and CH-77, then CH-53, going public |
| [Uplink](build-order/uplink.md) | Done 2026-11-26, with the importance order (GM-14, GM-15, GM-36, GM-42, GM-43) | Done 2026-11-26, with the importance frames; the other checklist frames take the row icons later | Done 2026-11-26, with the importance order (D-GM-197 to D-GM-203) | Done 2026-11-29: CH-66, steady progress; GT21 waits on Q-150 |
| [Downlink](build-order/downlink.md) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-04 | In progress 2026-11-21: 38u done; nothing left in the table |

## Chunks

What is left to build or check, by where it stands. A finished chunk moves to [chunks-done.md](chunks-done.md), with what it delivered. The detail is in [decisions](decisions/) and the frames. Each group's meaning is in [Status](../workflow/build-order.md#status).

### In progress

| Chunk | Title | Stories | Area | What it builds | Likely new libraries | Status | Detail |
| --- | --- | --- | --- | --- | --- | --- | --- |

### Waiting

None.

### Not started

In build order: the top row is next. The scope lists behind a row are in its area's file, under Chunk notes.

| Chunk | Title | Stories | Area | What it builds | Likely new libraries | Status | Detail |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CH-76 | Review: backend duplication | none | App, Uplink, Downlink | The review backlog's backend duplication: MOD-383, MOD-377, MOD-345, MOD-346, MOD-316, MOD-315, MOD-289, MOD-288, MOD-274, MOD-271, MOD-266, PERF-045; from CH-75's deep review SEC-125, SEC-126, SEC-127, PERF-099, PERF-100, MOD-396, MOD-397, MOD-398, and the age 0.13 bump that closes DEP-008 and DEP-027. | None | Not started | After CH-75. |
| CH-77 | Review: UI logic and names | none | App, Uplink, Downlink | The review backlog's UI logic, names, and redraws: MOD-375, MOD-373, ARCH-014, MOD-325, MOD-324, MOD-311, MOD-262, NAME-024, NAME-023, NAME-020, PERF-081, PERF-080, PERF-068, PERF-070; from CH-75's deep review PERF-101, PERF-102, UI-055, MOD-395, ERR-100. | None | Not started | After CH-76, before CH-53. Ends with the deep screen run deferred from CH-75 (Ken, 2026-12-02). |
| CH-53 | Go public | none | App | The repo made public with private vulnerability reporting turned on, and the launch posts. | None | Not started | CH-47 to CH-52 and 19j are done. Q-056's real update test follows it, once two final releases are public. |
| CH-70 | AUR package | none | App | Freeorbit in the AUR, built from the release source, with the AUR's updates in place of the app's (D-APP-152). | None | Not started | After CH-53's first public release. |
| CH-71 | Flatpak on Flathub | none | App | Freeorbit on Flathub: a Flatpak manifest, its permissions kept to what the app uses, and Flathub's updates in place of the app's (D-APP-152). | None | Not started | After CH-53's first public release; Flathub's review needs the public source. |
| 36 | Community looks and themes | APP-40 to APP-43 | App | Community looks and themes: find, install, update, remove, and make one, as checked data (D-APP-128). | None | Not started | After CH-53; waits on the community format (Q-044, Q-046, Q-078). |

## Area details

Each area's chunk notes are in its own file in [build-order/](build-order): [App](build-order/app.md), [Uplink](build-order/uplink.md), and [Downlink](build-order/downlink.md). A new area gets its file at its Step 1.
