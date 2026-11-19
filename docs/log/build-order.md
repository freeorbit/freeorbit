# Build order

The order every area's stories are built in, chunk by chunk. The status tables come first: [Areas](#areas), then [Chunks](#chunks). To work on a chunk, read those and its area's file in [build-order/](build-order), not the whole set. Its open questions are in [open-questions.md](open-questions.md).

- **How it is made:** the words, the status rules, and how an area's order is made and updated are in [build-order.md](../workflow/build-order.md).
- **Elsewhere:** other words are in [the docs index](../README.md#words-we-use). Story IDs are from [app stories](../app/user-stories.md) and each plugin's stories, such as [Gmail stories](../plugins/uplink/user-stories.md). How to run the checks is in [development.md](../workflow/development.md). Finished chunks are in [chunks-done.md](chunks-done.md).

## Areas

Each area has a row here and its own file in [build-order/](build-order). The status words and when to change a cell are in [Status](../workflow/build-order.md#status). Build is Step 4: its chunks are in [Chunks](#chunks), and then in [chunks-done.md](chunks-done.md).

| Area | Stories | Frames | Architecture | Build |
| --- | --- | --- | --- | --- |
| [App](build-order/app.md) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-03 | In progress 2026-11-20: 37x done; 36 and 19j still to come |
| [Uplink](build-order/uplink.md) | Done 2026-11-13, with the Guides tab | Done 2026-11-13, with the Guides tab | Done 2026-11-13, with the Guides tab | Not started 2026-11-20: 37x done: spend cap and proposal wording; 37o next |
| [Downlink](build-order/downlink.md) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-04 | In progress 2026-11-19: 37v done: history wording held to the export |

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
| 37y. Deep-review fixes | none | Uplink, App, Downlink | The 2026-11-20 deep review's accepted findings: PERF-038 and PERF-039 (Gmail resume and per-message body fetch, High), PERF-040 to PERF-042, SEC-104, SEC-105, UI-018, UI-019, CMT-063, ERR-080, TEST-049, MOD-244 to MOD-247, NAME-019, and the remainders of ARCH-008, MOD-203, MOD-232, PERF-011. | None | Not started | Ken's triage, 2026-11-20. Measure PERF-038 to PERF-042 first. |
| 36. Looks and themes | APP-26, APP-39 to APP-43 | App | Looks over themes: Breeze first, community looks and themes, and the theme format and check. | None | Not started | Blocked: waits on Step 2 frames and Step 3 architecture for APP-39 to APP-43. |
| 19j. Update host | APP-38 | App | Copies a release to the update host, feed last, and sets the update address and key. | None | Not started | Blocked: waits on the host and the repo going public. Last. |

## Area details

Each area's History, its "Why this order", and its map are in its own file in [build-order/](build-order): [App](build-order/app.md), [Uplink](build-order/uplink.md), and [Downlink](build-order/downlink.md). A new area gets its file at its Step 1.
