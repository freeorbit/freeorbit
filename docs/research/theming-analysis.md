# Looks and themes: what the UI needs first

Analysis for APP-39 to APP-43, on 2026-11-08, after chunk 35d. A look changes only values, never markup or style rules (decided 2026-11-08), so every value that is not a token is a place no look can reach. The counts come from `node tools/design/theme-audit.mjs`.

## What is ready

- **Every color is a token.** No page or ui-kit style holds a hex or rgb color. One `color-mix(…, black)` in the danger button is the only literal.
- **Settings already switch values.** Appearance, accent, scheme, density, text size, corners, and font are attributes on the root that swap token values. That is a small theme system already.
- **Pages draw no controls of their own** (CS-SHARE, chunks 35c and 35d), so a look only has to reach the ui-kit, not each plugin.
- **One icon map.** Every icon goes through the ui-kit `Icon`, by concept, so an icon set can be swapped in one place.
- **One inline style**, in the error screen, and it reads tokens.
- **Motion is almost absent**: one transition. A look can add motion through tokens without undoing anything.

## What a look cannot reach yet

681 raw values, by kind and area:

| Area | Corners | Borders | Spacing | Sizes | Type | All |
| --- | --- | --- | --- | --- | --- | --- |
| ui-kit | 5 | 57 | 32 | 62 | 29 | 187 |
| app | 2 | 20 | 8 | 31 | 13 | 74 |
| Uplink | 8 | 21 | 40 | 41 | 65 | 175 |
| Downlink | 2 | 20 | 5 | 24 | 25 | 76 |
| frame.css | 6 | 50 | 23 | 60 | 30 | 169 |

What they are:

- **Border widths.** 168 borders and outlines are a raw `1px` or `2px`. A flat look, with no borders, or a bold one could not change them. The colors are already tokens.
- **Weights and letter spacing.** `font-weight: 600` appears 93 times, label spacing (`0.04em`, `0.08em`) 26 times, line heights 17 times. A look could not change how strong a heading or a label reads.
- **Small spacing in px.** About 108 paddings, margins, and gaps use px between the space steps, such as `5px`, `6px`, `7px`, and `1px` nudges.
- **Circles.** 19 `border-radius: 50%`, for dots, radios, and step numbers. They are a shape a look might change, such as a square step number.
- **How a control is filled.** Breeze's buttons and selects use a gradient written into their own style, so a flat look could not drop it.
- **Sizes.** 218, but most are layout (`100%`, a list's width, a 14px tick box) and stay out of a look's reach on purpose, since a look never changes layout.
- **The frames repeat the ui-kit.** `frame.css` holds its own copy of each piece, 169 raw values, so a look would be drawn twice and could drift between the two.
- **No component tokens.** Each ui-kit piece reads the shared tokens straight, so a look cannot change one piece, such as tabs, without changing every piece that reads the same token.
- **Icons are code.** The icon set is Lucide components with a fixed stroke of 1.75. A community look, being data only, can only pick among built-in sets.

## Suggested conventions

These go to Ken, then into a `theming.md` design doc and a CS-THEME code standard.

1. **Three tiers of token.**
   - Primitive: raw scales, such as the greys, the space steps, and the radius steps. Themes and looks set these.
   - Semantic: what something is for, such as `--color-surface`, `--space-3`, or `--radius`. Pages and plugins read only these.
   - Component: one piece's own knobs, such as `--button-fill`, `--button-border`, `--field-border`, `--tab-indicator`, and `--focus-ring`. Only that ui-kit piece reads them, and a look sets them.
2. **Who sets what.** A look sets shape primitives and component tokens. A theme sets color primitives and semantic colors. The user's preferences, accent, density, text size, and font, are applied last and always win.
3. **New semantic tokens** for what the audit found raw: border width, focus ring width, the strong weight, label spacing, body line height, the circle shape, and icon stroke.
4. **No raw look values outside the ui-kit.** A page style may use raw sizes for layout only. Corners, borders, shadows, weights, and spacing are tokens. The audit becomes the check, as the controls check did, with an allowlist that says why.
5. **The frames read the same tokens.** `frame.css` pieces read the component tokens too, so a frame can be shown in any look. Whether the frames should be drawn from the ui-kit itself, to stop the copy, is a Step 3 question.
6. **A look is checked before it is used.** Contrast for text and focus on every surface, and the screen review run in each built-in look.
7. **Icon sets are built in.** A look names one of the bundled sets, and its stroke is a token.

## Not answered here

- The file format for a look or theme, and how it is checked and installed. That is Step 3 (open questions, chunk 36).
- The Freeorbit look's design. That is its Step 2.
