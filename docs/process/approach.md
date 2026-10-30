# Approach

Dealphabet is built in four steps. The same four steps apply to the app as a whole and again to each plugin. Finish a step before starting the next one for that area.

## The four steps

### Step 1. User stories and flows

Who the user is, what they are trying to finish, and the path they take. Written as stories with acceptance criteria and as mermaid flows. No screens yet, and no tech stack.

### Step 2. Design frames

Screens and interaction for the stories from Step 1. Each screen is an HTML frame in [docs/design/frames](../design/frames), rendered to a PNG that Ken reviews. See [frames.md](../design/frames.md). Design follows the stories. It does not invent a new journey.

Every screen works at every window size from 800 by 560 up (APP-25). Each frame renders at 1280 by 800 and at 800 by 560, and both are checked before the frame is handed over. The rules are in [choices.md](../design/choices.md#every-size-of-window-app-25).

### Step 3. Architecture

Where code lives, how a plugin is loaded, how the frontend and backend of a plugin talk, and the tech stack. Open questions from Step 1 get answered here, or get an explicit "still open" with a reason. Step 3 ends by adding the area's chunks to [build-order.md](build-order.md), following its checklist.

### Step 4. Implementation

Build what Step 2 and Step 3 describe, in the order from [build-order.md](build-order.md). Stories are the acceptance check. Each chunk opens with the [chunk-start check](#chunk-start), and checks the stories against the frames again while it builds.

## Per plugin

Each plugin repeats the four steps on its own:

1. Stories and flows for that plugin's journey.
2. Design frames for that plugin's UI.
3. Plugin architecture: frontend, backend, and how it uses app services (storage, accounts, permissions, optional AI). Step 3 also adds the plugin's `test-data-rules.md` and `test-data.md`, drafted by the blind data agent from the stories and flows only. See [test-data.md](test-data.md). It ends by adding the plugin's chunks to [build-order.md](build-order.md).
4. Implementation. Each chunk builds the test data its stories need in `tools/testdata`, from that spec, and tests against what the tool writes.

A plugin is not started at Step 3 because the app reached Step 3. The plugin has its own Step 1.

## Steps can be revisited

The frames in [docs/design/frames](../design/frames) are a first pass. They are simpler than the product will be, and they change as the requirements and the understanding grow. How a redraw is judged is in [design choices](../design/choices.md).

Step 2 can be reopened after Step 3 or Step 4. A return to Step 2 is followed by updating Step 3 and Step 4 for what changed. The old frames and the old architecture are not final.

The same loop applies to the app and to each plugin on its own. Revising one plugin does not reopen another plugin's steps.

When a frame, story, or architecture note changes, update the matching doc in the same pass. That is the screen list, [frames.md](../design/frames.md) if the file layout changes, and [decisions.md](../decisions.md) only when something is actually agreed.

## Chunk start

Before anything in a chunk is built:

1. Check the stories against the frames, below.
2. Run `cargo run -p dealphabet-testdata -- stale <plugin-id> --chunks <this>,<next>`. If it lists stories, run one test-data refresh for them, following the `test-data` skill, and apply the delta.
3. Put any story added or changed since the last chunk start into the [build order](build-order.md#making-or-updating-an-areas-order): an existing chunk or a new row.
4. Ask Ken once, in one set of questions: each drift with its suggested fix, each spec edit in a line, each proposed test-data rule to accept or drop, and each change to the build order. Work that depends on none of the answers can go on.

Story edits during Steps 1 and 2 only make stories stale. They do not start the test-data designer.

## Chunk end

Before the commit proposal, run the `code-review-ledger` skill in diff mode. Ken can defer it to a later run, which then reviews every deferred chunk at once. It runs the dependency scanners and the read-only `code-reviewer` agent, writes its findings to [the ledger](../reviews/findings.md), and asks Ken once to accept, defer, or reject each new one. The rubric is [code-standards.md](code-standards.md). Ken can also ask for a full review at any time.

## Check stories against frames

Stories and frames drift apart as both grow. Each chunk checks them in both directions, at its start and again while the screen is built and compared to its frame:

- A story or acceptance line with no frame showing it. For example, GM-15 lets the user reorder, but no frame showed how.
- A frame element with no story behind it. For example, a button, filter, count, or state that no acceptance line asks for.
- A frame and a story that disagree, in wording, order, or behavior.
- A flow step with no screen, or a screen no flow reaches.
- The AI-off path. Every story works with the assistant off, so its frame has to show that state too.

When the check finds a drift, stop the part of the chunk that depends on it. Tell Ken what drifted, with the story ID and the frame name, and ask how to close it. Suggest one fix and say why: draw a frame, change the story, or drop the element. Do not settle it by building a guess. Work that does not depend on it can go on.

Log the open drift under "Open questions" in [build-order.md](build-order.md#open-questions) until Ken answers. Once he answers, the fix goes back through Step 1 or Step 2, then the chunk continues.

## What to do with an idea that arrives early

If a tech choice, a library, or a behavior shows up during Step 1 or Step 2, write it under "Open questions" in [build-order.md](build-order.md#open-questions). Do not treat it as decided. Agreed decisions go in [decisions.md](../decisions.md).

## Status

| Area | Step 1 stories and flows | Step 2 design frames | Step 3 architecture | Step 4 implementation |
| --- | --- | --- | --- | --- |
| App | Done 2026-10-29. APP-25 accepted 2026-10-30. | Accepted 2026-10-29. [Frames](../design/frames/app). | Done 2026-10-27. [Architecture](../app/architecture.md). | In progress. Chunks 1 to 12 are done. Chunk 14 added save targets to core. Chunk 17b restyled the app in the Breeze look. Chunk 21, appearance customization, is built. [Build order](build-order.md). |
| Plugin: De-Google Gmail | Accepted 2026-10-29. | Accepted 2026-10-30. [Frames](../design/frames/degoogle-gmail). | Done 2026-10-29. The [test-data spec](../plugins/degoogle-gmail/test-data.md) awaits review. | In progress. Chunks 1 to 18, 17b, and 21 are done. Chunks 19 and 20 are not started. [Build order](build-order.md). |

Status lives only in this table: the current state, the date, and a link. History stays in [decisions.md](../decisions.md). Update a cell when a step starts or finishes. [The docs index](../README.md) links here. A new doc gets an index row there, and does not get this change retold.
