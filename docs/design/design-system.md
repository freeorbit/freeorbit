# Design system

How every screen is organized and works, in every look: layout, window sizes, tokens, type, color rules, spacing, shape, icons, pieces, states, motion, and accessibility. Frames and UI code follow it. Dated choices and their reasons are in [decisions.md](../log/decisions/).

What a look sets is not here (split 2026-11-08, APP-39). Each look has its own file in [looks/](looks), with its typeface and sizes, the colors of its themes, corners, depth, icons, and how it draws each piece. A new look adds one file there and changes nothing in this one. How looks, themes, preferences, and tokens fit together is in [theming.md](theming.md).

| Look | File |
| --- | --- |
| Freeorbit, the default | [looks/freeorbit.md](looks/freeorbit.md) |
| Breeze, in the style of KDE Plasma | [looks/breeze.md](looks/breeze.md) |

The detail a screen is built from has its own files (D-DS-065, 2026-11-22). A value none of them holds is not guessed: it goes in the gap register first.

| File | What it holds |
| --- | --- |
| [pieces/](pieces) | Each piece's forms, sizes, parts, tokens, and keys: [controls](pieces/controls.md), [feedback](pieces/feedback.md), [content](pieces/content.md), [layout](pieces/layout.md), and [the shell](pieces/shell.md) |
| [states.md](states.md) | How each piece is drawn in each state |
| [spacing.md](spacing.md) | Which space token goes where, and the fixed sizes |
| [gaps.md](gaps.md) | Where the system, the ui-kit, and the frames disagree, and what is not specified yet |
| [brand.md](brand.md) | The name, the icon, and the voice |

Freeorbit's designer role is held by someone who is not a designer. The agent proposes the layout, and the designer judges whether the screen is understandable, not its type, spacing, or color.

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
  - A single column, such as Settings, scrolls as one, under its page header, which stays in place (D-DS-216). Below the breakpoint, stacked containers scroll as one page.
  - When a new design leaves it unclear which part should scroll, ask the designer.
- **Panels you can widen** above the breakpoint (D-DS-041 to D-DS-043, added 2026-11-19):
  - The list-detail splits (Checklist, Catalog, Requests), Tell's people beside the message, and the assistant panel each have a pane handle on the shared edge. The shell sidebar and a part page's steps keep their width.
  - A list goes from 240 to 600 wide, and the item beside it never goes under 480. The assistant panel goes from 280 to 600, and the page beside it keeps 720, so at 1280 wide it stays 340 (D-DS-044). When the window narrows, the dragged side gives way first, down to its minimum.
  - Each screen keeps its width in the window's local storage, so it survives a restart. Until one is dragged, the default width holds, such as Requests' narrower list beside the assistant.
  - Below the breakpoint there is no handle; the stacked layout comes back to the dragged width when the window widens.
- The rules live once, in the ui-kit and in `frame.css`. A plugin page uses those pieces and does not add its own breakpoints.
- Every frame is rendered at both sizes. The designer reviews the wide one. The agent reads both and fixes anything that clips or overflows before handing it over.

## How a design changes

- Start from the story the screen fails. If no story is failing, do not add decoration.
- Change one pattern, then update the frames that use it. Do not restyle every screen one by one.
- A loop is: adjust the stories if the job changed, redraw the affected frames, update the screen index, then update architecture and implementation only for what those frames changed.
- The review question is "can I tell what is going on, and what I can do here?"
- **Nothing is guessed.** When a screen needs a size, a state, a gap, or a piece these files lack, add a row to [gaps.md](gaps.md) and ask the designer. The answer goes into the system, and then the screen uses it.

## Tokens first

Every value a screen uses is a token: the layout scale and preferences in `packages/ui-kit/src/tokens.css`, and each look's values in `packages/ui-kit/src/looks/`. Frames read the same files through `frame.css`. Tokens come in three tiers, primitive, semantic, and component, and who reads which is in [theming.md](theming.md) (CS-THEME).

- A page uses semantic tokens (`--color-text-muted`, `--color-status-done`), never a palette value or a raw hex. A ui-kit piece also reads its own component tokens, so a look can change one piece.
- No raw look value in a component: font size and weight, letter spacing, line height, corner, border width, shadow, small spacing, or motion. Raw sizes are for layout only. If a value is missing from the scale, add a token or use the nearest step. Do not add an 11px or 13px one-off.
- A plugin never defines its own colors. It uses the shell's tokens, so the user's appearance choice reaches it.
- New tokens get a name for their job (`--color-line-input`), not their look (`--grey-3`).

This is also how customization works (APP-26, APP-39): a look, a theme, density, the UI font and its size, and corners are each a different set of token values, not a different stylesheet.

## Type

- One typeface and two weights per look, normal and strong, as tokens. The sizes are tokens by job: small (captions, row values, timestamps, hints), body (everything else), heading (group box titles, list-detail item titles), and title (the page title).
- Sentence case everywhere, buttons and titles included. Uppercase labels only for the small section labels that already use them.
- Numbers that change in place (counts, percentages) use tabular figures (`font-variant-numeric: tabular-nums`) so they do not jump.

Each job has its line height and letter spacing, so no screen picks its own:

| Text | Line height | Letter spacing |
| --- | --- | --- |
| A title, a heading, a row, a tag, a tooltip | `--line-height-tight` | None |
| Running text: a paragraph, a note, a help strip | `--line-height-body` | None |
| A lead under a title, a letter | `--line-height-loose` | None |
| A small uppercase label: a section, a table head, a group in a list | The text's own | `--letter-spacing-label` |
| A mark inside a small box | `--line-height-none` | None |

## Color

A look's themes set the values. These rules hold for every theme.

- Every theme has a dark and a light version. Dark is the default and what the frames show.
- The greys are the same for every accent, so changing the accent never retints the page. The accent is the user's choice on every look and theme.
- Color is never the only signal. A status is always an icon and a word, and the color only supports them.
- The danger color is for delete and for failure. It is never used to draw attention to anything else.
- Not started is muted grey, not a color. Most of a long journey is not started, and it should be quiet.
- No status color may match the accent. An accent that would clash moves the clashing status.
- The accent is used sparingly: one primary button per area, the selection, and links. A screen that is mostly accent has no accent.

### Contrast

Every theme is measured against its card surface, by WCAG 2.2, and against its page background where text sits on it. Body text, secondary text, muted text, the accent, and every status need 4.5:1. Large text, icons, and control borders (`--color-line-input`) need 3:1. Faint is for disabled text and decoration only, and may fail. Each look's file keeps its measured table.

## Space and size

- A 4px grid. The spacing tokens `--space-1` to `--space-7` (4 to 40px) are the only gaps. Which one goes between what is in [spacing.md](spacing.md).
- List rows, buttons, and fields share one control height, a token the look and the density set.
- Anything you can click is at least 24 by 24px (WCAG 2.5.8). Icon-only buttons are 28 to 32px square even when the icon is 16px.
- Text lines stay under about 80 characters. A long paragraph gets a maximum width, not the full pane.

## Shape and depth

- Corners, border widths, circles, and shadows are tokens, set by the look (APP-39).
- One layer of cards on the page. Inside a card, rows are split by thin dividers, never by an inner box.
- The selected item is never a solid accent block, so its text stays readable.

## Icons

A look picks one of the icon sets the app bundles, and its sizes and stroke are tokens. A small size goes inline in text, list rows, and statuses, a medium one in buttons and the toolbar, and a large one in the sidebar.

- An icon takes the color of its text, or its status color. Not the accent, unless it is part of the accent action. The one exception is the Freeorbit look's Assistant star, in its star yellow (D-DS-175).
- A look may draw a few concepts with glyphs of its own, as the Freeorbit look does (D-DS-174, [icons.md](icons.md#the-freeorbit-looks-own-glyphs)). The concept and its meaning never change with the look.
- One concept, one icon, everywhere. The mapping lives once, in the ui-kit's `Icon` (`packages/ui-kit/src/content/Icon/Icon.tsx`), not chosen per screen. A page names the concept (`<Icon name="move" />`) and never imports an icon library itself.
- An icon-only button has an accessible name (`aria-label`) and a tooltip with the same words.
- An icon goes next to a label. It does not replace a label the everyday user needs.
  - The one exception is a repeated mark on a list row, from a fixed set: a row's guide, its suggested task, its category's source, or a request's kind (D-DS-150, D-DS-151).
  - Such an icon has a tooltip and a read-aloud name with the same words, and the screen's help strip holds its legend (D-DS-149). Statuses, actions, and money keep their words.

## Pieces

A screen is built from these. A dashboard is these pieces on one screen. A new piece needs a reason.

- Each piece is drawn once, in the ui-kit, and the app and every plugin use it from there (CS-SHARE, 2026-11-08). A page does not draw its own button, field, choice, menu, tab, or box, or resize one with its own class. A size or a state a piece lacks is added to the piece.
- In the frames, one control is drawn one way: the same words carry the same icons in every frame.
- `pnpm check` runs `pnpm design:controls`, which fails a screen that draws its own control or box (D-DS-136) and a control drawn two ways in the frames. A deliberate exception goes in `tools/design/controls-allow.json` with its reason.

What each piece holds is the same in every look. How a look draws it is in that look's file, through the piece's component tokens. Each ui-kit piece's forms, sizes, and tokens are in [pieces/](pieces).

| Piece | What it holds |
| --- | --- |
| Shell sidebar | Installed plugins, Catalog, and Settings. |
| Assistant button | Icon only, in the window's top right corner, with a tooltip and a label read aloud. It stays there whether the panel is open or closed. Outlined is closed, and filled with the accent is open. It shows only while the assistant is on. |
| Status bar (the activity indicator) | Running jobs, with a count, progress, and a link to each job's part. "Nothing running" when idle. |
| Page header | The path (Freeorbit › Uplink › Move), the title, and one short explanation. |
| Overview block | Title, status, one line of what it holds, main action, and a "Suggested next" or "Needs ..." note when it applies. |
| Step help strip (APP-23) | A bold "About ..." line and one or two lines of help. It sits at the top of the open step's pane, or under the page header where there is no pane. Once hidden, "About this step" brings it back. |
| Guide document (APP-24) | Ordered sections in the open service, in one bordered box with thin lines between them. A header row has a chevron, a bold title, and a short summary when collapsed, and the whole row toggles. A section may end with quiet link buttons with an outbound arrow, whose label and address come from the guide. A pasted note uses the same place and has no buttons. |
| Assistant reply | Paragraphs, bold, headings at body size, lists, and tables, on the panel with no box. Only the user's question has a bubble. Guide proposals use the guide document, with a whole address under each link's label and the host in bold. |
| List row | Name, one supporting line, trailing status or quiet action. |
| List-detail split | A grouped list on the left, the selected item on the right, with a pane handle between them. Below the breakpoint the list sits above the item. |
| Pane handle | The edge between two panels you can widen, in the gap between them. Nothing is drawn at rest; on hover, focus, or drag a thin accent line shows and the pointer becomes a resize arrow. A double-click puts the width back. |
| List group | One group of a list-detail list: a head that opens and closes it, with its name and count, and its rows in one framed box. |
| Part layout | A part page's steps on the left with their status, the open step on the right. Below the breakpoint the steps wrap into rows above the open step. |
| Table | Rows under column heads, always in its own frame (D-DS-141). The first column names the row. |
| Link | Words that go somewhere, quiet in the window's chrome and accent in content. |
| Tooltip | A short line above one piece, on hover and on keyboard focus. |
| Button | One accent button for the expected action, quieter buttons for the rest, danger only for delete. |
| Select | Pick one from a list. A framed button with a chevron opens a raised list, and the chosen item has the tinted fill and accent border. A long list adds a search field at the top of the open list and may head its items in groups, as the country list does. A native `<select>` is not used, because its open list ignores the theme. |
| Refused value | The field gets a stronger border, and a RefusedLine under it, with a small "!" badge, says what is wrong and gives an example. |
| Error line | What went wrong, in one line, in the danger color, near the action that failed. Pages and dialogs use the same piece. It is announced to screen readers. |
| Status | Not started, in progress, waiting on you, done, failed, skipped. |
| Progress | How far a job has run, or a share of a list by status, as stacked fills. It is read out as progress unless its words sit beside it. |
| Dialog | A confirmation with its consequence. |
| Placeholder | What a pane shows when it is empty, loading, failed, or paused: an icon, two lines, and at most one main action (D-DS-067). |
| Menu | The raised list under a control. There are no right-click menus (D-DS-070). |
| Scrollbar | One thin scrollbar for every scrolling area, in every theme (D-DS-069). |

## States

Every piece is drawn in each state it can have. These are not polish for later. Each look sets how a state is drawn, and these hold in every look. What each piece draws today, state by state, is in [states.md](states.md).

- **Hover:** a faint change on rows and buttons. Nothing moves.
- **Pressed:** the control answers the click at once, with a darker fill.
- **Focus:** a visible ring on `:focus-visible`. Never removed, never replaced by a color change alone.
- **Selected:** clearly marked, and not by color alone.
- **Disabled:** faint text, no hover, and no fade. Say why nearby ("Needs the new account").
- **Refused:** a stronger border and a line that says what is wrong. Never the danger color.
- **Empty, loading, failed, paused:** drawn on the frame, in words, with the next thing to do, as a [Placeholder](pieces/feedback.md#placeholder).

## Motion

- Short and calm, 100 to 400ms on the scale of D-DS-167, with only position and opacity moving, and never a bounce ([research](../research/motion.md)). The one exception is a drawn tick, whose clip opens once per change (D-DS-170).
- What moves (D-DS-168): a page or a tab's content crossfades, the tab indicator grows in, a row arriving rises in, a tick draws, a section opens, progress moves to its value, and a loading placeholder pulses. A part turning Done glows once (D-DS-170).
- Progress bars, the activity indicator, a busy mark, and a loading pulse move on their own. Nothing else does.
- Reduce motion (APP-26.14) follows the system until changed. The shell sets `data-motion="reduce"`, and every motion is instant except progress.

## Keyboard and screen readers

- Every action works from the keyboard, in reading order. Lists move with the arrow keys.
- A pane handle is a focusable separator, read aloud with its name and width. Left and Right move it 16px, with Shift 64px; Home and End go to its limits; Enter puts the width back.
- Use the real element: a `button` for an action, a link for navigation, a list for a list.
- A status change that matters (a job finished, a copy failed) is announced through a polite live region.
- Text can grow to 200% without anything being cut off. The [narrow-window rules](#every-size-of-window-app-25) already make room for this.

## Light and dark

- The frames are drawn dark, in the default look. Light, another theme, or another look is the same tokens with other values, not a second set of frames.
- Check a new color in both before it is used. The contrast bar above is the bar.
- Never invert a screenshot to make the other theme.

## Sources

The rules above draw on these. Where they disagree, this file is the decision. Each look's file lists its own sources.

- [WCAG 2.2](https://www.w3.org/TR/WCAG22/): contrast (1.4.3, 1.4.11), target size (2.5.8), focus visible (2.4.7), reflow and text resize (1.4.4, 1.4.10).
- [Fluent 2 design tokens](https://fluent2.microsoft.design/design-tokens), global and alias token layers, which the three tiers in [theming.md](theming.md) follow.
