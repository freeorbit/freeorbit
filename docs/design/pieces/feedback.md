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
| `done-mid`, `done-light` | The done color mixed 60% and 35% with the page background, for shares of a list |
| `accent` | `--color-accent` |
| `muted` | `--color-border-strong` |

- **Segments.** `segments` stacks several fills in one bar, such as the checklist's done, unsubscribed, and skipped.
- **Read aloud** as progress, with its `label`. A bar whose words sit beside it is `decorative` and is skipped.
- **A look sets** `--progress-height` (default 8px), `--progress-border`, `--progress-radius` (default `--radius-small`), and `--progress-fill`, the empty track.

## HelpStrip

A short explanation at the top of a step (APP-23), in the info tone.

| Part | Drawn as |
| --- | --- |
| Icon | `info`, in `--color-info` |
| Title | A strong "About ..." line |
| Body | One or two lines, secondary text, `--font-size-small` |
| Hide | Accent words at the right, `--font-size-small` |

- **Hidden.** Once hidden, an "About this step" link in the same accent words brings it back. The app remembers the choice.
- **A look sets** `--help-border`, `--help-radius` (default `--radius`), `--help-padding`, and `--help-fill`. By default the border mixes 45% of the info color into the surface, and the fill 12%.

## Placeholder

What a pane shows when it has nothing to list, is loading, has failed, or is paused (D-DS-067). Decided 2026-11-22 and built in 38z, so until then a page keeps what it has (gap 11).

| State | Icon | Lines | Action |
| --- | --- | --- | --- |
| Empty | What the list holds, muted | What is missing, then how to get it | The primary button, when it is the expected next action |
| Loading | None: a moving [Progress](#progress) bar, 160px wide | One muted line, such as "Reading your archive…" | None |
| Failed | `failed`, in `--color-danger` | What failed, then the reason | A quiet "Try again", and at most one text button beside it |
| Paused | `paused`, muted | What is paused, then what is kept | The primary "Resume" |

- **Drawn as** a column centered in its pane: a `large` icon, a strong line in `--font-size-heading`, and a muted line in `--font-size-small`, at most 340px wide.
- **Gaps.** `--space-2` between the lines, `--space-4` above the actions, and `--space-3` between two actions.
- **Loading waits.** It shows only after 300ms, so a fast load never flashes it.
- **One per pane.** It replaces the pane's content. It never sits beside a list that has rows.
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
| Buttons | At the right of the foot: Cancel is quiet, then Confirm |

- **Tone.** Confirm is the solid danger button. With `tone="primary"`, when nothing is deleted, it is the primary button.
- **Other props.** `extra` adds one more quiet action. `head` and `aside` add content beside the title and the body. `width` sets another width.
- **Busy.** `busy` disables the buttons and stops Escape (gap 10).
- **A look sets** `--dialog-border`, `--dialog-radius` (default `--radius-dialog`), `--dialog-padding`, `--dialog-fill`, `--dialog-shadow`, and `--dialog-width`.
- **Keyboard.** Escape and a click outside dismiss it, as Cancel does unless `onDismiss` is given. It is read as an `alertdialog`.
