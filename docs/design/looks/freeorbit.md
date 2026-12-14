# The Freeorbit look

Freeorbit's own look, Nebula (D-DS-200), and the default for a new install (D-DS-164). It changes how pieces are drawn, never where they sit or what a screen holds, under the tiers in [theming.md](../theming.md).

Nebula refines Deep orbit (D-DS-163, superseded), after feedback that Deep orbit's navy, cyan accent, and glow read as generic and machine-made. The research and the rounds behind it are in [look-directions.md](../../research/look-directions.md).

- **Where it is.** The app draws it from `packages/ui-kit/src/looks/freeorbit.css` and freeorbit.org from `site/src/styles/tokens.css`, built in CH-83; `site/src/styles/palette.test.ts` holds them to the same values. The site's shots and clips are re-shot in it in CH-84 (D-APP-166).
- **The draft.** [nebula.css](../../research/look-directions/nebula/nebula.css) is the look as one stylesheet over Deep orbit, approved on four key screens on 2026-12-05. The build follows it, with the changes in D-DS-204 to D-DS-209.

## In one paragraph

A night sky taken from a nebula picture Ken chose: calm and guiding, as [brand.md](../brand.md) asks.

- **Colour.** A neutral blue-black page, an amber accent, and the picture's sea-green glow for info and progress. The icon keeps its own colours and is never recoloured.
- **The sky.** One nebula behind the whole window: rust, teal, and cream gradients, a few stars, and a faint grain. Every panel is tinted glass over it (D-DS-201).
- **Shape.** As Deep orbit: 12px cards and 10px buttons, outlined boxes with their titles on the frame line (D-DS-202).

## Type

Noto Sans throughout, titles and figures included, in weights 400 and 600, as the brand sets it. Capitals and sizes are as Breeze's in the app. Serif, display, and monospaced faces were tried for Nebula and declined.

| Token | Site | Use |
| --- | --- | --- |
| `--font-size-display` | clamp(36px, 6vw, 56px) | The hero's headline only. |
| `--font-size-title` | clamp(26px, 3.5vw, 36px) | A section's title. |
| `--font-size-lead` | 18px | The line under a title. |
| `--font-size-heading` | 17px | A card's title. |
| `--font-size-body` | 16px | Everything else. |
| `--font-size-small` | 14px | Captions and the trust line. |

Body text has a line height of 1.6 on the site.

## Color

Dark is the default. Light is Daylight (D-DS-211): a cool pale page under its own pale sky, with white glass panels. The app's token names are in `packages/ui-kit/src/looks/freeorbit.css`; the site's are below.

| Role | Token | Dark | Light, Daylight |
| --- | --- | --- | --- |
| Page background | `--color-page` | `#0b1119` | `#edf1f4` |
| Raised band; in the app, the sidebar, page head, and status bar | `--color-page-raised` | clear: `rgb(8 13 20 / 50%)` over the sky; on the site, `#0a0f17` | clear: `rgb(250 252 254 / 45%)`; on the site, `#f3f6f9` |
| Card / panel | `--color-surface` | glass: `rgb(17 26 37 / 52%)`; on the site, `#0e161f` | glass: `rgb(255 255 255 / 62%)`; on the site, `#f8fafb` |
| Raised panel | `--color-surface-raised` | glass: `rgb(23 34 47 / 62%)` | glass: `rgb(255 255 255 / 76%)` |
| Line | `--color-line` | `#1e2a37` | `#d6dde4` |
| Input border | `--color-line-input` | `#74859a` | `#6b7683` |
| Text | `--color-text` | `#ece9e3` | `#15202b` |
| Secondary text | `--color-text-secondary` | `#cacdd1` | `#36414d` |
| Muted text | `--color-text-muted` | `#9aa3ad` | `#525c67` |
| Faint | `--color-text-faint` | `#616b77` | `#8a929b` |
| Accent | `--color-accent` | `#eba24f` amber | `#8a4c0a` deep amber |
| Text on accent | `--color-on-accent` | `#181008` | `#ffffff` |
| Info | `--color-info` | `#6cc6bb` sea-green | `#17665d` sea-green |
| Star (highlight) | `--color-star` | `#fdbc4b` | `#946108` |
| Done | `--color-done` | `#8fd3a8` | `#1a6b3f` |
| In progress | `--color-progress` | `#6cc6bb` | `#17665d` |
| Waiting on you | `--color-waiting` | `#e59a6c` copper | `#8a4217` copper |
| Failed | `--color-failed` | `#f28b9a` | `#a33a2a` |

- **Amber** is the accent for a new install (D-DS-203), in every look (D-DS-208). The user's other accents still apply, Blue as the icon's sky blue. In light, links and marks take a deeper amber, and the main button keeps the bright amber with dark text (D-DS-212).
- **On the site**, which has no sky but the hero's, a glass value is that glass over the plain page.
- **Waiting** is copper, not yellow, so it is never confused with the amber accent.
- **Star** marks one small thing, such as the Assistant's star (D-DS-175). Never text that carries meaning on its own, and never a button.

### The sky

One background behind the whole window, painted on the page and seen through everything over it (D-DS-201).

| Layer | Value | Where |
| --- | --- | --- |
| Rust dust | `#7e362d` at 48%, fading out | Lower left, under the sidebar's foot |
| Teal glow | `#57b0a7` at 26% | Upper right, behind the page head |
| Cream light | `#c5bb9c` at 14% | Top, toward the right |
| Teal and rust | `#57b0a7` and `#7e362d` at 14% and 12% | Middle left and lower right |
| Stars | A few dots, `#e8f2ef`, 0.5 to 1px | The sidebar only |
| Grain | Fractal noise at 2% | Over the whole sky, so gradients do not band |

- **In light** the same layers lie over `#edf1f4` at rust `#b5644f` 22%, teal 20%, and cream `#d6c496` 30%, with a dark 2% grain; the sidebar keeps no stars (D-DS-211).
- **Gradients** blend in oklab with eased stops. A 7% grain showed as noise, and none showed bands.
- **Clear surfaces.** The sidebar and status bar are 45 to 55% tint over the sky; the status bar also blurs what scrolls under it, 14px. The sidebar's tint fades to nothing over its outer 60%, so one sky runs from it into the page, with its thin line kept (D-DS-210).
- **Box titles.** The patch that hides a frame line behind a title is painted with the same sky, fixed to the window, with the panel's glass over it when the box is on a panel, so it cannot be seen (D-DS-202, D-DS-209).
- **Floating pieces.** An open list, menu, dialog, or tip sits over text, so it is opaque: the glass's colour on the page, `#121c27` for lists and menus and `#0e161f` for dialogs and tips (D-DS-204).
- **On the site.** The hero shows the sky behind its orbit and stars, fading into the page at its foot (D-DS-207).
- **Tokens.** The sky is `--sky`; the shell's fills are `--sidebar-fill`, `--statusbar-fill`, and `--statusbar-blur` ([theming.md](../theming.md#token-tiers), D-DS-209).
- **Where it comes from.** Colours sampled from Ken's reference picture. The picture itself is not used: its source and licence are unknown.

### Solid panels

A setting that turns the sky, the glass, and the status bar's blur off, for people who find glass tiring (APP-26.15, D-DS-206, D-DS-213). Each glass fill becomes that glass over the plain page, the values freeorbit.org draws.

- **Contrast** is the Page and Panel columns of the table below.
- **Nothing moves:** 0 of 1,027 elements on the four key screens and Appearance, dark and light.

| Fill | Dark | Light, Daylight |
| --- | --- | --- |
| Sky | none | none |
| Page | `#0b1119` | `#edf1f4` |
| Sidebar, page head, status bar | `#0a0f17` | `#f3f6f9` |
| Card / panel | `#0e161f` | `#f8fafb` |
| Raised panel | `#121c27` | `#fbfcfc` |

- **Unchanged.** Lists, menus, dialogs, and tips, which are opaque already (D-DS-204), and every text and status colour.
- **Where it is.** `:root[data-panels="solid"]` in `freeorbit.css`; the app sets the attribute from `look_panels`. A plain Off and On that does not follow the system (D-DS-215). Breeze has no glass, so it draws the same either way, and the row says so (D-DS-214).

### Measured contrast

By WCAG 2.2, in dark, against the page, a glass panel on the page, and the sky's brightest rust and teal points with a glass panel over each.

| Token | Page | Panel | Rust sky | Panel on rust | Teal sky | Panel on teal |
| --- | --- | --- | --- | --- | --- | --- |
| Text | 15.6 | 15.0 | 11.6 | 13.3 | 10.0 | `#15202b` |
| Secondary text | 11.9 | 11.4 | 8.8 | 10.1 | 7.6 | `#36414d` |
| Muted text | 7.4 | 7.1 | 5.5 | 6.3 | 4.7 | `#525c67` |
| Faint | 3.5 | 3.4 | 2.6 | 3.0 | 2.2 | `#8a929b` |
| Accent | 8.9 | 8.5 | 6.6 | 7.5 | 5.7 | `#8a4c0a` deep amber |
| Info, in progress | 9.4 | 9.0 | 7.0 | 8.0 | 6.0 | 7.5 |
| Done | 10.9 | 10.4 | 8.1 | 9.2 | 7.0 | `#1a6b3f` |
| Waiting | 8.3 | 8.0 | 6.1 | 7.0 | 5.3 | 6.5 |
| Failed | 8.1 | 7.7 | 6.0 | 6.8 | 5.2 | `#a33a2a` |
| Input border | 5.0 | 4.8 | 3.7 | 4.3 | 3.2 | `#6b7683` |

- **Text on accent** is 8.8:1.
- **Faint** fails 4.5:1 and is for decoration and disabled text only, as in Breeze.
- **Light.** Text passes 4.5:1 on the page and every panel, higher on a panel than on the page.
  - On the page: text 14.5, secondary 9.2, muted 6.0, accent 5.9, info and in progress 6.0, done 5.7, waiting 6.4, failed 5.8.
  - On the bare rust corner of the light sky, under the sidebar, done falls to 4.4 and failed to 4.5.
  - The main button's dark text on bright amber is 8.8:1, and white on the deep amber 6.7:1.

## Shape and depth

As Deep orbit: the radii below, and outlined boxes with their titles on the frame line.

| Token | Value | Use |
| --- | --- | --- |
| `--radius-small` | 6px | Chips, tags. |
| `--check-radius` | 3px | A tick box, so it never reads as a radio (D-DS-171). |
| `--radius` | 10px | Buttons, fields. |
| `--radius-large` | 12px | Cards, panels. |
| `--radius-window` | 14px | A screenshot's window frame. |

- **Depth** comes from glass panels over the sky, not from shadows or a glow. A dialog's shadow is plain black at 55% (D-DS-205).
- **A step number** sits in a 32px rounded square of the accent at 18%.

## Icons

Nine concepts are drawn as Freeorbit's own, hand-drawn for the space theme: Uplink's mail, Downlink, Crosslink's key, the catalog, the assistant, running, Move, Finish, and the quiet status bar (D-DS-174, D-PW-014). The rest stay Lucide. The list and how the look picks them are in [icons.md](../icons.md#the-freeorbit-looks-own-glyphs).

- The Assistant's star is the one icon in the star yellow, `--icon-star`: `#fdbc4b` dark, `#946108` light (D-DS-175).
- The app icon does not change.

## Title bar

The look draws the window's own title bar, its buttons in the page's header row ([shell.md](../pieces/shell.md#title-bar), D-DS-173): a line, a rounded square, and a cross, in secondary text, each on a 28px button with `--radius` corners. Hover is `--color-tint-strong`; Close's hover is the danger fill. Built in CH-61.

## Motion

In the app, the Freeorbit look moves as Breeze does, on the one scale of D-DS-167 ([states.md](../states.md#motion), D-DS-168). The sky does not move.

On the site, calm, and none at all with reduced motion (D-APP-125).

- Sections fade and rise 12px as they scroll in, once, over 500ms.
- The orbit turns slowly, one lap in 120s or more, and the stars do not twinkle.
- A step lights up as it scrolls into view.
- The hero loop plays muted, only while in view. With reduced motion, its poster shows instead and nothing moves.
