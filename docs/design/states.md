# States

How each piece you can act on is drawn in each state today, read from the ui-kit's styles on 2026-11-22. Frames and UI code follow it, and a state it marks "none" is a gap, not a choice to make on a screen.

The rules every look keeps are in [the design system](design-system.md#states). How Breeze draws a state is in [its file](looks/breeze.md#states-and-motion). The gaps, by number, are in [gaps.md](gaps.md#states).

## The states

A piece has each state its job allows. "None" in the tables below means the styles draw nothing for it.

| State | When | Selector in the ui-kit |
| --- | --- | --- |
| Rest | Nothing is happening. | The piece's own class |
| Hover | The pointer is over it. | `:hover`, with `:not(:disabled)` |
| Pressed | The pointer is down on it. | None yet (gap 1) |
| Focus | The keyboard is on it. | `:focus-visible` |
| Selected | It is the one chosen: a row, a tab, a pick. | A class, or `aria-selected`, `aria-pressed`, `aria-current` |
| On | A switch, a tick box, or a radio is set. | `:checked`, or a class |
| Open | Its list or calendar is showing. | `aria-expanded` |
| Disabled | It cannot be used now. | `:disabled`, or a class |
| Refused | Its value was not accepted. | A class, with `aria-invalid` |
| Busy | It waits on its own action. | None yet (gap 10) |

## Values shared by every piece

These hold wherever a state is drawn. A piece that differs is listed in the next tables.

| State | Drawn as |
| --- | --- |
| Focus | An outline of `--focus-ring-width` in `--color-accent`. Its gap is 1px or 2px by piece (gap 6). |
| Selected | A border in `--color-accent-strong` with a `--color-accent-soft` fill. |
| Hover on a row | A `--color-tint` fill. |
| Disabled | `cursor: default`, and no hover. How it fades differs by piece (gap 4). |

## Controls

| Piece | Hover | Focus gap | Selected or on | Disabled | Refused |
| --- | --- | --- | --- | --- | --- |
| Button, quiet | Border to `--color-line-input` | 1px | `pressed`: the shared selection | Opacity 0.5 | Not needed |
| Button, primary | Fill to flat `--color-accent-soft` | 1px | Not needed | Opacity 0.5 | Not needed |
| Button, outline and danger | None | 1px | Not needed | Opacity 0.5 | Not needed |
| Button, solid danger | Fill mixed 85% with `--color-shade` | 1px | Not needed | Opacity 0.5 | Not needed |
| Button, text | Words to `--color-accent-strong` | 1px | Not needed | Opacity 0.5 | Not needed |
| Button, plain | Words to `--color-text` | 1px | Not needed | Opacity 0.5 | Not needed |
| Field | None | No ring: an accent border, doubled by a shadow (gap 7) | Not needed | Muted text, opacity 0.7 | Border in `--color-text-secondary` |
| SearchField | None | No ring: an accent border. Its clear button has a 2px gap | Not needed | None | None |
| Select, button | None | 1px | Not needed | Muted text | None |
| Select, item | Fill in `--color-border`, text to `--color-text` (also the keyboard's place) | The list has no ring | Border in `--color-accent`, soft fill | None | Not needed |
| Tick box | None | 2px | Accent fill, a tick in `--color-on-accent` | Opacity 0.6 on the whole label | None |
| Radio | None | 2px | Accent ring and dot | Opacity 0.6 on the whole label | None |
| Choice card | Border to `--color-line-input` | 1px, on the card | The shared selection | Opacity 0.6 | None |
| Joined buttons | None | -2px, inside | Soft fill, text to `--color-text`, no border | Opacity 0.6 | Not needed |
| Switch | None | 2px | Accent border, soft fill, accent knob moved 16px | Opacity 0.5 | Not needed |
| DateField, calendar button | Icon to `--color-text` | The browser's | Not needed | None | As Field |
| DateField, day | Fill in `--color-tint-strong` | No gap, on the active day | Soft fill with an inset line in `--color-accent-strong` | Faint text | Not needed |

## Rows, tabs, and layout

| Piece | Hover | Focus gap | Selected or open |
| --- | --- | --- | --- |
| SelectableRow, card | Fill to `--color-surface-raised` | 2px | The shared selection |
| SelectableRow, flat | The shared row hover | 2px | The shared selection |
| Box row | None | Not focusable | `open`: soft fill with an inset line in `--color-accent-strong` |
| ListGroup head | Its label to `--color-text-secondary` | 2px | Its chevron points down when open, right when closed |
| Guide section header | Its heading to `--color-accent` | The browser's | Its chevron points down when open, right when closed |
| Guide source link | Shows the whole address above it | Shows the same | Not needed |
| PartLayout step | The shared row hover | 1px | The shared selection |
| Page tab | None | 2px | A `--tab-indicator` line in the accent under it, text to `--color-text` |
| Task tab (GuideTabs) | None | 2px | A `--task-tab-indicator` line in the accent, text to `--color-text` |
| PaneHandle | A 2px accent line | The line, `--focus-ring-width` wide | While dragged: the same line |
| HelpStrip, Hide and "About this step" | Underline | The browser's | Not needed |
| Path link, overview note link | Underline | The browser's | Not needed |

## Shell

| Piece | Hover | Focus gap | Selected or on |
| --- | --- | --- | --- |
| Sidebar link | The shared row hover | 1px | The shared selection, its icon to `--color-text` |
| Assistant button | None | 1px | Open: accent border and fill, icon in `--color-bg` |
| Status bar job | Underline | The browser's | Not needed |

## Motion

| What moves | Duration and curve |
| --- | --- |
| Switch's knob | `--motion-fast` (150ms), `--motion-ease` |
| PaneHandle's line | `--motion-fast`, `--motion-ease` |
| Everything else | Nothing moves (gap 9) |

Both stop under `prefers-reduced-motion`.
