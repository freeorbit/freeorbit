# Design system gaps

Every place where the design system, the ui-kit, and the frames disagree, or where a value is not specified yet. A person or an agent drawing a screen reads it to know what not to guess.

## How it is used

- **A missing value stops the work.** When a screen needs a size, a state, or a piece the system lacks, add a row here and ask the designer. Never pick a value on the screen (D-DS-065).
- **A row is closed by a change to the system**: a token, a piece's spec, or a decision. Then the row is deleted, and the change cites its number.
- **Numbers are not reused.** A new row takes the next number.

Each row was read from the styles on 2026-11-22, as in [the audit](../research/design-system-audit.md).

## States

The state rules are in [states.md](states.md). Chunk 38z closed gaps 1 to 9, and 38z2 closed the token and piece gaps it could without restructuring styles.

| No. | Gap | Closes in |
| --- | --- | --- |
| 11 | [Placeholder](pieces/feedback.md#placeholder) is built and no page uses it yet. About 17 empty and loading states are still plain lines; each needs its frame redrawn first. | 39c |
| 12 | A frame draws disabled, pressed, selected, refused, and partly ticked from the piece's own HTML. Hover and the focus ring have no attribute, so no frame shows them. | 39b |

## Tokens and sizes

| No. | Gap | Closes in |
| --- | --- | --- |
| 20 | The assistant button is a raw 32px, 14px from the top and 16px from the right, in the shell's styles. | 36 |
| 21 | Page styles hold 76 raw sizes, which the check counts and lets fall, never rise. | 39b |
| 43 | Uppercase labels have two letter-spacing tokens: the ui-kit uses `--letter-spacing-label`, and four page styles use `--letter-spacing-caps`. No rule says which is for what. | 39b |
| 28 | A look cannot reach Switch, DateField, SearchField, Pill, Status, GroupBox, OverviewBlock, SelectableRow, InfoList, or a tab's shape. They have no component tokens. | 36 |

## Pieces

| No. | Gap | Closes in |
| --- | --- | --- |
| 31 | The shell sidebar, the status bar, and the assistant button are drawn in the app's shell styles, where a look's component tokens do not reach. | 36 |
| 44 | Still drawn from `frame.css` under old names: the assistant panel and a reply, the refused line (a plugin piece in the app), the provider card, and heads holding controls. | 39a5 |
| 45 | 73 frames have their own style block, and about 1,000 inline styles. Some set a look value, such as a color or a padding, which the frame check will fail. | 39a5 |
| 40 | No page shows every piece in every state, and no check fails a piece that lacks one. | 39b |

## Brand

None open. The brand's open items were settled on 2026-11-22 (D-DS-072 to D-DS-078), and are in [brand.md](brand.md).
