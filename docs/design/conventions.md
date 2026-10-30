# Design conventions

The visual system and the best practices every screen follows: type, color, spacing, icons, depth, states, motion, and accessibility. [choices.md](choices.md) covers layout and how a frame is revised. [direction.md](direction.md) covers the pieces a screen is built from. This file covers how those pieces look.

Status: agreed 2026-10-30 as the target for the Breeze restyle (see [decisions.md](../decisions.md)). The frames and the app still use the earlier look until the restyle is built. The comparison that led here is [explore/style-options.html](explore/style-options.html), on its Qt / KDE Breeze tab. A drawn frame is checked against KDE Dolphin (sidebar, toolbar, lists, status bar) and KDE System Settings (group boxes and settings forms).

## The look in one paragraph

Classic KDE Breeze, as in Dolphin or Kate, with a soft blue accent on neutral Breeze greys. A sidebar like Dolphin's Places panel, a toolbar strip at the top of each page, group boxes with their title set into the frame, framed buttons, and a selection drawn as a tinted fill with an accent border. One layer of cards, never boxes inside boxes. Calm, honest, and compact, but a touch roomier than stock Breeze for the everyday user.

## Tokens first

Every value a screen uses is a token in `packages/ui-kit/src/tokens.css`. Frames read the same file through `frame.css`.

- A component uses semantic tokens (`--color-text-muted`, `--color-status-done`), never a palette value or a raw hex.
- No raw font size, radius, or shadow in a component. If a size is missing from the scale, add a token or use the nearest step. Do not add an 11px or 13px one-off.
- A plugin never defines its own colors. It uses the shell's tokens, so the user's appearance choice reaches it.
- New tokens get a name for their job (`--color-line-input`), not their look (`--grey-3`).

This is also what keeps room for KDE-style customization later. Four kinds are planned (2026-10-30): whole color schemes, density, the UI font and its size, and corner radius. Each one is a different set of token values, not a different stylesheet. None is built yet.

## Type

Noto Sans, bundled with the app so Windows renders the same as Linux. One typeface. Weights are 400 and 600 only.

| Token | Size | Weight | Use |
| --- | --- | --- | --- |
| `--font-size-small` | 12px | 400 | Captions, row values, timestamps, hints. |
| `--font-size-body` | 14px | 400 | Everything else. |
| `--font-size-heading` | 15px | 600 | Group box titles, list-detail item titles. |
| `--font-size-title` | 20px | 600 | The page title in the toolbar strip. |

- Line height 1.45 for body text.
- Sentence case everywhere, buttons and titles included. Uppercase labels only for the small section labels that already use them.
- Numbers that change in place (counts, percentages) use tabular figures (`font-variant-numeric: tabular-nums`) so they do not jump.

## Color

Blue on neutral greys, as in KDE Breeze. Dark is the default and what the frames show, with Breeze Dark greys. Light uses Breeze Light greys and a darker blue. The greys are the same for every accent (Blue, Sage, Violet, Amber), so changing the accent never retints the page.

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

- Accents on dark are desaturated. A saturated color on a dark surface vibrates and tires the eyes.
- Color is never the only signal. A status is always an icon and a word, and the color only supports them.
- The danger color is for delete and for failure. It is never used to draw attention to anything else.
- Not started is muted grey, not a color. Most of a long journey is not started, and it should be quiet.
- No status color may match the accent. An accent that would clash moves the clashing status, as In progress does for Blue.
- The accent is used sparingly: one primary button per area, the selection, and links. A screen that is mostly accent has no accent.

### Measured contrast

Against the card surface, by WCAG 2.2. Body text needs 4.5:1, and large text, icons, and control borders need 3:1. Light is also measured on the page background, where group boxes put their text.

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

## Space and size

- A 4px grid. The spacing tokens `--space-1` to `--space-7` (4 to 40px) are the only gaps.
- List rows are about 32px tall. Buttons and fields are 32px tall.
- Anything you can click is at least 24 by 24px (WCAG 2.5.8). Icon-only buttons are 28 to 32px square even when the icon is 16px.
- Text lines stay under about 80 characters. A long paragraph gets a maximum width, not the full pane.

## Shape and depth

| Token | Value | Use |
| --- | --- | --- |
| `--radius-small` | 3px | Selection, sidebar items, chips. |
| `--radius` | 4px | Buttons, fields, the help strip. |
| `--radius-large` | 5px | Group boxes and cards. |
| `--radius-dialog` | 8px | Dialogs. |

- One layer of cards on the page. Inside a card, rows are split by thin dividers, never by an inner box.
- A group box has a 1px frame with its title set into the top edge, as in Breeze. Its status and a Suggested next mark sit on the same edge.
- Depth on dark comes from a lighter surface, not a shadow. A small shadow is allowed on cards, a larger one only on dialogs and menus.
- The selected item is a tinted fill (`accent-soft`) with a 1px accent border, not a solid accent block.

## Icons

Lucide (`lucide-react`), line icons with a 1.75 stroke.

| Place | Size |
| --- | --- |
| Inline in text, list rows, statuses | 16px |
| Buttons and the toolbar | 18px |
| Sidebar (the Places panel) | 22px |

- An icon takes the color of its text, or its status color. Not the accent, unless it is part of the accent action.
- One concept, one icon, everywhere. The mapping lives once, in the ui-kit's `Icon` (`packages/ui-kit/src/Icon.tsx`), not chosen per screen. A page names the concept (`<Icon name="move" />`) and never imports Lucide itself.
- An icon-only button has an accessible name (`aria-label`) and a tooltip with the same words.
- An icon goes next to a label. It does not replace a label the everyday user needs.

## Pieces in Breeze terms

How the pieces in [direction.md](direction.md) map to Breeze.

| Piece | Breeze form |
| --- | --- |
| Shell sidebar | Places panel: 22px icons, the selection as a tinted fill with an accent border, section names in grey and normal case. |
| Activity indicator | Status bar along the bottom of the window, as in Dolphin: the running job, its progress, and how long is left. |
| Page header | Toolbar strip: the path above (Dealphabet › De-Google Gmail › Move, as Dolphin's location bar), the title and its status, one short line beside it, actions on the right, a 1px line below. |
| Settings | System Settings form layout: one centered column of group boxes. Each setting is a label with a colon on the left, the control beside it, and its note underneath. |
| Overview block | Group box with its title, status, and Suggested next set into the frame. |
| Step help strip | Inline message in the info tone (blue tint, blue border, info icon), with Hide on the right. |
| Status pill | An icon and a word in the status color. No filled pill. |
| Button | Framed, with a faint top-to-bottom gradient. The default (accent) button has an accent border and tint, as Breeze marks the default button. Danger is a framed button with danger text. |
| Progress | A 6px bar with a frame, filled in the status color. |
| Dialog | 540 wide, 8px corners, the one shadowed surface, over a dimmed page. |

## States

Every piece is drawn in each state it can have. These are not polish for later.

- **Hover:** a faint tint (`--tint`) on rows and buttons. Nothing moves.
- **Focus:** a 2px accent ring with a 1px gap, on `:focus-visible`. Never removed, never replaced by a color change alone.
- **Selected:** the tinted fill with an accent border.
- **Disabled:** faint text, no hover. Say why nearby, as [choices.md](choices.md) asks ("Needs the new account").
- **Empty, loading, failed, paused:** drawn on the frame, in words, with the next thing to do.

## Motion

- 120 to 200ms, ease-out, for hover, expand, and collapse. A dialog fades and rises by a few pixels.
- Progress bars and the activity indicator move. Nothing else moves on its own.
- With `prefers-reduced-motion`, every transition is instant except progress.

## Keyboard and screen readers

- Every action works from the keyboard, in reading order. Lists move with the arrow keys.
- Use the real element: a `button` for an action, a link for navigation, a list for a list.
- A status change that matters (a job finished, a copy failed) is announced through a polite live region.
- Text can grow to 200% without anything being cut off. The narrow-window rules in [choices.md](choices.md) already make room for this.

## Light and dark

- The frames are drawn dark. Light is the same tokens with other values, not a second set of frames.
- Check a new color in both before it is used. The contrast table above is the bar.
- Never invert a screenshot to make the other theme.

## Sources

The rules above draw on these. Where they disagree, this file is the decision.

- [KDE Human Interface Guidelines](https://develop.kde.org/hig/), the Breeze look and its pieces.
- [WCAG 2.2](https://www.w3.org/TR/WCAG22/): contrast (1.4.3, 1.4.11), target size (2.5.8), focus visible (2.4.7), reflow and text resize (1.4.4, 1.4.10).
- [Lucide](https://lucide.dev/guide/), icon sizing and stroke.
- [Fluent 2 design tokens](https://fluent2.microsoft.design/design-tokens), global and alias token layers.
- [Atmos: dark mode practices](https://atmos.style/blog/dark-mode-ui-best-practices) and [uxcel: dark mode principles](https://uxcel.com/blog/12-principles-of-dark-mode-design-627), desaturated accents and depth by lighter surfaces.
