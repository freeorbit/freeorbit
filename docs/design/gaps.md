# Design system gaps

Every place where the design system, the ui-kit, and the frames disagree, or where a value is not specified yet. A person or an agent drawing a screen reads it to know what not to guess.

## How it is used

- **A missing value stops the work.** When a screen needs a size, a state, or a piece the system lacks, add a row here and ask the designer. Never pick a value on the screen (D-DS-065).
- **A row is closed by a change to the system**: a token, a piece's spec, or a decision. Then the row is deleted, and the change cites its number.
- **Numbers are not reused.** A new row takes the next number.

Each row was read from the styles on 2026-11-22, as in [the audit](../research/design-system-audit.md).

## States

What each state looks like today, piece by piece, is in [states.md](states.md).

| No. | Gap | Closes in |
| --- | --- | --- |
| 1 | Pressed is not drawn. No style has an `:active` rule. | 38z |
| 2 | Hover is missing on Field, SearchField, Select's button, Switch, the tick box, the radio, the joined buttons, and both kinds of tab. | 38z |
| 3 | Hover is drawn six ways: a tint, a stronger tint, a raised surface, a stronger border, a text color, and an underline. No rule says which piece takes which. | 38z |
| 4 | Disabled is drawn five ways: opacity of 0.5, 0.6, or 0.7, muted text, and faint text. The design system says faint text. | 38z |
| 5 | Only Field draws a refused value. Select, DateField, SearchField, and the choices have no error state. | 38z |
| 6 | The focus ring's gap is 1px on some pieces, 2px on others, -2px on joined buttons, and none on a calendar day. Breeze says 1px. | 38z |
| 7 | Field and SearchField show focus as an accent border, not the ring. | 38z |
| 8 | Selected is drawn four ways: a strong accent border with a soft fill, a plain accent border (Select), an inset line (Box row, calendar day), and a fill alone. | 38z |
| 9 | Only Switch and PaneHandle have a transition. Breeze says hover, expand, and collapse move, and a dialog fades and rises. | 38z |
| 10 | Busy has no drawing. ConfirmDialog and GuideTabs take a `busy` prop and only disable their buttons. | 38z |
| 11 | Empty, loading, failed, and paused are asked for in words. No piece draws them, so each page writes its own. | Needs the designer |
| 12 | A frame cannot draw a state. `frame.css` has no state selector and no state class. | 39a |

## Tokens and sizes

| No. | Gap | Closes in |
| --- | --- | --- |
| 13 | `--color-accent-text` is read by GuideTabs' Add button and by `frame.css`, and no file defines it. | 38z |
| 14 | The small control height, 26px, is raw in Button, Field, and Select. Density does not reach it. | 38z |
| 15 | Button's other heights are raw: 28 and 24px in a row of choices, and 22px for the square one. | 38z |
| 16 | The square Button is 22px, under the 24px smallest target the design system sets. | 38z |
| 17 | Switch (36 by 20px, a 14px knob), the tick box (14px), the radio (16px), and the step number (20px) have raw sizes. | 38z |
| 18 | A row's smallest height is 30px in FormRow and OverviewBlock, and `--control-height` (32px) in Box. | 38z |
| 19 | The group box title is lifted by a raw 11px, in GroupBox and in OverviewBlock. | 38z |
| 20 | The assistant button is a raw 32px, 14px from the top and 16px from the right. | 38z |
| 21 | Pane widths are raw: a 340px list, 240px steps, and a 340px assistant panel. So are a 300px Select list, a 240px calendar, and a 150px date field. | 38z |
| 22 | Icon sizes (16, 18, 22px) are numbers in `Icon.tsx`. Status and the path draw 14px icons from their own styles. | 38z |
| 23 | Opacity and color-mix shares are raw: 0.5, 0.6, 0.7, and mixes of 12, 35, 45, 60, 70, and 85%. | 38z |
| 24 | Layers are raw `z-index` values. The menu, the calendar, and the dialog's overlay all use 10. | 38z |
| 25 | Type has no pairing rule: which line height and letter spacing go with which size. `--font-size-lead` (16px) is not in the type tables. | 38z |
| 26 | Compact density changes `--space-2` to `--space-6` and `--control-height`, and nothing else. | 38z |
| 27 | These component tokens are read and not listed in [theming.md](theming.md): `--guide-*`, `--list-group-*`, `--progress-*`, `--card-picked-*`, and `--legend-bg`. | 38z |
| 28 | A look cannot reach Switch, DateField, SearchField, Pill, Status, GroupBox, OverviewBlock, SelectableRow, InfoList, or a tab's shape. They have no component tokens. | 36 |
| 29 | The 1100px breakpoint is written in 15 style files. A media query cannot read a token. | 39a |

## Pieces

| No. | Gap | Closes in |
| --- | --- | --- |
| 30 | Table, History, Request path, the Settings layout, and "Why it is on your list" are in the Pieces table and are drawn in page styles, not in the ui-kit. | Needs the designer |
| 31 | The shell sidebar, the status bar, and the assistant button are drawn in the app's shell styles, where a look's component tokens do not reach. | 36 |
| 32 | There is no Tooltip piece. The design system gives every icon-only button a tooltip, and Guide draws its own for a source. | 38z |
| 33 | There is no Link piece. PageHeader's path, OverviewBlock's note, the status bar's job, and HelpStrip's Hide each style their own. | 38z |
| 34 | There is no Menu piece apart from Select's list, and no context menu. | Needs the designer |
| 35 | The tick box has no mixed state. | Needs the designer |
| 36 | Scrollbars are the system's, with no rule. | Needs the designer |
| 37 | GroupBox and OverviewBlock each draw the group box frame and its title. | 38z |
| 38 | Framed rows with lines between them are drawn three times: Box's rows, ListGroup's rows, and InfoList's joined rows. | 38z |
| 39 | `frame.css` is a second copy of every piece: 120 classes under other names, with 77 raw pixel lines (D-DS-031, D-DS-064). | 39a |
| 40 | No page shows every piece in every state, and no check fails a piece that lacks one. | 39b |

## Brand

What the brand page leaves open is listed in [brand.md](brand.md#not-decided-yet).
