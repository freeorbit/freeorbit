# Pieces: feedback

What each piece in `packages/ui-kit/src/feedback/` holds, its forms, and the tokens that draw it, read from its styles on 2026-11-22. These pieces say where something stands or what went wrong.

How a piece looks in each state is in [states.md](../states.md), its gaps and padding in [spacing.md](../spacing.md), and what is missing in [gaps.md](../gaps.md).

## Status

Where something stands: an icon and a word in the state's color. Color is never the only signal.

| State | Icon | Color |
| --- | --- | --- |
| `done` | `done`, a ticked circle | `--color-status-done` |
| `progress` | `progress`, a circle with a dot | `--color-status-progress` |
| `waiting`, on the user | `waiting`, a clock | `--color-status-waiting` |
| `failed` | `failed`, a circle with an alert | `--color-status-failed` |
| `none`, not started | `none`, a dashed circle | `--color-text-muted` |
| `skipped` | `skipped`, a struck circle | `--color-text-muted` |

- **Drawn as** an icon of `--mark-size`, `--space-1`, then the word in `--font-size-small`. No frame and no fill.
- **A look sets** the status colors. It has no component tokens (gap 28).

## Pill

A small framed tag: a category, a version, a place.

| Tone | Drawn as |
| --- | --- |
| `neutral`, the default | A frame in `--color-border-strong`, secondary text |
| `accent` | A frame in `--color-accent-strong`, a soft accent fill |
| `danger` | A danger frame and danger text |
| A status state | Not a pill: it draws as [Status](#status), with no frame |

- **Drawn as** `--font-size-small` text on one line, `--radius-small` corners, `--line-height-tight`.
- **A look sets** nothing of its own (gap 28).

## Progress

How far something has run: a framed bar, filled in a status color.

| Tone | Fill |
| --- | --- |
| `progress` | `--color-status-progress` |
| `done` | `--color-status-done` |
| `done-mid`, `done-light` | `--color-status-done-mid` and `--color-status-done-light`, for shares of a list |
| `accent` | `--color-accent` |
| `muted` | `--color-border-strong` |

- **Segments.** `segments` stacks several fills in one bar, such as the checklist's done, unsubscribed, and skipped.
- **Busy.** `busy` is for when how far is not known: one fill, `--progress-moving-share` (0.35) of the bar, moves along it over `--motion-progress`, and no value is read out. It stands in the middle with reduced motion.
- **Read aloud** as progress, with its `label`. A bar whose words sit beside it is `decorative` and is skipped.
- **A look sets** `--progress-height` (default 8px), `--progress-border`, `--progress-radius` (default `--radius-small`), and `--progress-fill`, the empty track.

## HelpStrip

A short explanation at the top of a step (APP-23), in the info tone.

| Part | Drawn as |
| --- | --- |
| Icon | `info`, in `--color-info` |
| Title | A strong "About ..." line |
| Body | One or two lines, secondary text, `--font-size-small` |
| Hide | A small text [Button](controls.md#button) at the right |
| Actions | Optional: a row of small Buttons under the body, wrapping in a narrow place, `--space-2` apart. A strip with actions has no Hide (D-DS-187) |

- **Support.** The yearly support card (APP-47) is a HelpStrip with the `support` icon, a heart in the accent, and Actions.
- **Hidden.** Once hidden, a small text Button, "About this step", brings it back. The app remembers the choice.
- **A look sets** `--help-border`, `--help-radius` (default `--radius`), `--help-padding`, and `--help-fill`. By default the border mixes 45% of the info color into the surface, and the fill 12%.

## RefusedLine

Why a value or an action was refused, right under what was refused (D-DS-102). What failed on its own, such as a save, is an [ErrorLine](#errorline).

| Part | Drawn as |
| --- | --- |
| Mark | A round "!", `--refused-mark-size` (16px), filled with `--color-refused`, the glyph in `--color-bg` |
| Words | What is wrong and what would be taken, in `--color-text` and `--font-size-small` |

- **Drawn as** the mark, `--space-2`, then the words. The mark stays on the first line when the words wrap.
- **Props.** `children` is the words. `className` places the line and sets nothing else.
- **Read aloud** as an alert. `announce` is false for one of many rows, and for a line that follows what is being typed.
- **A look sets** `--color-refused` and `--refused-mark-size`.

## Placeholder

What a pane shows when it has nothing to list, is loading, has failed, or is paused (D-DS-067).

| State | Icon | Lines | Action |
| --- | --- | --- | --- |
| Empty | What the list holds, muted | What is missing, then how to get it | The primary button, when it is the expected next action |
| Loading | None: a busy [Progress](#progress) bar, `--placeholder-bar-width` (160px) wide | One muted line, such as "Reading your archive…" | None |
| Failed | `failed`, in `--color-danger` | What failed, then the reason | A quiet "Try again" when the same load can run again (D-DS-103), and at most one text button beside it |
| Paused | `paused`, muted | What is paused, then what is kept | The primary "Resume" |

- **Drawn as** a column centered in its pane: a `large` icon, a strong line in `--font-size-heading`, and a muted line in `--font-size-small`, at most `--placeholder-width` (340px) wide. Both lines wrap inside the pane, long words too.
- **Props.** `state` is `empty`, `loading`, `failed`, or `paused`. `icon` is for `empty`; `title` and the second line are its words; `action` is its buttons.
- **Gaps.** `--space-2` between the lines, `--space-4` above the actions, and `--space-3` between two actions.
- **Loading waits.** It shows only after `--motion-wait` (300ms), so a fast load never flashes it.
- **A look sets** `--placeholder-padding`, `--placeholder-width`, and `--placeholder-bar-width`.
- **A failed load** is `LoadFailed`, with `title`, `error`, and `onRetry`: the failed Placeholder with its Try again. A page never writes that form itself.
- **One per pane.** It replaces the pane's content. It never sits beside a list that has rows.
- **Only a pane.** A line beside other content, such as inside a step, a group box, or the shell, stays a line (D-DS-100).
- **Read aloud.** Failed is announced as an alert, and the others as a status.

## ErrorLine

What went wrong, in one line, near the action that failed. Pages and dialogs use the same piece.

- **Drawn as** text in `--color-danger`, with no box and no icon.
- **Read aloud** as it appears, through `role="alert"`. With no text it draws nothing.

## ConfirmDialog

A confirmation over the screen, with the consequence written in its body.

| Part | Drawn as |
| --- | --- |
| Overlay | `--color-overlay` over the whole window, `--space-6` of padding |
| Dialog | `--dialog-width` wide or the window if narrower, centered |
| Title | `--font-size-lead`, strong, `--line-height-tight` |
| Body | A paragraph with no class of its own starts `--space-3` under what is above it, as a lead does |
| Buttons | At the right of the foot: Cancel is quiet, then Confirm |

- **Tone.** Confirm is the solid danger button. With `tone="primary"`, when nothing is deleted, it is the primary button.
- **Other props.** `extra` adds one more quiet action. `head` and `aside` add content beside the title and the body. `width` sets another width.
- **Busy.** `busy` makes Confirm a busy button, disables the others, and stops Escape.
- **A look sets** `--dialog-border`, `--dialog-radius` (default `--radius-dialog`), `--dialog-padding`, `--dialog-fill`, `--dialog-shadow`, and `--dialog-width`.
- **Keyboard.** Escape and a click outside dismiss it, as Cancel does unless `onDismiss` is given. It is read as an `alertdialog`.

## ConsequenceList

What a confirm's action does, as a label over a list in the Inset well (D-DS-144, UI-037). Every confirm that lists what goes, stays, or happens draws it.

| Part | Drawn as |
| --- | --- |
| Label | `--font-size-small`, uppercase, `--letter-spacing-label`; `--space-4` above it and `--space-2` below |
| List | An `Inset` well, its items in `--color-text-secondary`, `--space-1` apart |

- **Tone** colors the label: `danger` in `--color-danger` for what goes or cannot be undone, `kept` in `--color-accent` for what stays, and `plain` in `--color-text-secondary` for what simply happens.
