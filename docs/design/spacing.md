# Space and size

Which token goes where: the space steps by what they separate, and the sizes of the window's fixed parts. Frames and UI code pick a gap from here, never by eye.

The values are read from the ui-kit's styles on 2026-11-22. The rule that every gap is a token is in [the design system](design-system.md#space-and-size). A relationship this file lacks is a gap: add it to [gaps.md](gaps.md) and ask the designer.

## The space steps

Comfortable is the default density, and Compact is the user's choice in Settings.

| Token | Comfortable | Compact | Its job |
| --- | --- | --- | --- |
| `--space-1` | 4px | 4px | Inside one item: an icon and its word, a title and its detail. |
| `--space-2` | 8px | 6px | Between small things side by side: an icon and a button's label, two buttons in a toolbar. |
| `--space-3` | 12px | 10px | Inside a control or a row, and between related rows. |
| `--space-4` | 16px | 12px | Inside a box, and between a page's blocks. |
| `--space-5` | 24px | 20px | Inside a pane, and between a page's sections. |
| `--space-6` | 32px | 26px | Around a dialog. |
| `--space-7` | 40px | 40px | A guide's text, indented under its heading. |

## Inside a piece

| Where | Token |
| --- | --- |
| An icon and the word beside it, in a status or a small item | `--space-1` |
| An icon and a button's label | `--space-2` |
| A title and its detail line | `--space-1`, or none in a flat row |
| Button, left and right | `--space-4`; small and in a row of choices `--space-3` |
| Field | `--space-1` top and bottom, `--space-3` left and right; small `--space-2` left and right |
| Select's button | `--space-3` left, `--space-2` right, beside the chevron |
| An item in an open list | `--space-1` top and bottom, `--space-2` left and right |
| Pill, left and right | `--space-2` |
| Flat list row | `--space-1` top and bottom, `--space-3` left and right |
| Card row | `--space-3` all round |
| Box row | `--space-2` top and bottom, `--space-3` left and right; compact `--space-1` top and bottom |
| A part page's step | `--space-2` top and bottom, `--space-3` left and right |
| Sidebar link | `--space-1` top and bottom, `--space-2` left and right |
| Help strip | `--space-2` top and bottom, `--space-3` left and right |
| Guide section header | `--space-2` top and bottom, `--space-4` left and right |

## Inside a box

| Box | Padding |
| --- | --- |
| Panel | `--space-4` top and bottom, `--space-5` left and right |
| Panel, tight or inner | `--space-3` top and bottom, `--space-4` left and right |
| Inset well | `--space-3` |
| Group box | `--space-5` top, `--space-4` left, right, and bottom |
| Overview block | `--space-5` top, `--space-4` left and right, `--space-3` bottom |
| A list-detail's item, and a part page's open step | `--space-5`; tight `--space-3` and `--space-4`; below the breakpoint the open step takes `--space-4` |
| Choice card | `--space-3` top and bottom, `--space-4` left and right |
| Dialog | `--space-5` |
| Open list of a Select | `--space-1` |
| Calendar | `--space-2` |
| Sidebar | `--space-3` top and bottom, `--space-2` left and right |
| Status bar | `--space-4` left and right |
| Toolbar strip | `--space-3` top and bottom, the page's padding left and right |

## Between pieces

| Between | Token |
| --- | --- |
| Buttons in a toolbar, a row of choices, or a row of links | `--space-2` |
| Buttons at a dialog's foot, or an overview block's foot | `--space-3` |
| A control and what follows it on one form row | `--space-2` |
| A label and its control, side by side | `--space-3`; stacked below the breakpoint `--space-1` |
| Two form rows | `--space-3` |
| Card rows in a list-detail list, and blocks of a reply | `--space-2` |
| Cards in an info list | `--space-3` |
| A list group's head and its rows | `--space-1`; then `--space-2` before the next group |
| A section label and what it names | `--space-2` |
| Steps in a part page's list | `--space-1` |
| Page tabs | `--space-5`; task tabs `--space-4` |
| A dialog's text and its buttons | `--space-5` |
| The toolbar strip, the page tabs, or a help strip, and what is under it | `--space-4` |
| A page header with no strip, and the page | `--space-5` |
| Two panes side by side, with the pane handle in the gap | `--space-4` |
| A part page's steps and its open step | `--space-4` |
| Overview blocks | `--space-5` between rows, `--space-4` between columns |
| The page's last piece and the window's foot | `--space-5` |

## Fixed sizes

| What | Token | Wide | Below the breakpoint |
| --- | --- | --- | --- |
| A control: button, field, select, a box row | `--control-height` | 32px, Compact 28px | The same |
| A small control, and a calendar day | `--control-height-small` | 26px | The same |
| The tightest control: a tight choice, a calendar's own buttons | `--control-height-tight` | 24px | The same |
| A row that holds a control, in a form or an overview block | `--row-height` | 30px | The same |
| A small mark: a tick box, a status icon, a path chevron, a switch's knob | `--mark-size` | 14px | The same |
| The status bar | `--statusbar-height` | 30px | The same |
| A window button, and where they sit (D-DS-173) | `--window-button-size`, `--window-buttons-top`, `--window-buttons-inset` | 24px (Freeorbit 28px), 6px down, 8px in | The same |
| The sidebar | `--shell-width` | 220px | 184px |
| The sidebar collapsed to its rail, and each place's square in it (D-DS-181) | `--shell-rail-width`, `--shell-rail-item` | 48px, 40px | The same |
| The page's left padding | `--page-padding-start` | 40px | 24px |
| The page's right padding | `--page-padding-end` | 32px | 16px |
| A dialog | `--dialog-width` | 540px | The window, less `--space-6` each side |

A size only one piece uses is that piece's own token, with its default in the piece's style, and is in the piece's spec under [pieces/](pieces). `pnpm design:looks` fails a raw size in a ui-kit piece (D-DS-066).

| What | Token | Value |
| --- | --- | --- |
| A list beside its item, until dragged | `--pane-list-width` | 340px, from 240 to 600 when dragged |
| The same list beside the open assistant panel | `--pane-list-width-narrow` | 256px: the checklist's filters and Sort fit beside a scrollbar (D-DS-197) |
| The assistant panel, until dragged | `--pane-assistant-width` | 340px, from 280 to 600 when dragged |

Compact density leaves the small, tight, and row heights as they are, since they sit at the 24px floor (D-DS-088). A row is `--row-height` where it holds text beside a small control, and `--control-height` where it is a control's own row.

A page may use a raw size for layout. Their count may fall and never rise without a decision (D-DS-118, [theming.md](theming.md)). A new piece copies none of these without asking:

| What | Raw size |
| --- | --- |
| A form row's label column | From 120 to 200px |
| The status bar's progress | 160px; 100px below the breakpoint |

## Layers

What sits over what, lowest first. A piece never writes its own number.

| Token | Value | What |
| --- | --- | --- |
| `--layer-edge` | 1 | A pane handle over its border |
| `--layer-tip` | 2 | A tooltip |
| `--layer-panel` | 5 | The assistant panel over the page, below the breakpoint |
| `--layer-toggle` | 6 | The assistant button |
| `--layer-menu` | 10 | An open list, a calendar |
| `--layer-dialog` | 20 | A dialog and its overlay |

## The breakpoint

One breakpoint, at 1100px wide, as in [the design system](design-system.md#every-size-of-window-app-25). It is written as `@media (max-width: 1100px)` in each piece that changes, because a media query cannot read a token. `pnpm design:looks` fails a width media query at any other value (D-DS-096).
