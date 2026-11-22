# Design system gaps

Every place where the design system, the ui-kit, and the frames disagree, or where a value is not specified yet. A person or an agent drawing a screen reads it to know what not to guess.

## How it is used

- **A missing value stops the work.** When a screen needs a size, a state, or a piece the system lacks, add a row here and ask the designer. Never pick a value on the screen (D-DS-065).
- **A row is closed by a change to the system**: a token, a piece's spec, or a decision. Then the row is deleted, and the change cites its number.
- **Numbers are not reused.** A new row takes the next number.

Each row was read from the styles on 2026-11-22, as in [the audit](../research/design-system-audit.md).

## States

The state rules are in [states.md](states.md). Gaps 1 to 9 were closed by chunk 38z's states (D-DS-079 to D-DS-085).

| No. | Gap | Closes in |
| --- | --- | --- |
| 10 | Button draws busy. ConfirmDialog and GuideTabs still take `busy` and only disable their buttons. | 38z2 |
| 11 | Empty, loading, failed, and paused have no piece yet. [Placeholder](pieces/feedback.md#placeholder) is decided (D-DS-067) and not built, so each page still writes its own. | 38z2 |
| 12 | A frame cannot draw a state. `frame.css` has no state selector and no state class. | 39a |

## Tokens and sizes

| No. | Gap | Closes in |
| --- | --- | --- |
| 14 | Compact density does not reach `--control-height-small`, `--control-height-tight`, or `--row-height`. | Needs the designer |
| 16 | The square Button is 22px, under the 24px smallest target the design system sets. | 38z2 |
| 18 | A row's smallest height is `--row-height` (30px) in FormRow and OverviewBlock, and `--control-height` (32px) in Box. | 38z2 |
| 19 | The group box title is lifted by a raw 11px, in GroupBox and in OverviewBlock. | 38z2 |
| 20 | The assistant button is a raw 32px, 14px from the top and 16px from the right. | 38z2 |
| 21 | Two pane widths are raw: a 340px list and a 340px assistant panel. Page styles hold 76 more raw sizes, which the check counts and lets fall, never rise. | 39a |
| 22 | Icon sizes (16, 18, 22px) are numbers in `Icon.tsx`, not tokens. | 38z2 |
| 23 | Opacity and color-mix shares are raw: 0.5, 0.6, 0.7, and mixes of 12, 35, 45, 60, 70, and 85%. | 38z2 |
| 24 | Layers are raw `z-index` values. The menu, the calendar, and the dialog's overlay all use 10. | 38z2 |
| 25 | Type has no pairing rule: which line height and letter spacing go with which size. `--font-size-lead` (16px) is not in the type tables. | 38z2 |
| 26 | Compact density changes `--space-2` to `--space-6` and `--control-height`, and nothing else. | 38z2 |
| 27 | These component tokens are read and not listed in [theming.md](theming.md): `--guide-*`, `--list-group-*`, `--progress-*`, `--card-picked-*`, and `--legend-bg`. | 38z2 |
| 28 | A look cannot reach Switch, DateField, SearchField, Pill, Status, GroupBox, OverviewBlock, SelectableRow, InfoList, or a tab's shape. They have no component tokens. | 36 |
| 29 | The 1100px breakpoint is written in 15 style files. A media query cannot read a token. | 39a |

## Pieces

| No. | Gap | Closes in |
| --- | --- | --- |
| 30 | Table and History are drawn in page styles. They move into the ui-kit (D-DS-071), and their specs are written from those styles then. | 38z2 |
| 31 | The shell sidebar, the status bar, and the assistant button are drawn in the app's shell styles, where a look's component tokens do not reach. | 36 |
| 32 | There is no Tooltip piece. The design system gives every icon-only button a tooltip, and Guide draws its own for a source. | 38z2 |
| 33 | There is no Link piece. PageHeader's path, OverviewBlock's note, the status bar's job, and HelpStrip's Hide each style their own. | 38z2 |
| 34 | Select and the calendar each draw their own raised box. [Menu](pieces/controls.md#menu) is decided (D-DS-070) and not built. | 38z2 |
| 36 | Scrollbars are still the system's. The [thin scrollbar](pieces/layout.md#scrollbar) is decided (D-DS-069) and not built. | 38z2 |
| 37 | GroupBox and OverviewBlock each draw the group box frame and its title. | 38z2 |
| 38 | Framed rows with lines between them are drawn three times: Box's rows, ListGroup's rows, and InfoList's joined rows. | 38z2 |
| 39 | `frame.css` is a second copy of every piece: 120 classes under other names, with 77 raw pixel lines (D-DS-031, D-DS-064). | 39a |
| 40 | No page shows every piece in every state, and no check fails a piece that lacks one. | 39b |

## Brand

None open. The brand's open items were settled on 2026-11-22 (D-DS-072 to D-DS-078), and are in [brand.md](brand.md).
