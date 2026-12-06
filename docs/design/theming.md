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

Every value a look or theme may change is a CSS custom property, in one of three tiers. `packages/ui-kit/src/tokens.css` holds the space and layout scale and the user's preferences, and imports the looks.

- `looks/breeze.css` holds Breeze's values on `:root`, the base every look builds on.
- `looks/freeorbit.css` holds the default look's, on `:root` with no `data-look` and on `:root[data-look="freeorbit"]`, so frames and a new install draw it (D-DS-164).
- Another look is one more file in `looks/`, whose rules sit on `:root[data-look="<id>"]` (chunk 36a).

1. **Primitive.** The raw scales: the greys, the space steps, the radius steps, the type sizes and weights. Themes and looks set these.
2. **Semantic.** What a value is for: `--color-surface`, `--color-text-muted`, `--space-3`, `--radius`, `--border-width`, `--font-weight-strong`. Pages and plugins read only these.
   - `--sky` is the look's backdrop: images painted over `--color-bg` behind the whole window, fixed to it, and `none` where a look has none, such as Breeze (D-DS-209). The body, a group box's title patch, and `--surface-backdrop` read it.
   - `--surface-backdrop` is a panel's surface as the window shows it, the surface over the sky; something pinned inside a panel over scrolling content paints it, fixed to the window, as Downlink's request steps do (D-DS-209).
   - Solid panels (APP-26.15) sets `data-panels="solid"` on the root, and a look with glass gives `--sky`, its surfaces, and the shell's fills opaque values under it (D-DS-213).
3. **Component.** One ui-kit piece's own knobs, named after the piece. Only that piece reads them, as `var(--button-fill, <semantic default>)`, so a look sets only the ones it changes. Each control has its fill, border, corner, and padding, and a few have a shadow (D-DS-032):
   - `--button-*` (and `--button-fill-primary`), `--field-*`, `--select-*`, `--menu-*`, `--check-*`, `--radio-*`, `--card-*`, `--segmented-*`, `--panel-*`, `--inset-*`, `--rows-*`, `--dialog-*`, `--help-*`, `--step-number-*`, `--assistant-toggle-fill`, `--icon-own`, `--icon-standard`, `--icon-star`, `--window-button-radius`, `--window-close-fill`, `--window-close-text`, and `--tab-indicator` and `--task-tab-indicator`.
   - Also `--guide-*`, `--progress-*`, `--card-picked-*`, `--table-*`, `--tip-*`, `--placeholder-*`, `--scrollbar-*`, each piece's own size token, and `--legend-bg`, the fill a group box sits on (none on the page, a panel's or dialog's on one).
   - The shell's `--sidebar-fill`, `--statusbar-fill`, and `--statusbar-blur`, and the page head's `--page-header-fill` (D-DS-209).
   - Each piece's own list is in its spec under [pieces/](pieces). More knobs are added when a look needs them, not before.

## Who reads what

- **A plugin or app page** reads semantic tokens only, and uses ui-kit pieces for every control (CS-SHARE). It may use raw sizes for layout, such as a list's width or `100%`, and nothing else.
- **A ui-kit piece** reads its own component tokens and semantic tokens. It never reads a primitive or another piece's tokens.
- **A frame** draws each piece from `kit.css`, built from the ui-kit's own styles, so a frame can be shown in any look (D-DS-064, D-DS-092).
- **A plugin** may define tokens for its own use, built from semantic ones. It never defines a color, a radius, or a border of its own.

## What has a token

These are look values, so they are always tokens, never raw: colors, corners (including circles), border and outline widths, shadows, font weights, letter spacing, line heights, spacing between the space steps, icon stroke, and motion.

A control's own size is a token too: a shared one in `tokens.css`, or the piece's own with its default. Raw values are kept for layout only: widths, heights, and sizes that place things on a page.

## Icons

Icons go through the ui-kit `Icon` by concept. An icon set is code, so looks choose among the sets the app bundles, and a community look can name one of them. The stroke width is a token.

## Checks

- **Screens use the pieces.** `pnpm design:controls` is the one check for it (CS-SHARE, D-DS-136). It fails:
  - a raw `button`, `input`, `select`, `textarea`, `table`, `dialog`, `progress`, or `a` in the app or a plugin, and any other element made clickable;
  - a page style that draws a framed control, or a box: a corner with a border or a fill. The shell's own boxes wait for chunk 36 (gap 31);
  - a control drawn two ways in the frames.
  - An allowed control says why in `tools/design/controls-allow.json`. The boxes pages drew when the check began are listed there, and that list only gets shorter unless a decision says otherwise.
- `pnpm design:looks` fails on a raw look value in the ui-kit, a page style, or `frame.css`, with `tools/design/theme-allow.json` saying why for each exception. A value inside a token's fallback does not count.
  - **Sizes (D-DS-066).** It fails a raw size in a ui-kit piece. In the app and each plugin it counts the raw sizes in page styles against `sizes` in the allow file: the count may fall, and rises only with a decision. `frame.css`'s sizes wait for chunk 39a.
  - **Tokens.** It fails a token read with no fallback that no style or component defines.
- **Kit styles.** `pnpm design:kit --check` and `pnpm design:pieces --check` fail when `frames/shared/kit.css`, `pages.css`, or the gallery is not what the app's styles and components build to ([frames.md](frames.md#one-set-of-styles)).
- **Stale frames and gallery pictures.** `pnpm design:stale` fails a frame with a piece's old markup, and `pnpm design:snapshots` a piece whose picture changed with no decision ([the gallery](frames.md#the-gallery)).
- **The edit hook.** In Claude Code, an edit to a UI style, a ui-kit piece, or a frame is told where that file's spec is, by `tools/design/spec-reminder.mjs`. OpenCode runs no hooks, so there the `design-system` skill is the way in.
- Each built-in look is checked for contrast of text and focus on every surface, and the screen review shoots each one.
