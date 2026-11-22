# Pieces: controls

What each control in `packages/ui-kit/src/controls/` holds, its forms and sizes, and the tokens that draw it, read from its styles on 2026-11-22. Frames and UI code use these forms and no others.

How each one looks in each state is in [states.md](../states.md#controls), its gaps and padding in [spacing.md](../spacing.md), and what is missing in [gaps.md](../gaps.md). A form or size a screen needs and this file lacks is added here first.

## Button

An action. One primary button per area is the expected action, and the rest are quieter.

| Form | For | Drawn as |
| --- | --- | --- |
| `quiet`, the default | Any other action | A frame in `--color-border-strong`, filled with `--button-fill` |
| `primary` | The one expected action | An accent frame, filled with `--button-fill-primary` |
| `outline` | A second action that should still stand out | An accent frame, no fill |
| `text` | An action inside content, such as Edit guide | Accent words, no frame, no padding |
| `plain` | A minor action beside a row, such as Remove | Muted words, no frame, no padding |
| `danger` | Delete, before it is confirmed | A danger frame and danger words |
| `dangerSolid` | The confirm button of a delete dialog | A danger fill, words in `--color-on-accent` |

| Size | Height | Padding | Text |
| --- | --- | --- | --- |
| `normal` | `--control-height` | `--space-4` | `--font-size-body` |
| `small` | 26px (gap 14) | `--space-3` | `--font-size-small` |
| `square`, one glyph with an `aria-label` | 22 by 22px (gaps 15, 16) | None | `--font-size-small` |
| In `Choices` | 28px (gap 15) | `--space-3` | `--font-size-body` |
| In `Choices tight` | 24px (gap 15) | `--space-3` | `--font-size-small` |

- **Other props.** `pressed` marks one choice of a set as chosen. `wrap` lets a long label wrap. `inline` underlines a text button inside a sentence.
- **Icon.** An icon goes in the label, before or after the words, `--space-2` away.
- **A look sets** `--button-border`, `--button-radius` (default `--radius`), `--button-padding`, `--button-fill`, and `--button-fill-primary`.
- **Keyboard.** A real `button`: Enter and Space.

## Field

A line of text, or a box of several lines.

| Form | Height | Text |
| --- | --- | --- |
| `TextField`, normal | `--control-height` | `--font-size-body` |
| `TextField`, small, in a toolbar or a row | 26px (gap 14) | `--font-size-small` |
| `TextArea`, `area` | 64px at least, and the user can drag it taller | `--line-height-body` |
| `TextArea`, `letter` | 160px at least, and the user can drag it taller | `--line-height-loose` |

- **Drawn as** a frame in `--color-line-input` on `--color-bg`. The placeholder is `--color-text-faint`.
- **Label.** A label sits beside it, or it takes an `aria-label`.
- **Refused.** `invalid` strengthens the border. The line under it that says why is the page's, as in [the design system](../design-system.md#pieces).
- **A look sets** `--field-border`, `--field-radius` (default `--radius`), `--field-padding`, and `--field-fill`.

## SearchField

A search box: the search icon and a bare input inside one frame.

- **Drawn as** a frame in `--color-line-input` on `--color-bg`, `--control-height` tall, with a muted icon.
- **Label.** The label is the placeholder too, unless a placeholder is given.
- **Clear.** While it holds text, an X at its end clears it (D-DS-054).
- **Keyboard.** Escape clears it.
- **A look sets** nothing of its own (gap 28).

## Select

Pick one from a list. The browser's own select is not used, because its open list ignores the theme.

| Form | Drawn as |
| --- | --- |
| `field`, the default | A framed button, `--control-height` tall, with a chevron at its end |
| `small` | The same, 26px tall (gap 14) |
| `text` | Accent words and a chevron, no frame |

- **Text.** The button and its items are `--font-size-small`. An unset one shows its placeholder in muted text.
- **Open list.** A raised box under the button, 4px away, as wide as its longest item, at most 420px.
- **Long list.** `search` puts a search field at the top of a 300px wide list. Items may sit under uppercase group names.
- **A look sets** `--select-border`, `--select-radius`, `--select-padding`, `--select-fill`, and for the open list `--menu-border`, `--menu-radius`, `--menu-fill`, and `--menu-shadow`.
- **Keyboard.** Up or Down opens it and moves through the items. Enter picks, and so does Space when there is no search. Escape and Tab close it.

## Choice

A tick box, a radio, a card that is one pick of a group, and joined buttons.

| Form | For | Drawn as |
| --- | --- | --- |
| `Checkbox` | Any number of a set | A 14px box (gap 17) in `--color-line-input`, its words beside it |
| `Radio` | One of a group | A 16px ring (gap 17), `--border-width-mark` thick |
| `OptionCard` | One of a group, each with a title and what it holds | A framed card with a radio, a strong title, and a small detail line |
| `Segmented` | One of two to four short words | Joined buttons in one frame, `--font-size-small` |

- **The real control stays.** The browser's checkbox or radio sits under the drawn one, for the keyboard and screen readers.
- **With no words**, a tick box or radio sits in a row whose own label holds it.
- **A look sets** `--check-border`, `--check-radius`, `--check-fill`, `--radio-border`, `--radio-radius`, the card's `--card-border`, `--card-radius`, `--card-padding`, `--card-fill`, `--card-picked-line`, and `--card-picked-fill`, and `--segmented-border`, `--segmented-radius`, and `--segmented-fill`.
- **Keyboard.** The browser's own: Space ticks, and the arrow keys move through a radio group.

## Switch

A setting that is on or off, and takes effect at once.

- **Drawn as** a 36 by 20px track (gap 17) with round ends, and a 14px round knob that moves 16px.
- **Label.** Its `label` is read aloud. The row beside it can say the same words.
- **A look sets** nothing of its own (gap 28).
- **Keyboard.** A `button` with `role="switch"`: Enter and Space.

## DateField

A day, shown as `18 Oct 2026` and typed day first, with a month calendar. The browser's date input follows the system's format, so it is not used.

- **Drawn as** a 150px text field with a 24px calendar button inside its end.
- **Calendar.** A raised 240px box under the field, one month at a time, Monday first. Its days are 26px tall, and its month arrows 24px.
- **Out of range.** A day before `min` or after `max` is faint and cannot be picked.
- **A look sets** nothing of its own (gap 28).
- **Keyboard.** Enter in the field takes what was typed. In the calendar the arrow keys move the day, Enter picks it, and Escape closes it.

## FormRow

One setting, as KDE System Settings lays it out: the label on the left, the control beside it, and its note underneath.

| Part | Drawn as |
| --- | --- |
| Label | Right-aligned, in a column from 120 to 200px wide |
| Control | Beside the label, `--space-3` away, at least 30px tall (gap 18) |
| Note | Under the control, muted, `--font-size-small` |

- **Stacking.** Rows stack inside a GroupBox, `--space-3` apart.
- **Off.** `off` fades a row that waits on another setting to half opacity.
- **Below the breakpoint** the label sits above its control, left-aligned.
