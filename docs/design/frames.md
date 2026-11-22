# Design frames

The Freeorbit design is one HTML file per frame, under [docs/design/frames](frames). Each one renders to a PNG under [docs/design/review](review), which is what the designer reviews and what the app is compared against. The HTML is the source. Do not keep a second copy of a frame anywhere else.

How to draw, render, check, and compare a frame is in the workflow kit's `design-frames` skill (the `design` plugin). This doc is the Freeorbit part it reads: the areas, the shared pieces, the shell, and the look. The kit's folders and sizes are its defaults, so `.workflow/config.json` sets no `design` key.

## Areas

| Folder | What belongs there |
| --- | --- |
| `frames/shared` | `frame.css`, every piece a frame is built from, `shell.js`, which draws the shell, and `icons.css`, the Lucide icons, written by `node tools/design/icons.mjs`. |
| `frames/app` | Every app-shell frame. |
| `frames/uplink` | Every Uplink frame. |
| `frames/downlink` | Every Downlink frame. |

A later plugin gets its own folder, named with its plugin id (`docs/plugins/<plugin-id>/`). It does not share a folder with the app or with another plugin. Its PNGs go in `review/<plugin-id>/`.

`frame.css` imports the app's design tokens from `packages/ui-kit/src/tokens.css`. A frame and the app use the same colors, type sizes, and spacing. Changing a token in a redraw changes the app too.

`frame.css` keeps its own copy of each piece, and each one reads the same tokens as the ui-kit piece it draws, its component tokens included (D-DS-031). So a frame can be shown in any look or theme by its token values, and a look reaches the frames and the app alike. A raw look value in `frame.css`, such as a 1px border or a 600 weight, fails the look-value check, as in a page style (CS-THEME, [theming.md](theming.md)).

The shell is drawn once, by `shell.js`. Default screens have the assistant off, so no assistant button shows. Frames whose name ends in `-ai` add `<aside class="ai-panel">` after `<main class="content with-panel">`, to a screen that already works without it.

### Skeleton and shell

Start from the closest existing frame and change only what the new state changes. The Accounts frames start from `gm-accounts.html`. Each frame has this skeleton:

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

| Body attribute | Values |
| --- | --- |
| `data-nav` | `gmail`, `downlink`, `catalog`, `settings`, or absent. The highlighted item. |
| `data-plugins` | `installed` (default, Uplink only), `both` (Uplink and Downlink), `none` ("None installed yet"), `off` ("None turned on"). |
| `data-ai-on` | Present when the assistant is on. The assistant button shows in the top right corner, filled if the frame has an `.ai-panel`. |
| `data-jobs` | JSON list of `[title, meta, percent]`. Empty means "Nothing running". |
| `data-shell="none"` | No shell, as on the first-run screen. |

A page starts with `<header class="toolbar">`. Dialogs draw the page behind as `.ghost` placeholder blocks, then `<div class="overlay"><div class="dialog">`; the overlay covers the shell.

A frame draws no scrollbar: the app's thin scrollbar and the few pixels it takes are expected in a screen review (D-DS-090).

Do not draw side-by-side containers that scroll together; the scrolling rule is in [design-system.md](design-system.md#every-size-of-window-app-25), and an unclear case goes to the designer.

## Frames

The frames are a first pass. They are expected to be redrawn as the requirements and the understanding grow. They follow the [design system](design-system.md), drawn in the [Breeze look](looks/breeze.md).

Desktop frames are drawn for 1280 by 800, dark, in the Breeze look, with one muted accent and a separate danger color for delete. Each one must also work in the smallest window, 800 by 560 (APP-25). The narrow rules live once, at the end of `frame.css`. Light is not a second copy of every frame. The shell is 220 wide on the left. The content starts 40 to the right of it. Confirmations are 540-wide dialogs over a dimmed screen. The page behind a dialog is drawn as plain placeholder blocks.

Each frame sits in its section's folder: `frames/<area>/<section>/<frame>.html`, where the section is its `##` heading in the screen list as a slug, such as `ask-and-send` for "Ask and send". `pnpm doc:check` fails a frame or PNG outside its section's folder, so moving a row to another section means moving its files too. Tools find a frame by name, so nothing else needs its folder.

Each row's Reach, which the kit's `design-frames` and `screen-review` skills cover, is how the screen review puts the app beside the frame.

Screen lists:

- [App screens](../app/design/screens.md)
- [Uplink screens](../plugins/uplink/design/screens.md)
- [Downlink screens](../plugins/downlink/design/screens.md)

## Review PNGs

`pnpm design:render` renders each frame to a 1280 by 800 PNG at the same path under `review/`, which the designer reviews. `pnpm design:check` opens every frame at both 1280 by 800 and 800 by 560 and lists anything that runs past the window or is cut off inside its box. No narrow PNG is kept. A layout change to the narrow window is checked in the app, with a screenshot at 800 by 560 from the `app-testing` skill. A PNG is never edited by hand. The HTML and its PNG are committed together.

Each area's review folder has a `storyboard.md`: a contents line with each section and its count, then every PNG in the order a user meets it, two to a row under each heading, with its stories, and what it shows in a numbered list under the grid. `pnpm design:storyboard` writes it from the screen list, in the list's order and under its `##` headings, so the order lives in one place. It also prints the frames changed since `main`, in that order, which is the order to review them in. `pnpm doc:check` fails when a storyboard is out of date.

- [docs/design/review/app](review/app), [storyboard](review/app/storyboard.md)
- [docs/design/review/uplink](review/uplink), [storyboard](review/uplink/storyboard.md)
- [docs/design/review/downlink](review/downlink), [storyboard](review/downlink/storyboard.md)

How a frame looks and the icon sizes are in the [Breeze look](looks/breeze.md). A status is `class="pill s-done"` or `class="status s-done"` (also `s-progress`, `s-waiting`, `s-failed`, `s-none`, `s-skipped`). An icon is `<span class="i i-mail"></span>`, with `md` (18px) or `lg` (22px). A frame that needs a new icon adds its name to `tools/design/icons.mjs` and runs it.
