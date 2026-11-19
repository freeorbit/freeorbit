# Build order

The order every area's stories are built in, chunk by chunk. The status tables come first: [Areas](#areas), then [Chunks](#chunks). To work on a chunk, read those and its area's file in [build-order/](build-order), not the whole set. Its open questions are in [open-questions.md](open-questions.md).

- **How it is made:** the words, the status rules, and how an area's order is made and updated are in [build-order.md](../workflow/build-order.md).
- **Elsewhere:** other words are in [the docs index](../README.md#words-we-use). Story IDs are from [app stories](../app/user-stories.md) and each plugin's stories, such as [Gmail stories](../plugins/uplink/user-stories.md). How to run the checks is in [development.md](../workflow/development.md). Finished chunks are in [chunks-done.md](chunks-done.md).

## Areas

Each area has a row here and its own file in [build-order/](build-order). The status words and when to change a cell are in [Status](../workflow/build-order.md#status). Build is Step 4: its chunks are in [Chunks](#chunks), and then in [chunks-done.md](chunks-done.md).

| Area | Stories | Frames | Architecture | Build |
| --- | --- | --- | --- | --- |
| [App](build-order/app.md) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-03 | In progress 2026-11-19: 37r done; 36 and 19j still to come |
| [Uplink](build-order/uplink.md) | Done 2026-11-13, with the Guides tab | Done 2026-11-13, with the Guides tab | Done 2026-11-13, with the Guides tab | Not started 2026-11-19: 37q done: checklist search; 37o next |
| [Downlink](build-order/downlink.md) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-04 | In progress 2026-11-16: 38h3 done: assistant placeholders |

## Chunks

What is left to build or check, by where it stands. A finished chunk moves to [chunks-done.md](chunks-done.md), with what it delivered. The detail is in [decisions](decisions/) and the frames. Each group's meaning is in [Status](../workflow/build-order.md#status).

### In progress

| Chunk | Stories | Area | What it builds | Likely new libraries | Status | Detail |
| --- | --- | --- | --- | --- | --- | --- |

### Waiting

None.

### Not started

In build order: the top row is next. The scope lists behind a row are in its area's file, under Chunk notes.

| Chunk | Stories | Area | What it builds | Likely new libraries | Status | Detail |
| --- | --- | --- | --- | --- | --- | --- |
| 37o. Several Takeout archives | GM-01 | Uplink | Takeout splits a big export into several files, mail and contacts apart: Prepare takes all of them as one archive. | None | Not started | After 37n. Stories, frames, and the design first. |
| 37p. Scan and Tell speed | none | Uplink, App | PERF-028 (each pause check queries the app database), PERF-029 (the chat's first words wait in the 150 ms gather), PERF-030 (the Tell tab re-reads every contact on any write), and the rest of the speed findings: PERF-009 to PERF-014, PERF-020, PERF-021; each measured first. | None | Not started | After 37o, or sooner if a run shows it. |
| 37t. Uplink backend tidy | none | Uplink | Review findings MOD-203, MOD-229, MOD-228, UI-016, MOD-209, MOD-204, MOD-201, MOD-041, MOD-173, MOD-179, NAME-016: repeated queries and long functions in the backend. | None | Not started | Ken's triage, 2026-11-19. |
| 37u. UI component splits | none | Uplink, Downlink, App | Review findings MOD-206, MOD-231, MOD-218, MOD-205, MOD-202, MOD-194, MOD-190, MOD-054, MOD-042, MOD-110, MOD-046, MOD-153, MOD-174: components over 100 lines, and copied wording and rules. | None | Not started | Ken's triage, 2026-11-19. Screens must not change. |
| 37v. Client, core, and Downlink drift | none | App, Downlink | Review findings TYPES-002, TEST-046, MOD-185, MOD-230, MOD-186, NAME-004, MOD-207: two copies of one thing, pinned or merged. | None | Not started | Ken's triage, 2026-11-19. |
| 37w. Test-data tool tidy | none | App | Review findings MOD-214, NAME-014, MOD-051. | None | Not started | Ken's triage, 2026-11-19. |
| 37x. Spend cap, proposal wording, dependencies | GM-37 | Uplink, App | SEC-098 (pass the remaining cap into the web task, bound web_fetch's page size), ARCH-008 (the plugin sends its proposal wording), DEP-010 (a dependency pass). | None | Not started | Ken's triage, 2026-11-19. |
| 36. Looks and themes | APP-26, APP-39 to APP-43 | App | Looks over themes: Breeze first, community looks and themes, and the theme format and check. | None | Not started | Blocked: waits on Step 2 frames and Step 3 architecture for APP-39 to APP-43. |
| 19j. Update host | APP-38 | App | Copies a release to the update host, feed last, and sets the update address and key. | None | Not started | Blocked: waits on the host and the repo going public. Last. |

## Area details

Each area's History, its "Why this order", and its map are in its own file in [build-order/](build-order): [App](build-order/app.md), [Uplink](build-order/uplink.md), and [Downlink](build-order/downlink.md). A new area gets its file at its Step 1.
