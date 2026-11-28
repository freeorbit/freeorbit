# The Breeze look

The first look, in the style of KDE Plasma, and since CH-57 the second built-in one: [Freeorbit](freeorbit.md) is the default (APP-39, D-DS-164). Its values are the base every look builds on.

It holds the values that [the design system](../design-system.md) leaves to a look: the typeface and its sizes, the colors of its themes, corners, depth, icons, how each piece is drawn, and each state and motion.

Its values are in `packages/ui-kit/src/looks/breeze.css`, by the tiers in [theming.md](../theming.md): its themes' colors, the shape and type values, and the component tokens where Breeze differs from a flat default, such as its gradient button fill. It never changes what a screen holds or where.

## In one paragraph

Classic KDE Breeze, as in Dolphin or Kate, with a soft blue accent on neutral Breeze greys. Calm, honest, and compact, but a touch roomier than stock Breeze for the everyday user.

A sidebar like Dolphin's Places panel, a toolbar strip at the top of each page, group boxes with their title set into the frame, framed buttons, and a selection drawn as a tinted fill with an accent border. One layer of cards, never boxes inside boxes.

A drawn frame is checked against KDE Dolphin (sidebar, toolbar, lists, status bar) and KDE System Settings (group boxes and settings forms). Those two are only for checking a frame, not for copying.

## Type

Noto Sans, bundled with the app so Windows renders the same as Linux. Weights 400 and 600.

| Token | Size | Weight | Use |
| --- | --- | --- | --- |
| `--font-size-small` | 12px | 400 | Captions, row values, timestamps, hints. |
| `--font-size-body` | 14px | 400 | Everything else. |
| `--font-size-heading` | 15px | 600 | Group box titles, list-detail item titles. |
| `--font-size-lead` | 16px | 400 or 600 | A lead under a plain page title, a dialog's title. |
| `--font-size-title` | 20px | 600 | The page title in the toolbar strip. |

Body text has a line height of 1.45.

## Color

Blue on neutral greys, as in KDE Breeze. Dark is the default, with Breeze Dark greys. Light uses Breeze Light greys and a darker blue. The greys are the same for every accent (Blue, Sage, Violet, Amber), so changing the accent never retints the page. Its other theme, Sage, tints the greys toward green (APP-26).

| Role | Dark | Light | Rule |
| --- | --- | --- | --- |
| Page background | `#17191b` | `#eff0f1` | Never pure black. Group boxes sit on it. |
| Card / panel | `#1c1f22` | `#ffffff` | One level above the page. |
| Sidebar | `#202326` | `#e3e5e7` | |
| Text | `#e8eaec` | `#232629` | |
| Secondary text | `#c5c9cd` | `#3b4045` | |
| Muted text | `#969ca2` | `#62686e` | The faintest text that may carry meaning. |
| Faint | `#6b7178` | `#8c9196` | Disabled text and decoration only. Fails 4.5:1. |
| Accent | `#6cb4e8` | `#1f6fb2` | The one expected action, the selection, links. |
| Done | `#8fc7a0` | `#2a7448` | |
| In progress | `#b3a2e0` | `#6b4fb8` | Violet, so it is not read as the blue accent. With the Sage accent it is blue. |
| Waiting on you | `#dfb874` | `#8d5c0e` | |
| Failed | `#e08b7f` | `#b04a3c` | Also the danger tone for delete. |
| Info | the accent | the accent | Help strips. |

Accents on dark are desaturated. A saturated color on a dark surface vibrates and tires the eyes.

### Measured contrast

Against the card surface, by WCAG 2.2, against the bar in [the design system](../design-system.md#contrast). Light is also measured on the page background, where group boxes put their text.

| Token | Dark | Light (card / page) |
| --- | --- | --- |
| Text | 13.7 | 15.2 / 13.3 |
| Secondary text | 9.9 | 10.5 / 9.2 |
| Muted text | 6.0 | 5.6 / 4.9 |
| Faint | 3.4 | 3.2 / 2.8 |
| Accent | 7.4 | 5.3 / 4.6 |
| Done / In progress / Waiting / Failed | 8.6 / 7.2 / 8.9 / 6.4 | 5.7 / 6.1 / 5.7 / 5.4 on the card, 5.0 for done and waiting on the page |
| Input border (`--color-line-input`) | 3.4 | 3.5 / 3.1 |

Group box frames use the strong line, which is decoration and does not need 3:1. A text field, a checkbox, or a switch uses `--color-line-input`, which does.

## Shape and depth

| Token | Value | Use |
| --- | --- | --- |
| `--radius-small` | 3px | Selection, sidebar items, chips. |
| `--radius` | 4px | Buttons, fields, the help strip. |
| `--radius-large` | 5px | Group boxes and cards. |
| `--radius-dialog` | 8px | Dialogs. |

Corners come in three variants of this look: Square, its own, and Round (APP-26). Its own is the default.

- A group box has a 1px frame with its title set into the top edge, as in Breeze. Its status and a Suggested next mark sit on the same edge.
- Depth on dark comes from a lighter surface, not a shadow. A small shadow is allowed on cards, a larger one only on dialogs and menus.
- The selected item is a tinted fill (`accent-soft`) with a 1px accent border, not a solid accent block.

## Icons

Lucide (`lucide-react`), line icons with a 1.75 stroke, for every concept: Breeze draws none of its own (D-DS-169).

Its title bar's buttons follow KDE's Breeze window buttons: chevrons for Minimize and Maximize, a diamond for Restore, and a red circle behind Close on hover ([shell.md](../pieces/shell.md#title-bar), D-DS-173).

| Place | Size |
| --- | --- |
| Inline in text, list rows, statuses | `--icon-size-small`, 16px |
| Buttons and the toolbar | `--icon-size-medium`, 18px |
| Sidebar (the Places panel), a placeholder | `--icon-size-large`, 22px |

### Colors of the row icons

A mark on a list row takes its color by what it means, as Breeze's monochrome icons do (D-DS-153, [icon-colors.md](../../research/icon-colors.md)). Each shows its meaning in a tooltip.

| Meaning | Color | Marks |
| --- | --- | --- |
| Checked, safe | `--color-status-done` | Our guide; a category from our list |
| Waiting for your check | `--color-status-waiting` | A guide found, not checked; one flagged as wrong; the assistant's category |
| Destructive | `--color-status-failed` | Delete account suggested |
| Yours, or an action | `--color-text` | Your own guide; a category you set; Change email, Unsubscribe |
| Nothing there, or plain | `--color-text-muted` | No guide yet; a category from your mail |

- **Never the accent.** An icon in the accent disappears on a selected row, as KDE found.
- **Measured.** Each passes 3:1 on the card and on a selected row, in dark and light.

## How each piece is drawn

What each piece holds is in [the design system](../design-system.md#pieces). This is how Breeze draws it.

| Piece | Breeze form |
| --- | --- |
| Shell sidebar | Places panel: 22px icons, the selection as a tinted fill with an accent border, section names in grey and normal case. |
| Assistant button | A panel toggle. |
| Status bar | Along the bottom of the window, as in Dolphin: the running job, its progress, and how long is left. |
| Page header | Toolbar strip: the path above, as Dolphin's location bar, the title and its status, one short line beside it, actions on the right, a 1px line below. |
| Settings | System Settings form layout: one centered column of group boxes. Each setting is a label with a colon on the left, the control beside it, and its note underneath. |
| Overview block | Group box with its title, status, and Suggested next set into the frame. |
| Step help strip | Inline message in the info tone (blue tint, blue border, info icon), with Hide on the right. |
| Guide document | One bordered box. Numbered steps use small round badges. |
| Assistant reply | A table scrolls inside its box. |
| Why it is on your list | Small chips. |
| List row | About 32px tall, split by thin dividers. |
| List-detail split | Selection as a tinted fill with an accent border. |
| List group | Its name in small strong grey with a chevron and count, its rows framed with thin dividers. |
| Request path | Like the part layout's steps, laid in a row. |
| History | Small text, tabular dates. |
| Button | Framed, with a faint top-to-bottom gradient. The default (accent) button has an accent border and tint, as Breeze marks the default button. Danger is a framed button with danger text. |
| Select | Breeze combo box, filtered when long. |
| Refused value | Does not use the danger color. |
| Error line | Danger text, with no box or icon. |
| Status | An icon and a word in the status color. No filled pill. |
| Progress | An 8px bar with a frame, filled in the status color. The checklist's share stacks done in three steps of the done color. |
| Dialog | 540 wide, 8px corners, the one shadowed surface, over a dimmed page. |

## States and motion

The rules are in [states.md](../states.md). These are Breeze's values for them.

| Token | Value | Use |
| --- | --- | --- |
| `--focus-ring-width`, `--focus-ring-gap` | 2px, 1px | The focus ring and its gap. |
| `--focus-ring-inset` | The width, negative | The ring drawn inside, where a box would cut it. |
| `--color-pressed` | The surface mixed 18% toward `--color-shade` | A pressed control's fill. |
| `--color-pressed-accent` | The soft accent mixed 18% toward `--color-shade` | A pressed primary button or on switch. |
| `--color-refused` | The secondary text color | A refused value's border. |
| `--motion-fast` | 100ms | Press and tick feedback (D-DS-167). |
| `--motion-quick` | 150ms | A change of border, fill, or text color; a crossfade; a tick drawing in. |
| `--motion-base`, `--motion-rise` | 200ms, 4px | A dialog, an open list, a calendar, or a row fading in and rising; the tab indicator. |
| `--motion-gentle` | 300ms | A section opening, and progress moving to a new value. |
| `--motion-slow` | 400ms | A milestone's glow, the most any motion takes. |
| `--ease-out`, `--ease-in`, `--ease-in-out` | `(0.2,0,0,1)`, `(0.3,0,1,1)`, `(0.33,0,0.67,1)` | Entering and changing, leaving, and moving on screen. |
| `--motion-pulse` | 1.6s | One swing of a loading placeholder's pulse. |
| `--motion-turn` | 1s | One turn of a busy mark. |
| `--motion-progress` | 1.2s | One pass of a progress bar whose end is not known. |
| `--motion-wait` | 300ms | How long a loading placeholder waits before it shows. |
| `--color-danger-hover`, `--color-danger-pressed` | The danger color mixed 15% and 30% toward `--color-shade` | A solid danger button under the pointer, and pressed. |
| `--scrollbar-size`, `--scrollbar-thumb-size` | 12px, 6px | The scrollbar's strip and its thumb. |
| `--group-title-lift` | 11px | How far a group box's title is lifted into its frame. |

## Sources

- [KDE Human Interface Guidelines](https://develop.kde.org/hig/), the Breeze look and its pieces.
- [Lucide](https://lucide.dev/guide/), icon sizing and stroke.
- [Atmos: dark mode practices](https://atmos.style/blog/dark-mode-ui-best-practices) and [uxcel: dark mode principles](https://uxcel.com/blog/12-principles-of-dark-mode-design-627), desaturated accents and depth by lighter surfaces.
