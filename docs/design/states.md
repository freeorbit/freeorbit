# States

How each piece you can act on is drawn in each state, in every look (D-DS-079 to D-DS-085). Frames and UI code follow it. A new piece picks its kind below and adds no state drawing of its own.

How Breeze's values fill these rules is in [its file](looks/breeze.md#states-and-motion). The ui-kit builds them with `:hover`, `:active`, `:focus-visible`, `:disabled`, and `aria-invalid`. A still page draws the first three with `data-show` ([frames.md](frames.md#one-set-of-styles)).

## The rules

A piece follows its kind.

| Kind | Pieces |
| --- | --- |
| Framed control | Button, Select, Field, SearchField, tick box, radio, Switch, choice card, card row, the assistant button |
| Row | A flat list row, a part page's step, a sidebar link, an item in an open list, a calendar day, a joined button |
| Words | A text, plain, or bare button (a bare one's row shows its hover), and:<br>• a tab, a list group's head, a guide section's header<br>• Hide on a help strip, a search box's clear, a date field's calendar button |
| Link | A path step, a note's link, a status bar job |

| State | Framed control | Row | Words | Link |
| --- | --- | --- | --- | --- |
| Hover | The border goes one grey stronger | A `--color-tint` fill; `--color-tint-strong` on a raised box | The words go one text color stronger | Underline |
| Pressed | The hover border, on `--color-pressed`, with no gradient | A `--color-tint-strong` fill; `--color-border-strong` on a raised box | As hover | As hover |
| Focus | The ring | The ring | The ring | The ring |
| Selected or on | The shared selection, or its own on mark | The shared selection | An accent line under a tab | Not needed |
| Disabled | Faint words and marks, a `--color-border` frame, no fill | Faint words | Faint words | Faint words |
| Refused | A `--color-refused` border, doubled | Not needed | Not needed | Not needed |

- **One grey stronger** runs `--color-border-strong`, `--color-line-input`, `--color-text-muted`. A frame already in the accent or the danger color keeps it and takes a `--color-tint` fill.
- **The ring** is an outline of `--focus-ring-width` in `--color-accent`, `--focus-ring-gap` away. A field's border turns accent too. A piece clipped by its box, such as a joined button, draws the ring inside, at `--focus-ring-inset`.
- **The shared selection** is a border in `--color-accent-strong` with a `--color-accent-soft` fill. Where a border would move the piece, the line is drawn inside it.
- **Primary and solid danger buttons.** Hover flattens the fill, and pressed mixes it toward `--color-shade`: `--color-pressed-accent` for primary.
- **Disabled never fades.** No opacity. A ticked box or an on switch that is disabled fills with `--color-border-strong`. Say why nearby.
- **Refused never uses the danger color.** The [RefusedLine](pieces/feedback.md#refusedline) under the control says what is wrong.
- **Busy** is a button waiting on its own action: a turning `running` mark before the label, muted words, and no clicks. It keeps its place and its frame.

### Motion

| What | How |
| --- | --- |
| A change of border, fill, or text color | Eases over `--motion-quick` (150ms) with `--motion-ease` |
| A dialog, an open list, a calendar, a row arriving | Fades in and rises `--motion-rise` (4px) over `--motion-base` (200ms), with `--appear-rise`; a dialog's backdrop with `--appear-fade`. A windowed list's rows do not |
| A page or a tab's content | Crossfades over `--motion-quick`, as a view transition; the tab indicator grows in over `--motion-base` |
| A tick, a status turning Done | Draws in over `--motion-quick` (D-DS-170) |
| A section opening, progress | Rises in, or moves to its value, over `--motion-gentle` (300ms) |
| A part turning Done | Glows once over `--motion-slow` (400ms), `--appear-milestone` |
| A busy mark, a progress bar, a loading placeholder | Moves on its own; a loading placeholder pulses after its wait; nothing else does |
| Reduced motion | `data-motion="reduce"`: every time becomes 0, the busy mark and the pulse stand still, and progress still shows |

## Pieces that differ

Where a piece's shape makes its kind's rule impossible, it does this instead. Nothing else differs.

| Piece | What differs |
| --- | --- |
| Joined buttons | The ring and the selection's line are drawn inside, so the buttons stay joined. |
| A row in a list group or a list beside its item, a part page's step | The ring is drawn inside, since the box around it would cut it (D-DS-124). |
| Guide section header | The ring is drawn inside the box. On hover its chevron steps up, since its heading is already the strongest text. |
| Box row, calendar day | The selection's line is drawn inside, so the row keeps its size. |
| Option card | A focused card draws the ring, and its radio none (D-DS-131). |
| Card row, flat row, a part page's step | Never disabled. What cannot be picked is a note, such as Catalog's Coming later, and a waiting step still opens (D-DS-126, D-DS-127). |
| Tick box, radio | On is the accent fill or dot, not the shared selection. Mixed is a dash on the accent fill. |
| Switch | On is an accent frame, a soft fill, and an accent knob. |
| Solid danger button | Hover and pressed mix the danger fill 85% and 70% with `--color-shade`. |
| Form row that is off | Its label, value, and note are faint. |
| Pane handle | Hover, focus, and drag all show its accent line. |

## Not built yet

Busy is built for Button only. A pane that is loading, empty, failed, or paused draws a [Placeholder](pieces/feedback.md#placeholder).
