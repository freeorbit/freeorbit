---
name: design-frames
description: >-
  Draw, change, render, and read Freeorbit design frames. A frame is one
  HTML file under docs/design/frames/<area>/<section>/, rendered by headless Chromium
  to a 1280 by 800 PNG under docs/design/review/<area>/<section>/. Use when drawing or
  redrawing a screen (Step 2), implementing or comparing a screen that has a
  frame, refreshing review PNGs, or adding a plugin's frames.
---

# Design frames

The design is plain files in the repo. The HTML is the source. The PNG is what Ken reviews and what the app is compared against. Frame names and their stories are in `docs/app/design/screens.md` and each plugin's `design/screens.md`. The rules are in `docs/design/frames.md`, the layout and the rules for every look are in `docs/design/design-system.md`, and the Breeze look the frames are drawn in is `docs/design/looks/breeze.md`.

## Files

Folders, size, tokens, and the shell are in `docs/design/frames.md`. A frame is `docs/design/frames/<area>/<section>/<frame>.html`, in the folder of its `##` section in `screens.md`. Its PNG is the same path under `docs/design/review/` with `.png`. A new frame goes under its section's folder.

Use `var(--color-...)` and the shared classes in `frame.css`. Do not hard-code a color. The layout follows `docs/design/design-system.md`, and the drawing follows `docs/design/looks/breeze.md`: a page starts with `<header class="toolbar">`, statuses use the `s-` classes, and icons are `<span class="i i-<name>"></span>` from `icons.css` (see `docs/design/frames.md`). A piece used by more than one frame goes in `frame.css`, and a change to a shared piece is checked on every frame that uses it. A one-off may use a small `<style>` in the frame's head.

## Draw or change a frame

1. Read the stories and the frame's row in `screens.md`. Design follows the stories. It does not invent a journey.
2. Start from the closest existing frame. Copy it and change only what the new state changes. The Accounts frames start from `gm-accounts.html`.
3. Each frame has this skeleton:

   ```html
   <!doctype html>
   <html lang="en">
   <head>
   <meta charset="utf-8">
   <title>gm-accounts</title>
   <link rel="stylesheet" href="../../shared/frame.css">
   </head>
   <body data-nav="gmail">
   <main class="content"> ... </main>
   <script src="../../shared/shell.js"></script>
   </body>
   </html>
   ```

   Body attributes for the shell:

   | Attribute | Values |
   | --- | --- |
   | `data-nav` | `gmail`, `downlink`, `catalog`, `settings`, or absent. The highlighted item. |
   | `data-plugins` | `installed` (default, Uplink only), `both` (Uplink and Downlink), `none` ("None installed yet"), `off` ("None turned on"). |
   | `data-ai-on` | Present when the assistant is on. The assistant button shows in the top right corner, filled if the frame has an `.ai-panel`. |
   | `data-jobs` | JSON list of `[title, meta, percent]`. Empty means "Nothing running". |
   | `data-shell="none"` | No shell, as on the first-run screen. |

4. Dialogs: the page behind is `.ghost` placeholder blocks, then `<div class="overlay"><div class="dialog">`. The overlay covers the shell.
5. Frames ending in `-ai` add `<aside class="ai-panel">` after `<main class="content with-panel">`. The same screen must already work without it.

## Render and check

```bash
python3 tools/design/render.py                    # every frame
python3 tools/design/render.py uplink     # one area
python3 tools/design/render.py gm-accounts gm-move
```

Render only the frames you changed, unless a shared file changed. Each frame renders at 1280 by 800. Then run the checker on the same frames, which opens every frame at 1280 by 800 and at 800 by 560 (APP-25) and lists what runs past the window or is cut off:

```bash
node tools/design/check.mjs                       # every frame
node tools/design/check.mjs gm-accounts           # named frames, an area, or area/section such as uplink/move
```

A frame renders in under a second, inside the sandbox. Then read the PNG. No narrow PNG is kept. When a change affects the narrow layout, take an app screenshot at 800 by 560 with the `app-testing` skill and read it. The image reader caches by path, so copy the PNG to a new name first, such as `cp docs/design/review/app/catalog/app-catalog.png .cache/view/app-catalog-2.png`, and read the copy. Look for clipped or overflowing text, missing pieces, and a layout that does not match the story. Fix and render again. Two or three passes should be enough. Then run `pnpm design:storyboard`, which rewrites each area's `docs/design/review/<area>/storyboard.md` and prints the frames to review in story order. Ken then reviews the PNGs in that order, from the storyboard. Send them through `pnpm design:annotate`, each named and with a purple `new` box on what is new or changed, as [AGENTS.md](../../../AGENTS.md) says.

Render again after changing a frame or `frame.css`, and commit the HTML and PNG together. A PNG that is older than its HTML is out of date. Render it rather than trusting it.

## Compare the app with a frame

Render the frame, then screenshot the same state of the app with the `app-testing` skill. Read both images and report differences in layout, text, and color. Both use the same tokens and the same font, Noto Sans, so a difference is real. The `screen-review` skill does this: `node .claude/skills/screen-review/scripts/screens.mjs <frame>` puts the app beside the frame, from the frame's Reach in `screens.md`. Run it as soon as a screen renders, not only at chunk end: a screen built from a frame's words alone drifts from its picture. A new frame gets its Reach row in the same change: its scenario and steps, or `none, <chunk>: <reason>` naming the chunk that will reach it.

A question to Ken about a frame comes with the rendered PNG, or the frame and app side by side, sent just before it, as [AGENTS.md](../../../AGENTS.md) says. Label and mark it with `pnpm design:annotate`.

## Do not

- Do not edit a PNG under `docs/design/review/` by hand. Render it.
- Do not use JavaScript in a frame beyond `shell.js`. A frame is a still picture of one state.
- Do not draw side-by-side containers that scroll together; the scrolling rule is in [design-system.md](../../../docs/design/design-system.md#every-size-of-window-app-25), and an unclear case goes to Ken.
- Do not give anything a fixed width that can push past an 800-wide window, and do not add a breakpoint in a frame. The narrow rules are in `frame.css`, in [design-system.md](../../../docs/design/design-system.md#every-size-of-window-app-25).
- Do not add a font, an image library, or a build step to frames without asking Ken.
