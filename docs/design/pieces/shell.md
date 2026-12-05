# Pieces: shell

The parts of the window around every page: the title bar, the sidebar, the status bar, and the assistant button and panel. They are drawn in `apps/desktop/src/shell/`, not in the ui-kit (gap 31), and were read from its styles on 2026-11-22.

How each looks in each state is in [states.md](../states.md#the-rules), and the sizes of the window's fixed parts in [spacing.md](../spacing.md#fixed-sizes).

## Title bar

The app draws the window's title bar itself, in both looks, with no bar of its own: the window's buttons sit in the page's header row (D-DS-173). Drawn in CH-59 and built in CH-61 ([research](../../research/title-bar.md)), in `apps/desktop/src/shell/WindowButtons.tsx`.

| Part | Drawn as |
| --- | --- |
| Window buttons | Minimize, Maximize, and Close, fixed in the top right corner, by the header's path row.<br>• `--window-buttons-top` down, `--window-buttons-inset` in, `--space-1` apart<br>• Maximized, Maximize becomes Restore<br>• On every screen: the first run, the data folder's, and an error's too |
| Drag area | The sidebar's brand row, and the whole page header but its links and controls (`data-tauri-drag-region="deep"`).<br>• On the first run and the data folder's screen, their brand row and header<br>• A double-click maximizes or restores<br>• A right-click opens the system's window menu |
| Assistant button | Moves left of the window buttons, by `--title-bar-room`, and up to line up with them. While it shows, the page header keeps clear of both. |

| Button | Freeorbit | Breeze, after KDE's Breeze |
| --- | --- | --- |
| Size | `--window-button-size` 28px, `--radius` corners | 24px circle |
| Minimize | A line | A chevron down |
| Maximize | A rounded square | A chevron up |
| Restore | Two rounded squares | A diamond |
| Close | A cross | A cross |
| Icon | 16px, `--icon-stroke`, secondary text | 16px, 1.5 stroke, secondary text |
| Hover, pressed | `--color-tint-strong`, text color | The same |
| Close hover | The danger fill, `--color-on-accent` text | KDE's red, `--window-close-fill`, white text |
| Window not focused | Muted text | Muted text |

- **Read aloud.** Each is a button named Minimize, Maximize or Restore, and Close, with a tooltip in the same words. They take focus in the window's tab order, after the page.
- **The system's frame.** Under Appearance, Use the system title bar hides these buttons, and the system draws its frame, from the next time the app opens: the window is made with its frame or without it at launch, and Wayland cannot switch it while open. Its row offers Restart now (APP-39.14, D-DS-176).
- **Windows** has no Snap Layouts on the Maximize button yet (Q-153).
- **macOS** keeps the system's frame for now; the app's own, Overlay with the traffic lights at the left, waits on a Mac to test it (Q-154).
- **The icons** are the window's, not concepts, so they are not in the icon map ([icons.md](../icons.md)). They are the ui-kit's `WindowGlyph`, from `WINDOW_GLYPHS` in `freeorbitGlyphs.ts`, with the same swap as a concept's own glyph (MOD-367). Their shapes, on the 24px grid, as Ken accepted them (ch59-drawings, 2026-11-29):

| Glyph | Freeorbit | Breeze |
| --- | --- | --- |
| Minimize | `M6.5 12h11` | `m6.5 9.5 5.5 5.5 5.5-5.5` |
| Maximize | a rect at 6.5, 6.5, 11 by 11, rx 2.5 | `m6.5 14.5 5.5-5.5 5.5 5.5` |
| Restore | a rect at 6.5, 9, 8.5 by 8.5, rx 2, and `M9.5 6.5h6A2.5 2.5 0 0 1 18 9v6` | `M12 6.5 17.5 12 12 17.5 6.5 12Z` |
| Close | `m7 7 10 10M17 7 7 17` | `m7 7 10 10M17 7 7 17` |

## Sidebar

The installed plugins, then Catalog, with Settings at the bottom, as Dolphin's Places panel.

| Part | Drawn as |
| --- | --- |
| Panel | `--shell-width` wide on `--sidebar-fill` (default `--color-shell`), with a `--color-border-strong` line at its right. Nebula's is a clear tint over the sky, with a few stars (D-DS-201) |
| Brand | The app icon at 22px and "Freeorbit" in `--font-size-heading`, strong |
| Section name | Small muted text, normal case |
| Link | A 22px icon in secondary text color and the name, `--radius-small` corners |
| Empty | Faint words where no plugin is installed |

- **Order.** Plugins first, a `--space-4` gap, Catalog, then Settings pushed to the bottom.
- **Scrolling.** The sidebar does not scroll with the page.
- **Collapsed** (D-DS-181, APP-25.10). A plain small button first in the status bar, or Ctrl+B or F9 outside a text field, collapses it to a `--shell-rail-width` rail: the app icon, then each place's icon in a `--shell-rail-item` square with the sidebar's own selection, its name on hover. The same button expands it, and the choice stays after a restart.

## Page area

The page and its status bar, to the right of the sidebar.

- **Padding.** `--page-padding-start` at the left, `--page-padding-end` at the right, and `--space-5` at the foot. A toolbar strip runs through it to the edges.
- **Scrolling.** The page area scrolls, and the status bar stays in place.

## Status bar

Running jobs along the bottom of the window, as Dolphin shows progress.

| Part | Drawn as |
| --- | --- |
| Bar | `--statusbar-height` tall on `--statusbar-fill` (default `--color-shell`), blurring what is under it by `--statusbar-blur` (default none; Nebula's 14px), with a `--color-border-strong` line above, small secondary text |
| Running | The `running` icon in `--color-status-progress`, turning while the job runs and still while it is paused (D-DS-184), then the first job as a quiet [Link](content.md#link) to its part |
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
