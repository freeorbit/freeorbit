# The Freeorbit look

Freeorbit's own look, Deep orbit (D-DS-163). freeorbit.org uses it now (CH-50), and chunk 36 brings it into the app as a second look beside [Breeze](breeze.md), under the tiers in [theming.md](../theming.md). It changes how pieces are drawn, never what a screen holds.

The site's values are in `site/src/styles/tokens.css`, with the app's semantic token names, so chunk 36 can lift them into `packages/ui-kit/src/looks/freeorbit.css`.

## In one paragraph

A calm night sky, calm and guiding, as [brand.md](../brand.md) asks.

- **Colour.** Midnight navy surfaces, the icon's own sky blue as the accent, and its star yellow as a small highlight, so the icon sits in its own colours and is never recoloured.
- **The orbit.** A thin orbit and a few faint stars behind a hero, never behind text people read.
- **Shape.** Rounded but not soft: 12px cards, 10px buttons. Depth comes from lighter surfaces and a soft accent glow, not heavy shadows.

## Type

Noto Sans throughout, in weights 400 and 600, as the brand sets it. No display face: headings get their character from weight 600 and tighter letter spacing (`-0.02em`). The site serves no font file: it names Noto Sans and falls back to the system's sans serif.

| Token | Site | Use |
| --- | --- | --- |
| `--font-size-display` | clamp(36px, 6vw, 56px) | The hero's headline only. |
| `--font-size-title` | clamp(26px, 3.5vw, 36px) | A section's title. |
| `--font-size-lead` | 18px | The line under a title. |
| `--font-size-heading` | 17px | A card's title. |
| `--font-size-body` | 16px | Everything else. |
| `--font-size-small` | 14px | Captions and the trust line. |

Body text has a line height of 1.6 on the site. The app keeps Breeze's sizes until chunk 36 decides its own.

## Color

Dark is the default, as in Breeze. The hero is always dark, as a band of night sky, in both themes. The site writes each colour once, as `light-dark(light, dark)`, and the theme is the `color-scheme`. Accents on dark are desaturated, so they do not vibrate.

| Role | Token | Dark | Light |
| --- | --- | --- | --- |
| Page background | `--color-page` | `#0b1222` | `#f3f6fb` |
| Raised band | `--color-page-raised` | `#0f1830` | `#e8eef8` |
| Card / panel | `--color-surface` | `#131d35` | `#ffffff` |
| Line | `--color-line` | `#26345a` | `#d3dcea` |
| Input border | `--color-line-input` | `#5d6e96` | `#7a869e` |
| Text | `--color-text` | `#e8edf7` | `#111a2e` |
| Secondary text | `--color-text-secondary` | `#c3cce0` | `#33405a` |
| Muted text | `--color-text-muted` | `#9ba8c2` | `#4d5a73` |
| Faint | `--color-text-faint` | `#66738f` | `#8a94a8` |
| Accent | `--color-accent` | `#62c6f2` | `#1a6fb3` |
| Text on accent | `--color-on-accent` | `#06121f` | `#ffffff` |
| Star (highlight) | `--color-star` | `#fdbc4b` | `#946108` |
| Done | `--color-done` | `#86d3a5` | `#1f7a49` |
| In progress | `--color-progress` | `#b3a6f0` | `#6347c2` |
| Waiting on you | `--color-waiting` | `#f2c46d` | `#8a5a08` |
| Failed | `--color-failed` | `#f0958a` | `#b3412f` |

- **Star** marks one small thing: a dot on the orbit, the separators in the trust line, the end of a progress bar. Never text that carries meaning on its own in light, and never a button.
- **The glow** behind a window or a hero is the accent at 35% or less, blurred.

### Measured contrast

By WCAG 2.2, against the card surface and the page, as for [Breeze](breeze.md#measured-contrast).

| Token | Dark (card / page) | Light (card / page) |
| --- | --- | --- |
| Text | 14.3 / 15.9 | 17.3 / 16.0 |
| Secondary text | 10.4 / 11.6 | 10.4 / 9.6 |
| Muted text | 7.0 / 7.8 | 6.9 / 6.4 |
| Faint | 3.5 / 3.9 | 3.1 / 2.8 |
| Accent | 8.7 / 9.7 | 5.3 / 4.9 |
| Star | 9.9 / 11.1 | 5.3 / 4.9 |
| Done / In progress / Waiting / Failed | 9.5 / 7.7 / 10.3 / 7.5 on the card | 5.3 / 6.5 / 5.9 / 5.7 on the card |
| Input border | 3.3 / 3.7 | 3.7 / 3.4 |
| Text on accent | 9.8 | 5.3 |

Faint fails 4.5:1 and is for decoration and disabled text only, as in Breeze.

## Shape and depth

| Token | Value | Use |
| --- | --- | --- |
| `--radius-small` | 6px | Chips, tags. |
| `--check-radius` | 3px | A tick box, so it never reads as a radio (D-DS-171). |
| `--radius` | 10px | Buttons, fields. |
| `--radius-large` | 12px | Cards, panels. |
| `--radius-window` | 14px | A screenshot's window frame. |

- A card is a 1px line on the surface, with no shadow. A window frame has the accent glow.
- A step number sits in a 32px rounded square of the accent at 18%.

## Icons

Eight concepts are drawn as Freeorbit's own, hand-drawn for the space theme: Uplink's mail, Downlink, the catalog, the assistant, running, Move, Finish, and the quiet status bar (D-DS-174). The rest stay Lucide. The list and how the look picks them are in [icons.md](../icons.md#the-freeorbit-looks-own-glyphs).

- The Assistant's star is the one icon in the star yellow, `--icon-star`: `#fdbc4b` dark, `#946108` light (D-DS-175).
- The app icon does not change.

## Title bar

The look draws the window's own title bar, its buttons in the page's header row ([shell.md](../pieces/shell.md#title-bar), D-DS-173): a line, a rounded square, and a cross, in secondary text, each on a 28px button with `--radius` corners. Hover is `--color-tint-strong`; Close's hover is the danger fill. CH-61 builds it.

## Motion

In the app, the Freeorbit look moves as Breeze does, on the one scale of D-DS-167 ([states.md](../states.md#motion), D-DS-168).

On the site, calm, and none at all with reduced motion (D-APP-125).

- Sections fade and rise 12px as they scroll in, once, over 500ms.
- The orbit turns slowly, one lap in 120s or more, and the stars do not twinkle.
- A step lights up as it scrolls into view.
- The hero loop plays muted, only while in view. With reduced motion, its poster shows instead and nothing moves.
