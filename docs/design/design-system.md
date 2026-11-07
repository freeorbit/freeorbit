# Design system

How every screen is organized and how it looks: layout, pieces, type, color, spacing, icons, depth, states, motion, and accessibility. Frames and UI code follow it. Dated choices and their reasons are in [decisions.md](../log/decisions.md). A drawn frame is checked against KDE Dolphin (sidebar, toolbar, lists, status bar) and KDE System Settings (group boxes and settings forms). Those two are only for checking a frame, not for copying.

Ken is not a designer. The agent proposes the layout, and Ken judges whether the screen is understandable, not its type, spacing, or color.

## The look in one paragraph

Classic KDE Breeze, as in Dolphin or Kate, with a soft blue accent on neutral Breeze greys. A sidebar like Dolphin's Places panel, a toolbar strip at the top of each page, group boxes with their title set into the frame, framed buttons, and a selection drawn as a tinted fill with an accent border. One layer of cards, never boxes inside boxes. Calm, honest, and compact, but a touch roomier than stock Breeze for the everyday user.

## How a screen is organized

A plugin is a place, not a tunnel. Opening one lands on an overview: every part of the journey is a labeled block with its status. The person opens any part in any order and comes back. The move lasts weeks, so people leave and return, and need to see the whole thing at a glance.

```mermaid
flowchart LR
  shell[Shell sidebar] --> overview[Plugin overview]
  overview --> partPage[Part page with its path]
  partPage --> overview
  overview --> accounts[Accounts list-detail]
  accounts --> overview
  shell --> catalog[Catalog]
  shell --> settings[Settings]
```

- **Shell.** The left sidebar lists the installed plugins, then Catalog, with Settings at the bottom. Moving between plugins is one click.
- **Overview.** Each block has a title, its status, and its main action. Overall progress, the Suggested next block, and running jobs sit above the blocks. Uplink has four blocks: Prepare, Move, Accounts, and Finish.
- **Suggested next, not next-only.** One block or action is marked as the suggested next one, and the rest stay on screen. A part that cannot start yet stays visible, says what it needs, and links to that part.
- **Parts open as full pages**, with the path above the title, their own status and actions, and a way back to the overview. A part's steps are on the left with their status, and the open step is on the right. Accounts uses tabs instead, so its left column can hold the service list.
- **Not a wizard.** A person can leave a part, come back, and change an earlier choice without finishing a sequence first. Do not lay a screen out as only the next step. Put the other actions that belong there on the screen: status, a list, a choice, a way back.
- **Several blocks are in bounds.** A dashboard, a stats table, and a checklist on one screen are fine. Simplicity means each block has a clear job and a label. Density is medium: not a compact power-tool table, not a few large consumer tiles. When a screen feels too simple, add the missing story information (a count, a table, a choice, a warning, progress, an error), not decoration.
- **One accent action.** One accent button is the action we expect most often. Other actions stay on the screen as quieter buttons.
- **Everyday words on the default path.** IMAP, mbox, and app passwords appear only on options marked Advanced. A plugin decides how it shows its advanced options: they sit on the part page they belong to, with the Advanced tag, not as separate journeys.
- **Destructive confirmations** (delete data, delete the mailbox, uninstall) are their own screens, with the consequence written on them.
- **First run** is one full privacy screen, then the catalog. It can be reopened from Settings.
- **Long jobs are visible from anywhere**: on their block, on their page, and in the status bar.
- **AI is inline and additive.** With AI on, small Explain, Draft, or Ask buttons sit next to the item they help with and open a right-side panel. Ask covers a whole list, such as the providers, and offers suggested prompts. With AI off the buttons are absent and nothing else changes.

## Every size of window (APP-25)

- The window can be from 800 by 560 up to full screen. A screen is drawn for 1280 by 800 and must still work at 800 by 560.
- One breakpoint, at about 1100 wide. Below it: the sidebar narrows, a part page's steps wrap into rows above the open step, so none is out of view, the overview's blocks stack in one column, a list sits above its detail, and the assistant panel slides over the page instead of beside it.
- Nothing has a fixed width that can push past the window. A field, a list, or a column has a maximum width and shrinks below it. Text wraps. A wide table scrolls inside its box.
- The page scrolls when it is taller than the window. The sidebar does not scroll with it.
- **Side-by-side containers scroll on their own** above the breakpoint, so scrolling one never carries the other away (added 2026-11-05):
  - A list beside its detail, a part page's step list beside the open step, and Tell's people beside the message each scroll alone.
  - Inside a container, what you act on stays in place while a long list under it scrolls, such as the Companies search above its results.
  - A single column, such as Settings, scrolls as one page. Below the breakpoint, stacked containers scroll as one page.
  - When a new design leaves it unclear which part should scroll, ask Ken.
- The rules live once, in the ui-kit and in `frame.css`. A plugin page uses those pieces and does not add its own breakpoints.
- Every frame is rendered at both sizes. Ken reviews the wide one. The agent reads both and fixes anything that clips or overflows before handing it over.

## How a design changes

- Start from the story the screen fails. If no story is failing, do not add decoration.
- Change one pattern, then update the frames that use it. Do not restyle every screen one by one.
- A loop is: adjust the stories if the job changed, redraw the affected frames, update the screen index, then update architecture and implementation only for what those frames changed.
- The review question is "can I tell what is going on, and what I can do here?"

## Tokens first

Every value a screen uses is a token in `packages/ui-kit/src/tokens.css`. Frames read the same file through `frame.css`.

- A component uses semantic tokens (`--color-text-muted`, `--color-status-done`), never a palette value or a raw hex.
- No raw font size, radius, or shadow in a component. If a size is missing from the scale, add a token or use the nearest step. Do not add an 11px or 13px one-off.
- A plugin never defines its own colors. It uses the shell's tokens, so the user's appearance choice reaches it.
- New tokens get a name for their job (`--color-line-input`), not their look (`--grey-3`).

This is also how customization works (APP-26): the color scheme, density, the UI font and its size, and corners are each a different set of token values, not a different stylesheet.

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

## Pieces

A screen is built from these. A dashboard is these pieces on one screen. A new piece needs a reason.

- Each piece is drawn once, in the ui-kit, and the app and every plugin use it from there (CS-SHARE, 2026-11-08). A page does not draw its own button, field, choice, menu, tab, or box, or resize one with its own class. A size or a state a piece lacks is added to the piece.
- In the frames, one control is drawn one way: the same words carry the same icons in every frame.
- `pnpm check` runs `pnpm design:controls`, which fails on a page style that draws its own framed control and on a control drawn two ways in the frames. A deliberate exception goes in `tools/design/controls-allow.json` with its reason.

| Piece | What it holds | Breeze form |
| --- | --- | --- |
| Shell sidebar | Installed plugins, Catalog, and Settings. | Places panel: 22px icons, the selection as a tinted fill with an accent border, section names in grey and normal case. |
| Assistant button | Icon only, in the window's top right corner, with a tooltip and a label read aloud. It stays there whether the panel is open or closed. Outlined is closed, and filled with the accent is open. It shows only while the assistant is on. | A panel toggle. |
| Status bar (the activity indicator) | Running jobs, with a count, progress, and a link to each job's part. "Nothing running" when idle. | Along the bottom of the window, as in Dolphin: the running job, its progress, and how long is left. |
| Page header | The path (Freeorbit › Uplink › Move), the title, and one short explanation. | Toolbar strip: the path above, as Dolphin's location bar, the title and its status, one short line beside it, actions on the right, a 1px line below. |
| Settings | One setting per row. | System Settings form layout: one centered column of group boxes. Each setting is a label with a colon on the left, the control beside it, and its note underneath. |
| Overview block | Title, status, one line of what it holds, main action, and a "Suggested next" or "Needs ..." note when it applies. | Group box with its title, status, and Suggested next set into the frame. |
| Step help strip (APP-23) | A bold "About ..." line and one or two lines of help. It sits at the top of the open step's pane, or under the page header where there is no pane. Once hidden, "About this step" brings it back. | Inline message in the info tone (blue tint, blue border, info icon), with Hide on the right. |
| Guide document (APP-24) | Ordered sections in the open service, in one bordered box with thin lines between them. A header row has a chevron, a bold title, and a short summary when collapsed, and the whole row toggles. A section may end with quiet link buttons with an outbound arrow, whose label and address come from the guide. A pasted note uses the same place and has no buttons. | One bordered box. Numbered steps use small round badges. |
| Assistant reply | Paragraphs, bold, headings at body size, lists, and tables, on the panel with no box. Only the user's question has a bubble. Guide proposals use the guide document, with a whole address under each link's label and the host in bold. | A table scrolls inside its box. |
| Why it is on your list | A small block above a service's guide: the message count and years, then the domains and addresses seen in the archive. | Small chips. |
| List row | Name, one supporting line, trailing status or quiet action. | About 32px tall, split by thin dividers. |
| List-detail split | A grouped list on the left, the selected item on the right. Below the breakpoint the list sits above the item. | Selection as a tinted fill with an accent border. |
| Part layout | A part page's steps on the left with their status, the open step on the right. Below the breakpoint the steps wrap into rows above the open step. | |
| Request path | A Downlink request's stages in a row (Ask, Send, Wait, Follow up), each with its status, the open one selected. It wraps in a narrow pane. | Like the part layout's steps, laid in a row. |
| History | Dated lines of what happened, the date in a narrow column. | Small text, tabular dates. |
| Table | Counts and comparisons. | |
| Button | One accent button for the expected action, quieter buttons for the rest, danger only for delete. | Framed, with a faint top-to-bottom gradient. The default (accent) button has an accent border and tint, as Breeze marks the default button. Danger is a framed button with danger text. |
| Error line | The reason an action failed, in the danger color, under what it belongs to. It is announced to screen readers. | Inline message. |
| Select | Pick one from a list. A framed button with a chevron opens a raised list, and the chosen item has the tinted fill and accent border. A long list adds a search field at the top of the open list and may head its items in groups, as the country list does. A native `<select>` is not used, because its open list ignores the theme. | Breeze combo box, filtered when long. |
| Refused value | The field gets a stronger border, and a line under it with a small "!" badge says what is wrong and gives an example. | Does not use the danger color. |
| Error line | What went wrong, in one line, near the action that failed. Pages and dialogs use the same piece. | Danger text, with no box or icon. |
| Status | Not started, in progress, waiting on you, done, failed, skipped. | An icon and a word in the status color. No filled pill. |
| Progress | How far a job has run. | A 6px bar with a frame, filled in the status color. |
| Dialog | A confirmation with its consequence. | 540 wide, 8px corners, the one shadowed surface, over a dimmed page. |

## States

Every piece is drawn in each state it can have. These are not polish for later.

- **Hover:** a faint tint (`--tint`) on rows and buttons. Nothing moves.
- **Focus:** a 2px accent ring with a 1px gap, on `:focus-visible`. Never removed, never replaced by a color change alone.
- **Selected:** the tinted fill with an accent border.
- **Disabled:** faint text, no hover. Say why nearby ("Needs the new account").
- **Empty, loading, failed, paused:** drawn on the frame, in words, with the next thing to do.

## Motion

- 120 to 200ms, ease-out, for hover, expand, and collapse. A dialog fades and rises by a few pixels.
- Progress bars and the activity indicator move. Nothing else moves on its own.
- With `prefers-reduced-motion`, every transition is instant except progress.

## Keyboard and screen readers

- Every action works from the keyboard, in reading order. Lists move with the arrow keys.
- Use the real element: a `button` for an action, a link for navigation, a list for a list.
- A status change that matters (a job finished, a copy failed) is announced through a polite live region.
- Text can grow to 200% without anything being cut off. The [narrow-window rules](#every-size-of-window-app-25) already make room for this.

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
