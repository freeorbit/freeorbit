# Theming

How the UI is built so that a look, a theme, and the user's preferences can change how it is drawn (APP-26, APP-39 to APP-43). The stories say what the user sees. This file says what code and frames must do so any look works with no change to a plugin. The analysis behind it is [theming-analysis.md](../research/theming-analysis.md). Adopted 2026-11-08.

## The three layers

| Layer | What it sets | Examples |
| --- | --- | --- |
| Look | How pieces are drawn: corners, borders and shadows, spacing, each control's fill and frame, the icon set, and motion | Breeze, the Freeorbit look, a community look |
| Theme | A look's colors: the greys, light and dark, and the status colors | Breeze Dark, Sage |
| Preferences | The user's own: accent, density, text size, and font | Blue, Compact, Large |

Preferences are applied last and always win. A look never changes layout: what a screen holds and in what order is the same in every look. Community looks and themes are data only: checked values, with no style rules, code, or addresses.

## Token tiers

Every value a look or theme may change is a CSS custom property, in one of three tiers. `packages/ui-kit/src/tokens.css` holds the space and layout scale and the user's preferences, and imports the default look, `packages/ui-kit/src/looks/breeze.css`, which holds Breeze's values. Another look is one more file in `looks/`, whose rules sit on `:root[data-look="<id>"]` (chunk 36a).

1. **Primitive.** The raw scales: the greys, the space steps, the radius steps, the type sizes and weights. Themes and looks set these.
2. **Semantic.** What a value is for: `--color-surface`, `--color-text-muted`, `--space-3`, `--radius`, `--border-width`, `--font-weight-strong`. Pages and plugins read only these.
3. **Component.** One ui-kit piece's own knobs, named after the piece. Only that piece reads them, as `var(--button-fill, <semantic default>)`, so a look sets only the ones it changes. Each control has its fill, border, corner, and padding, and a few have a shadow (decided 2026-11-08):
   - `--button-*` (and `--button-fill-primary`), `--field-*`, `--select-*`, `--menu-*`, `--check-*`, `--radio-*`, `--card-*`, `--segmented-*`, `--panel-*`, `--inset-*`, `--rows-*`, `--dialog-*`, `--help-*`, `--step-number-*`, `--assistant-toggle-fill`, and `--tab-indicator` and `--task-tab-indicator`.
   - More knobs are added when a look needs them, not before.

## Who reads what

- **A plugin or app page** reads semantic tokens only, and uses ui-kit pieces for every control (CS-SHARE). It may use raw sizes for layout, such as a list's width or `100%`, and nothing else.
- **A ui-kit piece** reads its own component tokens and semantic tokens. It never reads a primitive or another piece's tokens.
- **A frame** in `frame.css` reads the same tokens as the piece it draws, so a frame can be shown in any look. The frames keep their own copy of each piece (decided 2026-11-08).
- **A plugin** may define tokens for its own use, built from semantic ones. It never defines a color, a radius, or a border of its own.

## What has a token

These are look values, so they are always tokens, never raw: colors, corners (including circles), border and outline widths, shadows, font weights, letter spacing, line heights, spacing between the space steps, icon stroke, and motion. Raw values are kept for layout only: widths, heights, and sizes that place things.

## Icons

Icons go through the ui-kit `Icon` by concept. An icon set is code, so looks choose among the sets the app bundles, and a community look can name one of them. The stroke width is a token.

## Checks

- `pnpm design:controls` keeps controls in the ui-kit and drawn one way in the frames (CS-SHARE).
- `pnpm design:looks` fails on a raw look value in the ui-kit, a page style, or `frame.css`, with `tools/design/theme-allow.json` saying why for each exception. Layout sizes are not checked, and a value inside a token's fallback does not count.
- Each built-in look is checked for contrast of text and focus on every surface, and the screen review shoots each one.
