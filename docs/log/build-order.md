# Build order

The order every area's stories are built in, chunk by chunk. The status tables come first: [Areas](#areas), then [Chunks](#chunks). To work on a chunk, read those and its area's file in [build-order/](build-order), not the whole set. Its open questions are in [open-questions.md](open-questions.md).

- **How it is made:** the words, the status rules, and how an area's order is made and updated are in [build-order.md](../workflow/build-order.md).
- **Elsewhere:** other words are in [the docs index](../README.md#words-we-use). Story IDs are from [app stories](../app/user-stories.md) and each plugin's stories, such as [Gmail stories](../plugins/uplink/user-stories.md). How to run the checks is in [development.md](../workflow/development.md). Finished chunks are in [chunks-done.md](chunks-done.md).

## Areas

Each area has a row here and its own file in [build-order/](build-order). The status words and when to change a cell are in [Status](../workflow/build-order.md#status). Build is Step 4: its chunks are in [Chunks](#chunks), and then in [chunks-done.md](chunks-done.md).

| Area | Stories | Frames | Architecture | Build |
| --- | --- | --- | --- | --- |
| [App](build-order/app.md) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-03 | In progress 2026-11-16: 37a done; 36 and 19j still to come |
| [Uplink](build-order/uplink.md) | Done 2026-11-13, with the Guides tab | Done 2026-11-13, with the Guides tab | Done 2026-11-13, with the Guides tab | Not started 2026-11-17: 37d done: Add to shipped catalog in a developer build, the catalog tool removed; 37f next |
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
| 37f. Screen fixes | none | App, Uplink, Downlink | Fixes the 28 screens left open by 37a's deep run: clipped panel bottoms on Downlink requests, Uplink Move and Finish states and wording, Settings groups and Updates, and model-partial (Q-137). `wf screens scope --names open` lists them. | None | Not started | After 37d. The designer settles each drift first; ends with a deep screen run. |
| 37m. Performance fixes | none | App, Uplink, Downlink | Fixes the performance reviews' accepted findings, PERF-001 to PERF-008, PERF-012, PERF-013, PERF-015 to PERF-019, MOD-221, and ERR-068: commands off the main thread, saves and checkpoints in one transaction, scan progress reported in batches, Gmail's read paged with a pause check, smaller scan status replies, events over polling for the chat, borrowed header lines, company names folded once, a contact summary over the full list, the watch reading from its last UID, throttled progress writes, the update check off the async runtime, one service's guide read by organization, and one Guides view. | None | Not started | After 37f. PERF-009 to PERF-011, PERF-014, PERF-020, and PERF-021 are deferred. |
| 36. Looks and themes | APP-26, APP-39 to APP-43 | App | Looks over themes: Breeze first, community looks and themes, and the theme format and check. | None | Not started | Blocked: waits on Step 2 frames and Step 3 architecture for APP-39 to APP-43. |
| 19j. Update host | APP-38 | App | Copies a release to the update host, feed last, and sets the update address and key. | None | Not started | Blocked: waits on the host and the repo going public. Last. |

## Area details

Each area's History, its "Why this order", and its map are in its own file in [build-order/](build-order): [App](build-order/app.md), [Uplink](build-order/uplink.md), and [Downlink](build-order/downlink.md). A new area gets its file at its Step 1.
