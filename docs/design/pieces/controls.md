# Pieces: controls

What each control in `packages/ui-kit/src/controls/` holds, its forms and sizes, and the tokens that draw it, read from its styles on 2026-11-22. Frames and UI code use these forms and no others.

How each one looks in each state is in [states.md](../states.md#the-rules), its gaps and padding in [spacing.md](../spacing.md), and what is missing in [gaps.md](../gaps.md). A form or size a screen needs and this file lacks is added here first.

## Button

An action. One primary button per area is the expected action, and the rest are quieter.

| Form | For | Drawn as |
| --- | --- | --- |
| `quiet`, the default | Any other action | A frame in `--color-border-strong`, filled with `--button-fill` |
| `primary` | The one expected action | An accent frame, filled with `--button-fill-primary` |
| `outline` | A second action that should still stand out | An accent frame, no fill |
| `text` | An action inside content, such as Edit guide | Accent words, no frame, no padding |
| `plain` | A minor action beside a row, such as Remove | Muted words, no frame, no padding |
| `bare` | Words that open what they name, such as a row's name (UI-040) | The words as they are, in their text's color and weight; no frame, no padding; the row shows hover |
| `danger` | Delete, before it is confirmed | A danger frame and danger words |
| `dangerSolid` | The confirm button of a delete dialog | A danger fill, words in `--color-on-accent` |

| Size | Height | Padding | Text |
| --- | --- | --- | --- |
| `normal` | `--control-height` | `--space-4` | `--font-size-body` |
| `small` | `--control-height-small` | `--space-3` | `--font-size-small` |
| `square`, one glyph with an `aria-label` | `--button-square-size` (default `--control-height-tight`, D-DS-087) | None | `--font-size-small` |
| In `Choices` | `--button-choice-height`, 28px | `--space-3` | `--font-size-body` |
| In `Choices tight` | `--control-height-tight` | `--space-3` | `--font-size-small` |

- **Other props.** `pressed` marks one choice of a set as chosen. `wrap` lets a long label wrap. `inline` underlines a text button inside a sentence.
- **Busy.** `busy` puts a turning mark before the label, mutes the words, and takes no clicks. It is read out as busy.
- **Icon.** An icon goes in the label, before or after the words, `--space-2` away.
- **A look sets** `--button-border`, `--button-radius` (default `--radius`), `--button-padding`, `--button-fill`, `--button-fill-primary`, `--button-choice-height`, and `--button-square-size`.
- **Keyboard.** A real `button`: Enter and Space.

## Field

A line of text, or a box of several lines.

| Form | Height | Text |
| --- | --- | --- |
| `TextField`, normal | `--control-height` | `--font-size-body` |
| `TextField`, small, in a toolbar or a row | `--control-height-small` | `--font-size-small` |
| `TextArea`, `area` | `--field-area-height`, 64px, at least; the user can drag it taller | `--line-height-body` |
| `TextArea`, `letter` | `--field-letter-height`, 160px, at least; the user can drag it taller | `--line-height-loose` |

- **Drawn as** a frame in `--color-line-input` on `--color-bg`. The placeholder is `--color-text-faint`.
- **Label.** A label sits beside it, or it takes an `aria-label`.
- **Refused.** `invalid` draws the refused border. The line under it that says why is a [RefusedLine](feedback.md#refusedline).
- **A look sets** `--field-border`, `--field-radius` (default `--radius`), `--field-padding`, and `--field-fill`.

## SearchField

A search box: the search icon and a bare input inside one frame.

- **Drawn as** a frame in `--color-line-input` on `--color-bg`, `--control-height` tall, with a muted icon.
- **Label.** The label is the placeholder too, unless a placeholder is given.
- **Clear.** While it holds text, an X at its end clears it, one text color stronger on hover (D-DS-054, D-DS-128), with a [Tooltip](content.md#tooltip) under it.
- **Keyboard.** Escape clears it.
- **A look sets** nothing of its own (gap 28).

## Select

Pick one from a list. The browser's own select is not used, because its open list ignores the theme.

| Form | Drawn as |
| --- | --- |
| `field`, the default | A framed button, `--control-height` tall, with a chevron at its end |
| `small` | The same, `--control-height-small` tall |
| `text` | Accent words and a chevron, no frame |

- **Wide.** `wide` fills its row, the pick at the start and the chevron at the end (UI-051).
- **Refused.** `invalid` draws the refused border and sets `aria-invalid`.
- **Text.** The button and its items are `--font-size-small`. An unset one shows its placeholder in muted text.
- **Open list.** A [Menu](#menu) under the button, as wide as its longest item, at most `--menu-max-width` (420px) wide and `--menu-max-height` (300px) tall.
- **Long list.** `search` puts a search field at the top of a list `--menu-search-width` (300px) wide. Items may sit under uppercase group names.
- **A look sets** `--select-border`, `--select-radius`, `--select-padding`, `--select-fill`, and for the open list `--menu-border`, `--menu-radius`, `--menu-fill`, and `--menu-shadow`.
- **Keyboard.** Up or Down opens it and moves through the items. Enter picks, and so does Space when there is no search. Escape and Tab close it.

## Menu

The raised box that opens under a control (D-DS-070). Select's open list and DateField's calendar are both a `Menu`.

- **Drawn as** a box `--space-1` under its control, on `--layer-menu`, filled with `--menu-fill`, with `--menu-border`, `--menu-radius`, and `--menu-shadow`. It fades in and rises.
- **Placed by its parent.** The control's own box is its parent; the control gives it its role, its width, and what it holds.
- **Items** are drawn as [Select](#select)'s: small text, `--radius-small` corners.
- **No right-click menus.** Every action a row has is on the screen, as a button or a link.

## Choice

A tick box, a radio, a card that is one pick of a group, and joined buttons.

| Form | For | Drawn as |
| --- | --- | --- |
| `Checkbox` | Any number of a set | A box of `--check-size` (default `--mark-size`) in `--color-line-input`, its words beside it |
| `Radio` | One of a group | A ring of `--radio-size` (16px), `--border-width-mark` thick |
| `OptionCard` | One of a group, each with a title and what it holds | A framed card with a radio, a strong title, and a small detail line; `quiet` has no frame until picked, then the accent line with no tint |
| `Segmented` | One of two to four short words | Joined buttons in one frame, `--font-size-small` |

- **The real control stays.** The browser's checkbox or radio sits under the drawn one, for the keyboard and screen readers.
- **Mixed.** A tick box that heads a list is mixed when some of its rows are ticked: the accent fill with a dash, 8px wide and `--border-width-strong` thick, in `--color-on-accent`. A click on it ticks every row. It is the `mixed` prop (D-DS-068).
- **With no words**, a tick box or radio sits in a row whose own label holds it.
- **Refused.** A tick box or radio with `aria-invalid` draws the refused border.
- **Joined ends.** The first and last joined buttons round their outer corners with the frame's, less its line, so a selection's inside line is never cut (D-DS-178).
- **A look sets** `--check-border`, `--check-radius`, `--check-fill`, `--check-size`, `--check-dash`, `--radio-size`, `--radio-border`, `--radio-radius`, the card's `--card-border`, `--card-radius`, `--card-padding`, `--card-fill`, `--card-picked-line`, and `--card-picked-fill`, and `--segmented-border`, `--segmented-radius`, and `--segmented-fill`.
- **Keyboard.** The browser's own: Space ticks, and the arrow keys move through a radio group.

## Switch

A setting that is on or off, and takes effect at once.

- **Drawn as** a track of `--switch-width` by `--switch-height` (36 by 20px) with round ends, and a round knob of `--switch-knob-size` (default `--mark-size`) that moves 16px.
- **Label.** Its `label` is read aloud. The row beside it can say the same words.
- **State word.** With `showState`, On or Off follows the track, `--space-2` away, in the row's text, so a settings row does not write it (MOD-364, D-DS-172).
- **A look sets** its three sizes. Its colors have no component tokens (gap 28).
- **Keyboard.** A `button` with `role="switch"`: Enter and Space.

## DateField

A day, shown as `18 Oct 2026` and typed day first, with a month calendar. The browser's date input follows the system's format, so it is not used.

- **Drawn as** a text field `--date-field-width` (150px) wide, with a calendar button of `--control-height-tight` inside its end.
- **Calendar.** A [Menu](#menu) `--calendar-width` (240px) wide under the field, one month at a time, Monday first. Its days are `--control-height-small` tall, and its month arrows `--control-height-tight`.
- **Out of range.** A day before `min` or after `max` is faint and cannot be picked.
- **A look sets** nothing of its own (gap 28).
- **Keyboard.** Enter in the field takes what was typed. In the calendar the arrow keys move the day, Enter picks it, and Escape closes it.

## FormRow

One setting, as KDE System Settings lays it out: the label on the left, the control beside it, and its note underneath.

| Part | Drawn as |
| --- | --- |
| Label | Right-aligned, in a column from 120 to 200px wide |
| Control | Beside the label, `--space-3` away, at least `--row-height` tall |
| Note | Under the control, muted, `--font-size-small` |

- **Stacking.** Rows stack inside a GroupBox, `--space-3` apart.
- **Off.** `off` makes a row that waits on another setting faint: its label, value, and note.
- **Stack.** `stack` puts what the row holds one under another, `--space-1` apart: a field over its hint, its choices, or its refused line.
- **Keys.** `htmlFor` draws the label as a `label` that names its field.
- **Below the breakpoint** the label sits above its control, left-aligned.
