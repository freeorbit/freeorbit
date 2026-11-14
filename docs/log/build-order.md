# Build order

The order every area's stories are built in, chunk by chunk. The status tables come first: [Areas](#areas), then [Chunks](#chunks). To work on a chunk, read those and its area's file in [build-order/](build-order), not the whole set. Its open questions are in [open-questions.md](open-questions.md).

- **How it is made:** the words, the status rules, and how an area's order is made and updated are in [build-order.md](../workflow/build-order.md).
- **Elsewhere:** other words are in [the docs index](../README.md#words-we-use). Story IDs are from [app stories](../app/user-stories.md) and each plugin's stories, such as [Gmail stories](../plugins/uplink/user-stories.md). How to run the checks is in [development.md](../workflow/development.md). Finished chunks are in [chunks-done.md](chunks-done.md).

## Areas

Each area has a row here and its own file in [build-order/](build-order). The status words and when to change a cell are in [Status](../workflow/build-order.md#status). Build is Step 4: its chunks are in [Chunks](#chunks), and then in [chunks-done.md](chunks-done.md).

| Area | Stories | Frames | Architecture | Build |
| --- | --- | --- | --- | --- |
| [App](build-order/app.md) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-03 | Not started 2026-11-15: 38g done, test data tagged (#167); 38m moves it to kit v0.69; 38i is after 38j; 19j waits on the update host |
| [Uplink](build-order/uplink.md) | Done 2026-11-13, with the Guides tab | Done 2026-11-13, with the Guides tab | Done 2026-11-13, with the Guides tab | Not started 2026-11-15: test-data redo done; 38l and 38l2 move it to kit v0.69, then 38j, then 37a to 37d |
| [Downlink](build-order/downlink.md) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-04 | Not started 2026-11-15: 38h done; 38k and 38k2 move it to kit v0.69 next; 38h2 and 38h3 after 38i |

## Chunks

What is left to build or check, by where it stands. A finished chunk moves to [chunks-done.md](chunks-done.md), with what it delivered. The detail is in [decisions](decisions/) and the frames. Each group's meaning is in [Status](../workflow/build-order.md#status).

### In progress

None.

### Waiting

None.

### Not started

In build order: the top row is next. The scope lists behind a row are in its area's file, under Chunk notes.

| Chunk | Stories | Area | What it builds | Likely new libraries | Status | Detail |
| --- | --- | --- | --- | --- | --- | --- |
| 38k. Downlink: tests cite lines | none | Downlink | Each test that cites a check ID cites its acceptance line, walks go to a proof table, and the 80 check rows leave. | None | Not started | Next. Starts with a pilot on `ask` and `prepare`. [Scope](build-order/downlink.md#38k). |
| 38k2. Downlink: risk, budgets, Types | none | Downlink | Risk on the lines that are high, two shared fixture rows, and a Type on each of 108 rules. | None | Not started | After 38k. [Scope](build-order/downlink.md#38k2). |
| 38l. Uplink: tests cite lines | none | Uplink | The same for Uplink's 86 cited check IDs and 98 check rows. | None | Not started | After 38k2. [Scope](build-order/uplink.md#38l). |
| 38l2. Uplink: risk, budgets, Types | none | Uplink | The same for Uplink's 19 stories and 147 rules, then `testdata.untagged` set to fail. | None | Not started | After 38l. [Scope](build-order/uplink.md#38l2). |
| 38m. App: lines, risk, budgets | none | App | Proof rows for the App's four walks, risk on the lines that are high, and one shared fixture row. | None | Not started | After 38l2. [Scope](build-order/app.md#38m). |
| 38j. Uplink: story-check answers | GM-01, GM-03, GM-04, GM-07, GM-12, GM-13, GM-15, GM-16, GM-19 to GM-21, GM-23, GM-26, GM-27 to GM-30, GM-33 | Uplink | The lines 38a and 38c added, and the gaps 38c to 38e3's data showed. | None | Not started | After 38m. [Scope](build-order/uplink.md#38j). |
| 38i. App: story-check answers | APP-01, APP-07, APP-11, APP-13, APP-14, APP-18, APP-21, APP-24, APP-37 | App | The lines 38a added, and the App scenarios and stand-ins these stories need. | None | Not started | After 38j. [Scope](build-order/app.md#38i). |
| 38h2. Downlink: re-draft after a move | DR-02, DR-07 | Downlink | Unsent letters re-drafted when where I live changes, and the by-hand letter and reminder. | None | Not started | After 38i. [Scope](build-order/downlink.md#38h2). |
| 38h3. Downlink: assistant placeholders | DR-18 to DR-20 | Downlink | Personal details go to the assistant as placeholders and come back filled in. | None | Not started | After 38h2. [Scope](build-order/downlink.md#38h3). |
| 37a. Claude in core | APP-44 | App | Claude in core and Settings: the key, Connect, spend by month, and the web task plugins call, with a Claude stand-in. | None: plain HTTPS with reqwest | Not started | After 38i. Starts with one real call to check the web tools and the search fee. |
| 37b. Guides tab | GM-35 to GM-38, GM-40, GM-16, GM-29 | Uplink | The Guides tab: Find new, runs with a cap, found guides, and Review with the editor. | None | Not started | After 37a. GM-29 gains GM-37's domain and drop rules (D-GM-083). |
| 37c. Check existing | GM-39 | Uplink | Check existing: stale and flagged guides. | None | Not started | After 37b. |
| 37d. Shipped catalog | GM-41 | Uplink | Add to shipped catalog, the catalog tool's removal, and the Reorder icon. | None | Not started | After 37b. |
| 36. Looks and themes | APP-26, APP-39 to APP-43 | App | Looks over themes: Breeze first, community looks and themes, and the theme format and check. | None | Not started | Blocked: waits on Step 2 frames and Step 3 architecture for APP-39 to APP-43. |
| 19j. Update host | APP-38 | App | Copies a release to the update host, feed last, and sets the update address and key. | None | Not started | Blocked: waits on the host and the repo going public. Last. |

## Area details

Each area's History, its "Why this order", and its map are in its own file in [build-order/](build-order): [App](build-order/app.md), [Uplink](build-order/uplink.md), and [Downlink](build-order/downlink.md). A new area gets its file at its Step 1.
