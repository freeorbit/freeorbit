# Design system gaps

Every place where the design system, the ui-kit, and the frames disagree, or where a value is not specified yet. A person or an agent drawing a screen reads it to know what not to guess.

## How it is used

- **A missing value stops the work.** When a screen needs a size, a state, or a piece the system lacks, add a row here and ask the designer. Never pick a value on the screen (D-DS-065).
- **A row is closed by a change to the system**: a token, a piece's spec, or a decision. Then the row is deleted, and the change cites its number.
- **Numbers are not reused.** A new row takes the next number.

Each row was read from the styles on 2026-11-22, as in [the audit](../research/design-system-audit.md).

## States

The state rules are in [states.md](states.md). Chunk 39b1 closed gap 12, 39c closed gap 11, 38z closed gaps 1 to 9, and 38z2 closed the token and piece gaps it could without restructuring styles.

| No. | Gap | Closes in |
| --- | --- | --- |

## Tokens and sizes

| No. | Gap | Closes in |
| --- | --- | --- |
| 20 | The assistant button is a raw 32px, 14px from the top and 16px from the right, in the shell's styles. | 36 |
| 21 | Page styles hold 76 raw sizes, which the check counts and lets fall, never rise. | 39b2 |
| 43 | Uppercase labels have two letter-spacing tokens: the ui-kit uses `--letter-spacing-label`, and four page styles use `--letter-spacing-caps`. No rule says which is for what. | 39b2 |
| 28 | A look cannot reach Switch, DateField, SearchField, Pill, Status, GroupBox, OverviewBlock, SelectableRow, InfoList, or a tab's shape. They have no component tokens. | 36 |

## Pieces

| No. | Gap | Closes in |
| --- | --- | --- |
| 31 | The shell sidebar, the status bar, and the assistant button are drawn in the app's shell styles, where a look's component tokens do not reach. | 36 |
| 40 | The gallery shows each piece in its states (39b1), but no check fails a piece that lacks one. | 39b2 |
| 45 | Some panes draw nothing while they load, such as Uplink's Finish and Downlink's Requests. Left out of 39c, which replaced lines that existed (Ken, 2026-11-22). | Not planned |

## Brand

None open. The brand's open items were settled on 2026-11-22 (D-DS-072 to D-DS-078), and are in [brand.md](brand.md).
