# Pieces: shell

The parts of the window around every page: the sidebar, the status bar, and the assistant button and panel. They are drawn in `apps/desktop/src/shell/`, not in the ui-kit (gap 31), and were read from its styles on 2026-11-22.

How each looks in each state is in [states.md](../states.md#the-rules), and the sizes of the window's fixed parts in [spacing.md](../spacing.md#fixed-sizes).

## Sidebar

The installed plugins, then Catalog, with Settings at the bottom, as Dolphin's Places panel.

| Part | Drawn as |
| --- | --- |
| Panel | `--shell-width` wide on `--color-shell`, with a `--color-border-strong` line at its right |
| Brand | The app icon at 22px and "Freeorbit" in `--font-size-heading`, strong |
| Section name | Small muted text, normal case |
| Link | A 22px icon in secondary text color and the name, `--radius-small` corners |
| Empty | Faint words where no plugin is installed |

- **Order.** Plugins first, a `--space-4` gap, Catalog, then Settings pushed to the bottom.
- **Scrolling.** The sidebar does not scroll with the page.

## Page area

The page and its status bar, to the right of the sidebar.

- **Padding.** `--page-padding-start` at the left, `--page-padding-end` at the right, and `--space-5` at the foot. A toolbar strip runs through it to the edges.
- **Scrolling.** The page area scrolls, and the status bar stays in place.

## Status bar

Running jobs along the bottom of the window, as Dolphin shows progress.

| Part | Drawn as |
| --- | --- |
| Bar | `--statusbar-height` tall on `--color-shell`, with a `--color-border-strong` line above, small secondary text |
| Running | An icon in `--color-status-progress`, then the first job as a quiet [Link](content.md#link) to its part |
| More | The count of other jobs, muted |
| Percent | At the right, in tabular figures |
| Progress | A [Progress](feedback.md#progress) bar 160px wide, 100px below the breakpoint (gap 21) |
| Idle | "Nothing running" |

- **Read aloud** as a region named "Activity".

## Assistant button

Opens and closes the assistant panel. It shows only while the assistant is on.

- **Place.** Fixed in the window's top right corner, 14px down and 16px in (gap 20), whether the panel is open or closed.
- **Drawn as** a 32px square (gap 20) with a frame in `--color-border-strong`, `--radius` corners, and an icon in secondary text color.
- **Room.** A toolbar strip keeps its actions clear of the button by the button's width and `--space-2`.
- **A look sets** `--assistant-toggle-fill`.
- **Read aloud** with a label, and it has a tooltip with the same words.

## Assistant panel

The assistant, beside the page.

- **Width.** `--pane-assistant-width` (340px) until dragged, from 280 to 600px, and the page beside it keeps 720px (D-DS-044).
- **Edge.** A `--color-border` line at its left, with a pane handle over it.
- **Reply.** A reply is a [Reply](content.md#reply) with no box. Only the user's question has a bubble, at most 85% of the panel's width.
- **Below the breakpoint** it slides over the page, 340px wide or 86% of the window if that is less.
