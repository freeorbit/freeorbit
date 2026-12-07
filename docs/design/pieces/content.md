# Pieces: content

What each piece in `packages/ui-kit/src/content/` holds, its forms, and the tokens that draw it, read from its styles on 2026-11-22. These pieces show what a page is about: rows, guides, replies, and labels.

How a piece looks in each state is in [states.md](../states.md#the-rules), its gaps and padding in [spacing.md](../spacing.md), and what is missing in [gaps.md](../gaps.md).

## Icon

Every icon the app draws, named by what it stands for. One concept has one icon everywhere, as in [the design system](../design-system.md#icons).

| Size | Pixels | Where |
| --- | --- | --- |
| `small`, the default | `--icon-size-small`, 16 | Inline in text, list rows, statuses |
| `medium` | `--icon-size-medium`, 18 | Buttons and the toolbar |
| `large` | `--icon-size-large`, 22 | The sidebar, a placeholder |

- **Drawn** in the color of its text, with the look's `--icon-stroke`.
- **A tone** colors a mark by what it means (D-DS-153): `done` for checked, `waiting` for waiting on you, `failed` only for delete, `muted` for nothing there. The look's table is in [Breeze](../looks/breeze.md#colors-of-the-row-icons).
- **Decoration.** It is hidden from screen readers. An icon-only button carries the name.
- **A mark.** With a `label`, it stands alone on a list row (D-DS-150): the label is its name, read aloud with its row, and shows as a tooltip on hover. It takes no focus (D-DS-161).
- **A look's own glyph.** For a concept the look draws itself, `Icon` draws both its glyph and Lucide's, and the look's `--icon-own` and `--icon-standard` show one; `--icon-star` colours the Freeorbit Assistant's star ([icons.md](../icons.md#the-freeorbit-looks-own-glyphs)).
- **Turning** (D-DS-184). With `turning`, the icon turns once each `--motion-turn`, as a busy button's mark does, while something runs, such as the status bar's running job. Reduce motion stops it.
- **A new concept** is added to the map in `Icon.tsx`. A page never imports the icon library.

## SelectableRow

One row you can pick in a list: a name, one supporting line, and a trailing status.

| Form | For | Drawn as |
| --- | --- | --- |
| Card, the default | A short list of large items | A framed row on `--color-surface`, `--radius-large` corners |
| `flat` | A row of a [ListGroup](#listgroup) | No frame, `--radius-small` corners, `--line-height-tight` (D-DS-045) |

| Part | Drawn as |
| --- | --- |
| `leading` | An icon at the row's start, secondary text color |
| `title` | Strong |
| `detail` | Muted, `--font-size-small`, under the title |
| `trailing` | At the row's end, never shrinking |

- **Narrow.** In a flat row too narrow for both, the trailing status drops under the name (D-DS-059).
- **Read aloud** as an `option`, with `aria-selected`.
- **A look sets** nothing of its own (gap 28).

## ListGroup

One group of a list: a head that opens and closes it, and its rows in one framed box.

| Part | Drawn as |
| --- | --- |
| Head | A chevron, the name, and the count, in small strong muted text. The count is faint. |
| Rows | Flat [SelectableRows](#selectablerow) in one frame, with `--color-border` lines between them |

- **Head override.** `head` takes the head's place, such as reorder arrows, and the group then stays open.
- **Long.** A group that can pass 500 rows takes `rows` in place of children and builds only the rows in view of its scroll box, with the same look; `rows.reveal` scrolls a row into view, such as the open one (D-DS-138, PERF-WINDOW).
- **Frame.** The frame, the fill, and the lines between rows are [Box's framed rows](layout.md#box), so a look sets them once, with `--rows-border`, `--rows-radius`, and `--rows-fill` (D-DS-095).
- **Keyboard.** The head is a `button` with `aria-expanded`. A focused row draws its ring inside the frame (D-DS-124).

## InfoList

Rows that show facts and are not picked: a title, one supporting line, and a trailing value or quiet action.

| Form | Drawn as |
| --- | --- |
| `cards` | Each row its own framed card, `--space-3` apart |
| `joined` | All rows in [Box's framed rows](layout.md#box) (D-DS-095) |

- **Row.** `InfoRow` holds a strong `title`, a muted small `detail`, and a small `trailing` in secondary text.

## ReleaseNotes

An update's release notes in Settings › Updates, as the changelog's template writes them (CH-91, D-DS-219).

| Part | Drawn as |
| --- | --- |
| Box | An `Inset` well, at most `--release-notes-max-height` (240px) tall, in `--color-text-secondary` |
| Summary | A paragraph, `--space-2` below it |
| Heading | A [SectionLabel](#sectionlabel), `--space-3` above it and `--space-1` below |
| Entries | A bulleted list indented `--space-4`, its items `--space-1` apart; `**bold**` in `--color-text`, `--font-weight-strong` |

- **Long notes** scroll inside the box. It takes focus, so the arrow keys scroll it, and it is a region named by `label`.
- **Read, never run.** Only the template's summary, `### ` headings, `- ` entries with their two-space next lines, and `**bold**` are read. Any other line is kept as plain text, and nothing is read as HTML.

## OverviewBlock

One part of a plugin's overview, as a group box: its title, status, and Suggested next sit in the top edge of the frame.

| Part | Drawn as |
| --- | --- |
| Title | `--font-size-heading`, strong, with an optional icon, set into the frame's top edge |
| Status | A [Status](feedback.md#status) on the same edge |
| Suggested next | Suggested's lightbulb and small uppercase accent words at the edge's right end, and the frame turns `--color-accent-strong` (D-DS-159) |
| `aside` | Small muted words at the edge's right end, when it is not the suggested one |
| Summary | One small muted line |
| Steps | Rows at least `--row-height` tall: the step's name, and its status at the right in small secondary text |
| Foot | The main action and a small muted note, pinned to the bottom so blocks side by side line up |

- **Sits on** the page background, not on a card.
- **Frame.** The frame and its title are the [GroupBox](layout.md#groupbox) piece, with Suggested next as its `end` and the accent frame as its `accent`. A look sets nothing more (gap 28).

## Guide

A service guide (APP-24): one framed box of sections, each open at first.

| Part | Drawn as |
| --- | --- |
| Section header | A chevron, a strong heading, and, when closed, a faint small summary such as "2 steps · 1 link" |
| Body | A paragraph, or numbered steps, each with a [StepNumber](#stepnumber), indented `--space-7` |
| Links | Quiet buttons with an outbound arrow, which wrap, each with a [Tooltip](#tooltip) of its address |
| Sources (`GuideSources`) | Under the last section: small named links, each with a [Tooltip](#tooltip) of its whole address, and the date it was checked at the right |

- **A link that does not open**, such as an `http` one, shows as plain text: its label and address.
- **Note.** `GuideNote` shows one pasted note in the same box, with no sections or buttons.
- **A look sets** `--guide-border` and `--guide-radius` (gap 27).
- **Keyboard.** A header is a `button` with `aria-expanded`. A source's whole address shows on focus as on hover.

## GuideTabs

A guide's task tabs (APP-24): each tab is a guide of its own, drawn below the tabs in one framed box.

| Part | Drawn as |
| --- | --- |
| Tab | Small secondary text, with an accent line under the open one |
| Suggested | Suggested's lightbulb in the accent after a tab's name, with Suggested as its tooltip; no word (D-DS-159) |
| Add a task | A text [Button](controls.md#button) with a plus at the row's end, busy while a task is added. It opens a name field `--task-name-width` (160px) wide in the row. |

- **Scrolling.** Above the breakpoint the guide scrolls inside the box, which is at least `--guide-min-height` (224px) tall: about six lines of a guide under its tabs, so a note above it, such as an updated guide, makes the pane scroll as one, not leave two lines between two scrollbars (D-DS-196).
- **In a narrow item pane**, under 480px as beside the assistant, the tabs wrap to two rows. The box is then at least `--guide-min-height-narrow` (224px), room for them and the "No guide yet" box with its buttons; a pane too short for that scrolls (D-GM-179). Below it the page scrolls as one.
- **A look sets** `--task-tab-indicator`, the line's thickness (default `--border-width-strong`).
- **Keyboard.** Each tab is a `button` with `role="tab"`, reached with Tab.

## Reply

The assistant's reply, laid out on its panel with no box of its own.

| Block | Drawn as |
| --- | --- |
| Paragraph | Body text, with bold where the model marks it |
| Heading | Body size, strong |
| Bullets | A round muted dot of `--space-1` before each line |
| Numbered | The number, `--space-2`, then the line |
| Table | The framed [Table](#table) piece, in its `small` text |

- **Never markup.** The words are drawn as text, so a reply cannot add elements to the page.
- **Keyboard.** Its table's box takes focus, so the arrow keys scroll it.

## Table

Rows under column heads (D-DS-071, D-DS-141), always in its own frame, as the Rows frame draws a list. A wide table scrolls inside its box.

| Form | For | Drawn as |
| --- | --- | --- |
| The default | Any rows under column heads | A frame in `--color-border-strong`, `--radius-large` corners, a `--color-tint` head |
| `small` | A table in a narrow place, such as a reply | Cells in `--font-size-small` |
| `TableTick` first | Rows ticked in or left out | A first column as wide as its checkbox; the column after it names the row |
| `named={false}` | Rows whose cells set their own weight | No column in strong text |
| `fixed` | A long name beside set widths | The columns keep the widths set on their cells or `col`s, so the name keeps its ellipsis |

- **Head.** Small muted uppercase words with `--letter-spacing-label`, left-aligned, on the tint.
- **Cells.** Body text in tabular figures. The first column names the row, in strong text.
- **Row.** `TableRow muted` is a row with nothing to show yet, or one left out: muted text, and its name not strong.
- **Long.** A table that can pass 500 rows builds only those in view: `useRowWindow` picks them, and `TableGap` holds the room of the rest, drawing nothing (D-DS-138).
- **Padding.** `--space-1` and `--space-3`, with `--space-2` above the head.
- **A page sets** a column's width on its cells, and the room around the table. With `tabIndex={0}` the box takes focus, so the arrow keys scroll a wide table.
- **A look sets** `--table-border`, `--table-radius`, `--table-head-padding`, `--table-cell-padding`, and `--table-font-size`.
- **Not pieces.** History, Request path, the Settings layout, and "Why it is on your list" are page layouts built from pieces, each drawn by one page, so they have no spec here (D-DS-086).

## Link

Words that go somewhere: a path step, a job in the status bar, a link inside a note.

| Tone | For | Drawn as |
| --- | --- | --- |
| `quiet`, the default | The window's chrome | Secondary text |
| `accent` | Inside content | The accent color |

- **States.** Underlined under the pointer, and the focus ring, as [states.md](../states.md#the-rules) says for a link.
- **`TextLink`** draws an anchor. `linkClass` gives the same drawing to a link the ui-kit cannot render, such as the app router's own.
- **Not a link.** An action that goes nowhere is a text [Button](controls.md#button).

## Tooltip

A short line shown above one piece on hover and on keyboard focus, such as an icon-only button's name or a whole address.

- **Drawn as** a small framed box `--space-1` above its piece, at most `--tip-max-width` (320px) wide, in small text.
- **Never cut off.** While shown it is pinned to the window from its piece's place, on `--layer-tip`, over a dialog too, so a scrolling list or a pane's edge never cuts it off. A piece in the window's right half lines the box up with its right edge.
- **Place.** `above` is the default. `place="below"` puts it under the piece, where there is no room above, as at the top of a page.
- **Words only.** It never holds anything to click, and the pointer passes through it.
- **Read aloud.** The piece is told the line describes it. With no text there is no line, and the piece keeps its place and its focus.
- **Never the system's own tip.** A `title` ignores the theme and the keyboard.
- **Only shown.** `describes={false}` when the piece's name already holds the same words, as a mark's does: the line shows and is not read again (D-DS-161).
- **A look sets** `--tip-border`, `--tip-radius`, `--tip-padding`, `--tip-fill`, `--tip-shadow`, and `--tip-max-width`.

## SuggestedMark

Suggested's lightbulb in the accent, with its words when given, such as "Suggested first" (D-DS-159).

- **Drawn as** the `suggested` icon in the accent tone, then the words in their place's color, `--space-1` apart.
- **Used by** a suggested task tab, alone; an overview part's Suggested next; a checklist group's Suggested first; a Downlink choice's Suggested first. One piece, so they cannot drift (MOD-327).
- **A look sets** nothing of its own.

## NumberedSteps

Steps to follow in order, each with its `StepNumber` (MOD-306).

| Part | Drawn as |
| --- | --- |
| List | An `ol` with no bullets, its steps `--space-3` apart; a page sets `--steps-margin` and `--steps-gap` on its own class to place it |
| Step | The number, then the step's words and what it holds, `--space-3` away and growing to the end; its words start on the number's line, an unstyled paragraph with no margin |

- **Inline.** `inline` sets a step's buttons and hints in one wrapping line beside its number, `--space-2` apart, centered on it.

## StepNumber

A step's number in a circle, beside a numbered step's words.

- **Drawn as** a circle of `--step-number-size` (20px) with small strong secondary text.
- **A look sets** `--step-number-size`, `--step-number-border`, `--step-number-radius`, and `--step-number-fill`.

## SectionLabel

The small uppercase label above a group, such as "Plugins".

- **Drawn as** muted `--font-size-small` text, uppercase, with `--letter-spacing-label`, and `--space-2` below it.
- **Forms.** Above a group, the default. `flush`, with no space below, for a label in a head row or a list of facts.
- **Keys.** `as` names its element: `div`, `span`, or `dt`. A page that needs other space around it sets `--section-label-margin` on its own class, and never draws the label's look again (MOD-322).

## NoWrap

Words that stay on one line inside running text, such as a date. It draws nothing of its own.
