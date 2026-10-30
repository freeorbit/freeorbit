# Design choices

Working choices for the design frames. Ken is not a designer. The agent proposes the layout. Ken judges whether the screen is understandable, not type, spacing, or color.

These are not a finished brand. Changing one is a row in [decisions.md](../decisions.md). How a screen looks (type, color, icons, states, accessibility) is in [conventions.md](conventions.md).

## How a revision works

- Start from the story the screen fails. If no story is failing, do not add decoration.
- Change one pattern, then update the frames that use it. Do not restyle every screen one by one.
- A loop is: adjust the stories if the job changed, redraw the affected frames, update the screen index, then update architecture and implementation only for what those frames changed.
- The review question is "can I tell what is going on, and what I can do here?"

## Choices

- The window is dark, 1280 by 800, with one muted accent. The danger color is only for delete. Light is not a second copy of every frame.
- A screen may hold several actions and several blocks of information. A dashboard, a stats table, and a checklist on one screen are in bounds. Simplicity means each block has a clear job and a label. People differ on what feels simple, so do not treat "one job per screen" as the rule.
- One accent button is the action we expect most often. Other actions stay on the screen as quieter buttons. Destructive actions use the danger color.
- Reuse the small set of pieces listed in [direction.md](direction.md). A dashboard is those pieces on one screen. A new piece needs a reason.
- Everyday words on the default path. IMAP, mbox, and app passwords stay on the advanced frames.
- When a screen feels too simple, add the missing story information: a count, a table, a choice, a warning, progress, or an error. Do not add illustration or a second typeface.
- Empty, failed, and paused states belong on the frame. They are not polish for later.
- The layout follows [direction.md](direction.md): a shell sidebar, an overview dashboard per plugin, and parts that open as full pages. Reference products are only for checking a drawn frame, not for copying.

## Every size of window (APP-25)

Status: agreed 2026-10-30, with APP-25.

- The window can be from 800 by 560 up to full screen. A screen is drawn for 1280 by 800 and must still work at 800 by 560.
- One breakpoint, at about 1100 wide. Below it: the sidebar narrows, a part page's step list becomes a scrolling row above the open step, the overview's blocks stack in one column, a list sits above its detail, and the assistant panel slides over the page instead of beside it.
- Nothing has a fixed width that can push past the window. A field, a list, or a column has a maximum width and shrinks below it. Text wraps. A wide table scrolls inside its box.
- The page scrolls when it is taller than the window. The sidebar does not scroll with it.
- The rules live once, in the ui-kit and in `frame.css`. A plugin page uses those pieces and does not add its own breakpoints.
- Every frame is rendered at both sizes. Ken reviews the wide one. The agent reads both and fixes anything that clips or overflows before handing it over.

## Not a wizard

The app, and each plugin, is a place a person can move around in. They may leave a part, come back, and change an earlier choice without finishing a sequence first.

- Do not lay a screen out as only the next step.
- Put the other actions that belong there on the screen: status, a list, a choice, a way back. More elements are in bounds when each one has a label.
- Suggested next, not next-only. One block or action can be marked as the suggested next one. The rest stay on screen. A part that cannot start yet says what it needs instead of being hidden.
- A destructive confirmation can still be its own screen, with the consequence written on it.

Step 2, Step 3, and Step 4 can be repeated. See [approach.md](../process/approach.md).
