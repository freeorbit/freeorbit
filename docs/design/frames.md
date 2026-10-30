# Design frames

The Dealphabet design is one HTML file per frame, under [docs/design/frames](frames). Each one renders to a PNG under [docs/design/review](review), which is what Ken reviews and what the app is compared against. The HTML is the source. Do not keep a second copy of a frame anywhere else.

How to draw, render, and compare a frame is in the `design-frames` skill.

## Areas

| Folder | What belongs there |
| --- | --- |
| `frames/shared` | `frame.css`, every piece a frame is built from, `shell.js`, which draws the shell, and `icons.css`, the Lucide icons, written by `node tools/design/icons.mjs`. |
| `frames/app` | Every app-shell frame. |
| `frames/degoogle-gmail` | Every De-Google Gmail frame. |

A later plugin gets its own folder, named with its plugin id (`docs/plugins/<plugin-id>/`). It does not share a folder with the app or with another plugin. Its PNGs go in `review/<plugin-id>/`.

`frame.css` imports the app's design tokens from `packages/ui-kit/src/tokens.css`. A frame and the app use the same colors, type sizes, and spacing. Changing a token in a redraw changes the app too.

The shell is drawn once, by `shell.js`. The body's attributes, and how to draw a frame, are in the `design-frames` skill. Default screens show "Assistant off". Frames whose name ends in `-ai` add an assistant panel to a screen that already works without it.

## Frames

The frames are a first pass. They are expected to be redrawn as the requirements and the understanding grow. Layout choices are in [choices.md](choices.md). The App and Gmail frames are drawn to [direction.md](direction.md).

Desktop frames are drawn for 1280 by 800, dark, with one muted accent and a separate danger color for delete. Each one must also work in the smallest window, 800 by 560 (APP-25). The narrow rules live once, at the end of `frame.css`. Light is not a second copy of every frame. The shell is 220 wide on the left. The content starts 40 to the right of it. Confirmations are 540-wide dialogs over a dimmed screen. The page behind a dialog is drawn as plain placeholder blocks.

Screen lists:

- [App screens](../app/design/screens.md)
- [De-Google Gmail screens](../plugins/degoogle-gmail/design/screens.md)

## Review PNGs

The `design-frames` skill renders each frame to two PNGs: 1280 by 800 in `review/<area>/`, and 800 by 560 in `review/<area>/narrow/`. Ken reviews the wide one. `node tools/design/check.mjs` opens every frame at both sizes and lists anything that runs past the window or is cut off inside its box. A PNG is never edited by hand. The HTML and both PNGs are committed together.

- [docs/design/review/app](review/app)
- [docs/design/review/degoogle-gmail](review/degoogle-gmail)

Frames and the app share one font list, Noto Sans first, then Inter. Noto Sans is installed on this machine (`noto-fonts`), so both render in it. The app does not ship the font yet (chunk 17b bundles it), so where it is missing both fall back to Inter or the system font.

How a frame looks, the Breeze pieces (toolbar strip, group box, inline message, status with an icon), and the icon sizes are in [conventions.md](conventions.md). A status is `class="pill s-done"` or `class="status s-done"` (also `s-progress`, `s-waiting`, `s-failed`, `s-none`, `s-skipped`). An icon is `<span class="i i-mail"></span>`, with `md` (18px) or `lg` (22px). A frame that needs a new icon adds its name to `tools/design/icons.mjs` and runs it.
