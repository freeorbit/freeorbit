# Approach

Dealphabet is built in four steps. The same four steps apply to the app as a whole and again to each plugin. Finish a step before starting the next one for that area.

## The four steps

### Step 1. User stories and flows

Who the user is, what they are trying to finish, and the path they take. Written as stories with acceptance criteria and as mermaid flows. No screens yet, and no tech stack.

### Step 2. Design frames

Screens and interaction for the stories from Step 1. Each screen is an HTML frame in [docs/design/frames](../design/frames), rendered to a PNG that Ken reviews. See [frames.md](../design/frames.md). Design follows the stories. It does not invent a new journey.

### Step 3. Architecture

Where code lives, how a plugin is loaded, how the frontend and backend of a plugin talk, and the tech stack. Open questions from Step 1 get answered here, or get an explicit "still open" with a reason.

### Step 4. Implementation

Build what Step 2 and Step 3 describe. Stories are the acceptance check. Before building a chunk, and again while building it, check the stories against the frames. See [Check stories against frames](#check-stories-against-frames).

## Per plugin

Each plugin repeats the four steps on its own:

1. Stories and flows for that plugin's journey.
2. Design frames for that plugin's UI.
3. Plugin architecture: frontend, backend, and how it uses app services (storage, accounts, permissions, optional AI). Step 3 also adds the plugin's `test-data-rules.md` and `test-data.md`, drafted by the blind data agent from the stories and flows only. See [test-data.md](test-data.md).
4. Implementation. Each chunk builds the test data its stories need in `tools/testdata`, from that spec, and tests against what the tool writes.

A plugin is not started at Step 3 because the app reached Step 3. The plugin has its own Step 1.

## Steps can be revisited

The frames in [docs/design/frames](../design/frames) are a first pass. They are simpler than the product will be, and they change as the requirements and the understanding grow. How a redraw is judged is in [design choices](../design/choices.md).

Step 2 can be reopened after Step 3 or Step 4. A return to Step 2 is followed by updating Step 3 and Step 4 for what changed. The old frames and the old architecture are not final.

The same loop applies to the app and to each plugin on its own. Revising one plugin does not reopen another plugin's steps.

When a frame, story, or architecture note changes, update the matching doc in the same pass. That is the screen list, [frames.md](../design/frames.md) if the file layout changes, and [decisions.md](../decisions.md) only when something is actually agreed.

## Check stories against frames

Stories and frames drift apart as both grow. Each chunk checks them in both directions, at its start and again while the screen is built and compared to its frame:

- A story or acceptance line with no frame showing it. For example, GM-15 lets the user reorder, but no frame showed how.
- A frame element with no story behind it. For example, a button, filter, count, or state that no acceptance line asks for.
- A frame and a story that disagree, in wording, order, or behavior.
- A flow step with no screen, or a screen no flow reaches.
- The AI-off path. Every story works with the assistant off, so its frame has to show that state too.

When the check finds a drift, stop the part of the chunk that depends on it. Tell Ken what drifted, with the story ID and the frame name, and ask how to close it. Suggest one fix and say why: draw a frame, change the story, or drop the element. Do not settle it by building a guess. Work that does not depend on it can go on.

Log the open drift in the area's `open-questions.md` until Ken answers. Once he answers, the fix goes back through Step 1 or Step 2, then the chunk continues.

## What to do with an idea that arrives early

If a tech choice, a library, or a behavior shows up during Step 1 or Step 2, write it in the relevant `open-questions.md`. Do not treat it as decided. Agreed decisions go in [decisions.md](../decisions.md).

## Status

| Area | Step 1 stories and flows | Step 2 design frames | Step 3 architecture | Step 4 implementation |
| --- | --- | --- | --- | --- |
| App | Done (2026-10-27). Reopened 2026-10-28 for APP-23, step help as an app piece any plugin fills. Accepted 2026-10-28. Reopened 2026-10-29 for APP-24, a guide document any plugin fills. Accepted 2026-10-29. | Reopened 2026-10-27. Direction in [design/direction.md](../design/direction.md). Frames in Lunacy redrawn 2026-10-27, awaiting review. Appearance (APP-22) added to `app-settings` 2026-10-28. On 2026-10-29 Lunacy was replaced by HTML frames in [design/frames/app](../design/frames/app), and all nine frames were redrawn from the Lunacy copies with no change in content. Ken accepted them the same day. | Done (2026-10-27). [app/architecture.md](../app/architecture.md) and [app/project-structure.md](../app/project-structure.md). | In progress. Chunks 1 to 10 are done. Chunk 7 awaits review. The order is in [build-order.md](build-order.md). |
| Plugin: De-Google Gmail | Reopened 2026-10-28 for choosing a provider. GM-03, GM-04, and GM-05 are a list of offerings and an explicit pick, with optional suggested prompts. The Takeout rewording of GM-01, GM-02, GM-21, and GM-25 was accepted 2026-10-28. Reopened again 2026-10-28 for Accounts help. GM-13, GM-14, and GM-15 explain their own step. GM-16 keeps the catalog, which updates with the plugin (APP-05). GM-31 lets the user write their own link and steps on any service, kept on this machine, with "Use our guide" to revert. Ken accepted the Accounts help design 2026-10-28. Every other step story then gained a line on what its help says (APP-23). Ken accepted that wording and the frames 2026-10-28. Reopened the same day for the scan. GM-13 finds an organization from headers, including mail the user sent, and GM-32 lets the user add a service with no mail left. Ken accepted that wording 2026-10-28. Ken accepted `gm-accounts-scan` on 2026-10-29. Reopened 2026-10-29 for categorization and guides. A catalog hit names the service, attaches the guide, and sets the category. Kind rules only suggest a category on a miss. The open service shows the domains and addresses seen in the archive. Guides are sections (APP-24), or one pasted note (GM-31). GM-29 returns a proposal the user can save. Ken accepted that wording 2026-10-29. | Reopened 2026-10-27. Direction in [design/direction.md](../design/direction.md). Frames in Lunacy redrawn 2026-10-27, awaiting review. `gm-prepare` and `gm-prepare-ai` redrawn 2026-10-28 for the revised stories, awaiting review. Accounts help drawn 2026-10-28: `gm-accounts` and `gm-accounts-ai` gained the help strip, and `gm-accounts-no-guide`, `gm-accounts-help-hidden`, and `gm-accounts-own-guide` are new. Awaiting review. Ken accepted `gm-accounts-scan` on 2026-10-29. Step help added 2026-10-28 to the three overview frames, `gm-prepare`, `gm-prepare-ai`, `gm-move`, `gm-finish`, and `gm-confirm-retire`. Ken accepted them the same day. `gm-accounts`, `gm-accounts-no-guide`, `gm-accounts-help-hidden`, `gm-accounts-own-guide`, and `gm-accounts-ai` redrawn 2026-10-29 for guide sections, the pasted note, and the assistant proposal. Ken accepted them the same day. `gm-accounts-reorder` drawn 2026-10-29 for reordering and the category menu, and `gm-accounts` gained the Reorder button. Ken accepted them the same day. The bordered groups, the add link, `gm-accounts-added`, and `gm-confirm-remove-service` drawn 2026-10-29 for chunk 11, and the other Accounts lists redrawn to match. Ken accepted them the same day. For chunk 12 on 2026-10-29, "2 tips" became "2 steps", the facts line gained the kinds, and `gm-accounts-edit-guide` was drawn. Ken accepted it the same day, and `gm-accounts-own-guide` gained a line saying the guide is the user's. On 2026-10-29 Lunacy was replaced by HTML frames in [design/frames/degoogle-gmail](../design/frames/degoogle-gmail), and all eighteen frames were redrawn from the Lunacy copies. Ken accepted them the same day, and the older list header on `gm-accounts-help-hidden`, `gm-accounts-no-guide`, and `gm-accounts-own-guide`, the chip on `gm-accounts-own-guide`, and the Save button on `gm-accounts-ai` were brought in line with `screens.md`. | Done (2026-10-27). The provider note and the Takeout job note in [architecture.md](../plugins/degoogle-gmail/architecture.md) were updated 2026-10-28. Test data [rules](../plugins/degoogle-gmail/test-data-rules.md) reviewed 2026-10-28. The [spec](../plugins/degoogle-gmail/test-data.md) was refreshed against them the same day and awaits review. Its scan sections were refreshed again for the accepted GM-13, GM-27, GM-28, and GM-32. Ken accepted that refresh's proposed rules the same day. The spec itself still awaits review. Its provider, own-domain, and assistant sections were refreshed again for the revised stories, and their proposed rules were accepted, except one. The architecture was brought in line with the accepted categorization and guide wording on 2026-10-29. Ken accepted that refresh's proposed rules the same day. For chunk 12 the same day, the architecture gained steps, `own_guide` with a fingerprint of our sections, the opener, and the export layout. The test data gained D20 and its fixtures, and Ken accepted its 18 proposed rules. | In progress. Chunk 7 was rebuilt 2026-10-28 as the provider list and pick, awaiting review. Chunk 8, the Takeout archive and the job runner, was built 2026-10-28. Chunk 9, the header scan and step help, was built 2026-10-29. Chunk 10, categories and the suggested order, was built 2026-10-29, with reorder mode and the category menu from `gm-accounts-reorder`. Chunk 11 was built 2026-10-29: status, counts, and filters, the bordered groups that collapse, adding and removing a service by name, and the export in advanced mode. Chunk 12, the service guide, was built 2026-10-29. Chunks 13 to 20 are not started. The order is in [build-order.md](build-order.md). |

Update this table when a step starts or finishes. Keep [the docs index](../README.md) in step with it.
