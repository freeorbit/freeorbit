# Pieces: content

What each piece in `packages/ui-kit/src/content/` holds, its forms, and the tokens that draw it, read from its styles on 2026-11-22. These pieces show what a page is about: rows, guides, replies, and labels.

How a piece looks in each state is in [states.md](../states.md#the-rules), its gaps and padding in [spacing.md](../spacing.md), and what is missing in [gaps.md](../gaps.md).

## Icon

Every icon the app draws, named by what it stands for. One concept has one icon everywhere, as in [the design system](../design-system.md#icons).

| Size | Pixels | Where |
| --- | --- | --- |
| `small`, the default | 16 | Inline in text, list rows, statuses |
| `medium` | 18 | Buttons and the toolbar |
| `large` | 22 | The sidebar |

- **Drawn** in the color of its text, with the look's `--icon-stroke`.
- **Decoration.** It is hidden from screen readers. An icon-only button carries the name.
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
- **A look sets** `--list-group-border`, `--list-group-radius` (default `--radius-large`), and `--list-group-fill` (gap 27).
- **Keyboard.** The head is a `button` with `aria-expanded`.

## InfoList

Rows that show facts and are not picked: a title, one supporting line, and a trailing value or quiet action.

| Form | Drawn as |
| --- | --- |
| `cards` | Each row its own framed card, `--space-3` apart |
| `joined` | All rows in one frame, with `--color-border` lines between them |

- **Row.** `InfoRow` holds a strong `title`, a muted small `detail`, and a small `trailing` in secondary text.

## OverviewBlock

One part of a plugin's overview, as a group box: its title, status, and Suggested next sit in the top edge of the frame.

| Part | Drawn as |
| --- | --- |
| Title | `--font-size-heading`, strong, with an optional icon, set into the frame's top edge |
| Status | A [Status](feedback.md#status) on the same edge |
| Suggested next | Small uppercase accent words at the edge's right end, and the frame turns `--color-accent-strong` |
| `aside` | Small muted words at the edge's right end, when it is not the suggested one |
| Summary | One small muted line |
| Steps | Rows at least `--row-height` tall: the step's name, and its status at the right in small secondary text |
| Foot | The main action and a small muted note, pinned to the bottom so blocks side by side line up |

- **Sits on** the page background, not on a card.
- **A look sets** nothing of its own (gap 28). The frame and title repeat [GroupBox](layout.md#groupbox)'s (gap 37).

## Guide

A service guide (APP-24): one framed box of sections, each open at first.

| Part | Drawn as |
| --- | --- |
| Section header | A chevron, a strong heading, and, when closed, a faint small summary such as "2 steps · 1 link" |
| Body | A paragraph, or numbered steps, each with a [StepNumber](#stepnumber), indented `--space-7` |
| Links | Quiet buttons with an outbound arrow, which wrap |
| Sources | Under the last section: small named links, and the date it was checked at the right |

- **A link that does not open**, such as an `http` one, shows as plain text: its label and address.
- **Note.** `GuideNote` shows one pasted note in the same box, with no sections or buttons.
- **A look sets** `--guide-border` and `--guide-radius` (gap 27).
- **Keyboard.** A header is a `button` with `aria-expanded`. A source's whole address shows on focus as on hover.

## GuideTabs

A guide's task tabs (APP-24): each tab is a guide of its own, drawn below the tabs in one framed box.

| Part | Drawn as |
| --- | --- |
| Tab | Small secondary text, with an accent line under the open one |
| Suggested | A small framed accent mark after a tab's name |
| Add a task | Accent words with a plus at the row's end. It opens a name field `--task-name-width` (160px) wide in the row. |

- **Scrolling.** Above the breakpoint the guide scrolls inside the box, which is at least `--guide-min-height` (160px) tall. Below it the page scrolls as one.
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
| Table | A framed box that scrolls sideways, small text, muted strong headers, lines between rows |

- **Never markup.** The words are drawn as text, so a reply cannot add elements to the page.
- **Keyboard.** A table's box takes focus, so the arrow keys scroll it.

## Table and History

Two pieces that pages draw themselves today and that move into the ui-kit in 38z (D-DS-071, gap 30). Their specs are written here from those page styles at the move.

- **Table** holds counts and comparisons. Reply's table is the only one in the ui-kit today.
- **History** holds dated lines of what happened, the date in a narrow column.
- **Not pieces.** Request path, the Settings layout, and "Why it is on your list" are page layouts built from pieces, so they have no spec of their own.

## StepNumber

A step's number in a circle, beside a numbered step's words.

- **Drawn as** a circle of `--step-number-size` (20px) with small strong secondary text.
- **A look sets** `--step-number-size`, `--step-number-border`, `--step-number-radius`, and `--step-number-fill`.

## SectionLabel

The small uppercase label above a group, such as "Plugins".

- **Drawn as** muted `--font-size-small` text, uppercase, with `--letter-spacing-label`.

## NoWrap

Words that stay on one line inside running text, such as a date. It draws nothing of its own.
