# Pieces: layout

What each piece in `packages/ui-kit/src/layout/` holds, its forms, and the tokens that draw it, read from its styles on 2026-11-22. These pieces place a page's content: headers, boxes, panes, and tabs.

How a piece looks in each state is in [states.md](../states.md#the-rules), its gaps and padding in [spacing.md](../spacing.md), and what is missing in [gaps.md](../gaps.md). What each does below the breakpoint follows [the design system](../design-system.md#every-size-of-window-app-25).

## PageHeader

The top of a page. With a path it is the toolbar strip, and without one a plain header.

| Form | Parts, in order |
| --- | --- |
| Toolbar strip, when `path` is given | The path on its own line, then the title, its status, a small muted lead, and actions pushed to the right |
| Plain, with no `path` | A small accent `eyebrow`, the title, and a lead in `--font-size-lead` |

- **Room at the end.** A shell that lays something over the strip's end, as the assistant button, sets `--header-end-gap`.
- **Strip.** It sits on `--color-surface` with a `--color-border-strong` line under it, and runs out to the content's edges through the page's padding.
- **Path.** Small muted text that starts with "Freeorbit". Steps are split by a faint chevron of `--mark-size`, and each step but the last is a quiet [Link](content.md#link).
- **Title.** `--font-size-title`, strong, `--line-height-tight`, as the page's `h1`.
- **Width.** A page limits the width of what sits under the header, never of a box around the header.
- **PartHeader** is the strip for a part page: the path back to the plugin, the title, a pill, a lead, and actions.

## PageTabs

The tabs across the top of a page, with actions such as Export at the row's end.

| Part | Drawn as |
| --- | --- |
| Row | A `--color-border` line under the whole row |
| Tab | Muted body text, with an accent line under the open one |
| `note` | A count or mark after a tab's name, muted, and strong on the open tab |
| Actions | At the row's right end, and they wrap under the tabs when there is no room |

- **A look sets** `--tab-indicator`, the line's thickness (default `--border-width-strong`).
- **Keyboard.** Each tab is a `button` with `role="tab"` and `aria-selected`, reached with Tab.

## Box

The frames a page puts content in: a panel, a well, and framed rows.

| Form | For | Drawn as |
| --- | --- | --- |
| `Panel` | A card on the page | A frame in `--color-border-strong` on `--color-surface`, `--radius-large` corners, `--shadow-card` |
| `Panel tight` | A card with a long form | The same, with less padding |
| `Panel inner` | A frame set inside a panel | The same, with less padding and no shadow |
| `Inset` | A note or short list set into a panel | A `--color-tint` well with no frame, `--radius` corners |
| `Inset quiet` | An "after this step" note | The same, on `--color-shell` |
| `Rows` | A list of rows | One frame, with `--color-border` lines between rows; `plain` drops the fill |
| `Row` | One row of `Rows` | At least `--control-height` tall; `compact` has less padding; `near` sets its parts `--space-3` apart; `open` marks it selected |
| `RowText` | A row's name with one line under it | The name in `--font-weight-strong`, the line muted in `--font-size-small`; both wrap anywhere |
| `WindowedRows` | A list that can pass 500 rows (D-DS-138) | As `Rows`, with only the rows in view built<br>• It scrolls in its own box, a capped box around it, or the page<br>• Each row is measured, so a wrapped row keeps its height (D-DS-137)<br>• `reveal` scrolls a row into view, such as the selected one<br>• A list or group of 200 rows or fewer builds them all |
| `WindowedList` | A long list drawn by the page's own markup, such as a `ul` of rows with no frame (D-DS-138) | Only the rows in view are built; the page's rows keep their tags and classes<br>• The rows not built are held by an empty row marked `data-gap`<br>• A page's row rule passes over that row |

- **A long table** builds only its rows in view with `useRowWindow` and two `TableGap` rows (Table).
- **A list as the frame.** A `ul` with `rowsClass()` loses its bullets and indent in the piece; the page sets only its place (MOD-323).
- **Rows' ends.** The first and last rows round their outer corners with the frame's, less its line, so a selected row's inside line and fill are never cut (D-DS-178).
- **One layer.** A panel does not hold another panel. Inside one, use `Panel inner`, an `Inset`, or `Rows`.
- **A look sets** `--panel-border`, `--panel-radius`, `--panel-padding`, `--panel-fill`, `--panel-shadow`, `--inset-radius`, `--inset-padding`, `--inset-fill`, `--rows-border`, `--rows-radius`, and `--rows-fill`.

## GroupBox

A frame with its title set into the top edge, as Breeze draws a group box.

| Part | Drawn as |
| --- | --- |
| Frame | `--color-border-strong`, `--radius-large` corners, no fill |
| Title | `--font-size-heading`, strong, with an optional icon in secondary text color, on the frame's top edge |
| `tag` | A tag or status on the same edge, after the title |
| `end` | Words at the far end of that edge, such as Suggested next |
| `accent` | The frame in `--color-accent-strong`, for the one box to look at next |

- **The edge.** The title is lifted by `--group-title-lift` (11px) and hides the frame line behind it with a patch that repeats what the window shows there: the page, the look's `--sky`, and `--legend-bg` over them, all fixed to the window (D-DS-202, D-DS-209). `--legend-bg` is the fill the box sits on: none on the page.
- **On a panel.** A list-detail's item and a part page's open step set `--legend-bg` to `--color-surface`, and a dialog to its `--dialog-fill`. Over Nebula's glass, the patch is the same glass over the same sky, so it cannot be seen.
- **A look sets** nothing of its own (gap 28).

## ListDetail

A grouped list on the left and the selected item on the right, with a pane handle between them.

| Part | Drawn as |
| --- | --- |
| List | `--pane-list-width` (340px) wide until dragged, scrolling on its own |
| Item | A framed panel on `--color-surface`, `--radius-large` corners, scrolling on its own |
| `tight` | Less padding in the item, for a long form |
| Container | The item pane is a container named `detail`, so a piece inside can tell a narrow pane from a wide one |

- **Focus.** A row in the list draws its ring inside, since the list scrolls (D-DS-124).
- **Beside the assistant** a page narrows the list to `--pane-list-width-narrow` through `--list-detail-list`, as Uplink's checklist and Downlink's requests do. A dragged width wins (D-DS-043).
- **Below the breakpoint** the list sits above the item, at most 42% of the window's height, and the page scrolls as one. A page with a short list sets `--list-detail-stacked-height: none` so the list shows whole, as the catalog does (D-DS-217).

## SplitPanes and PaneHandle

Two panes side by side, with the edge between them to drag (D-DS-041 to D-DS-044).

- **Split.** The first pane is `--split-start` wide, `--pane-list-width` unless the page sets it. The handle sits in the `--space-4` gap.
- **Handle.** Nothing is drawn at rest. On hover, focus, or drag an accent line of `--border-width-strong` shows, and the pointer becomes a resize arrow.
- **Edge.** `edge` is always given: `end` puts the handle on the pane's right edge, and `start` on its left, as the assistant panel's.
- **Kept width.** Each split keeps its width under its own `id`, such as `uplink.checklist`, and it survives a restart.
- **Below the breakpoint** the panes stack and the handle is hidden.
- **Keyboard.** A focusable `separator`, read aloud with its name and width. Left and Right move it 16px, with Shift 64px; Home and End go to its limits; Enter or a double-click puts the width back.

## PartLayout

A part page: its steps on the left with their status, and the open step on the right.

| Part | Drawn as |
| --- | --- |
| Steps | A column of `--part-steps-width` (240px) that scrolls on its own |
| Step | A strong title with its icon or status, and a small muted note under it |
| `aside` | A small framed note pinned under the steps, such as the archive box on Prepare |
| Open step | A framed panel on `--color-surface` that scrolls on its own, its actions at the foot |

- **Focus.** A step draws its ring inside, since the steps scroll (D-DS-124).
- **Read aloud.** The open step carries `aria-current="step"`.
- **Below the breakpoint** the steps wrap into framed tiles at least 170px wide above the open step, and the page scrolls as one.

## Scrollbar

What every scrolling area shows, in every theme (D-DS-069). It is one rule in `tokens.css`, not a component.

- **Drawn as** a thumb of `--scrollbar-thumb-size` (6px) with round ends, in `--scrollbar-thumb`, inside a strip of `--scrollbar-size` (12px) with no track. Under the pointer the thumb takes `--scrollbar-thumb-hover`.
- **Everywhere.** The page, a list, a pane, an open list, and a text box use the same one.
- **Not a control to restyle.** A page never sets its own scrollbar.
- **It takes room.** A pane that scrolls is `--scrollbar-size` narrower, and the bar always shows. Measured on 359 screens, nothing moved by more than 1.2% of its pixels, and the designer kept it (D-DS-090).
- **A frame draws no scrollbar.** The screen review treats the bar, and the few pixels it shifts, as expected.

## BlockGrid

A plugin overview's blocks, two by two.

- **Rows share a height**, so blocks side by side line up.
- **Below the breakpoint** the blocks stack in one column.

## PinnedFoot

A pane's content with its foot kept at the bottom, so a long middle scrolls between the top and the foot.

- **Too short a pane.** When a piece in the middle cannot shrink further, such as a guide at its least height, the middle scrolls as one and the foot stays in view (Q-149).

- **Below the breakpoint** the foot follows the content, and the page scrolls as one.
