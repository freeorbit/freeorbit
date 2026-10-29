# Design frames

The Dealphabet design is one HTML file per frame, under [docs/design/frames](frames). Each one renders to a PNG under [docs/design/review](review), which is what Ken reviews and what the app is compared against. The HTML is the source. Do not keep a second copy of a frame anywhere else.

How to draw, render, and compare a frame is in the `design-frames` skill.

## Areas

| Folder | What belongs there |
| --- | --- |
| `frames/shared` | `frame.css`, every piece a frame is built from, and `shell.js`, which draws the shell. |
| `frames/app` | Every app-shell frame. |
| `frames/degoogle-gmail` | Every De-Google Gmail frame. |

A later plugin gets its own folder, named with its plugin id (`docs/plugins/<plugin-id>/`). It does not share a folder with the app or with another plugin. Its PNGs go in `review/<plugin-id>/`.

`frame.css` imports the app's design tokens from `packages/ui-kit/src/tokens.css`. A frame and the app use the same colors, type sizes, and spacing. Changing a token in a redraw changes the app too.

The shell is drawn once, by `shell.js`, from the frame's body attributes: which item is highlighted, whether plugins are installed or off, the running jobs, and the assistant note. Default screens show "Assistant off". Frames whose name ends in `-ai` add an assistant panel to a screen that already works without it.

## Frames

The frames are a first pass. They are expected to be redrawn as the requirements and the understanding grow. Layout choices are in [choices.md](choices.md). The App and Gmail frames are drawn to [direction.md](direction.md).

Desktop frames are 1280 by 800, dark, with one muted accent and a separate danger color for delete. Light is not a second copy of every frame. The shell is 220 wide on the left. The content starts 40 to the right of it. Confirmations are 540-wide dialogs over a dimmed screen. The page behind a dialog is drawn as plain placeholder blocks.

Screen lists:

- [App screens](../app/design/screens.md)
- [De-Google Gmail screens](../plugins/degoogle-gmail/design/screens.md)

## Review PNGs

Render with `python3 tools/design/render.py`, for every frame, one area, or named frames. It runs headless Chromium at 1280 by 800 and takes under a second a frame.

- [docs/design/review/app](review/app)
- [docs/design/review/degoogle-gmail](review/degoogle-gmail)

A PNG is rendered, never edited. Render again after a frame or `frame.css` changes, and commit the HTML and the PNG together.

Frames and the app share one font list, Inter first. Inter is installed on this machine (`inter-font`), so both render in it. The app does not ship the font yet, so where it is missing both fall back to the system font.
