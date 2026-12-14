# Design frames

The Freeorbit design is one HTML file per frame, under [docs/design/frames](frames). Each one renders to a PNG under [docs/design/review](review), which is what the designer reviews and what the app is compared against. The HTML is the source. Do not keep a second copy of a frame anywhere else.

How to draw, render, check, and compare a frame is in the workflow kit's `design-frames` skill (the `design` plugin). This doc is the Freeorbit part it reads: the areas, the shared pieces, the shell, and the look. The kit's folders and sizes are its defaults, so `.workflow/config.json` sets no `design` key.

## Areas

| Folder | What belongs there |
| --- | --- |
| `frames/shared` | `frame.css`, every piece a frame is built from, `shell.js`, which draws the shell, and `icons.css`, the Lucide icons, written by `node tools/design/icons.mjs`. Also `kit.css`, `pages.css`, and `pieces.html`, all generated, as [One set of styles](#one-set-of-styles) says. |
| `frames/app` | Every app-shell frame. `frames/app/gallery` is generated too, as [The gallery](#the-gallery) says. |
| `frames/uplink` | Every Uplink frame. |
| `frames/downlink` | Every Downlink frame. |
| `frames/crosslink` | Every Crosslink frame. |

A later plugin gets its own folder, named with its plugin id (`docs/plugins/<plugin-id>/`). It does not share a folder with the app or with another plugin. Its PNGs go in `review/<plugin-id>/`.

`frame.css` imports the app's design tokens from `packages/ui-kit/src/tokens.css`. A frame and the app use the same colors, type sizes, and spacing. Changing a token in a redraw changes the app too.

A frame draws each piece from `kit.css`, built from the ui-kit's own styles, so a look reaches the frames and the app alike ([one set of styles](#one-set-of-styles)). `frame.css` holds the shell and the layout helpers. A raw look value in it, such as a 1px border or a 600 weight, fails the look-value check, as in a page style (CS-THEME, [theming.md](theming.md)).

The shell is drawn once, by `shell.js`. Default screens have the assistant off, so no assistant button shows. Frames whose name ends in `-ai` add `<aside class="ai-panel fo-AssistantPanel-panel">` after `<main class="content with-panel">`, to a screen that already works without it.

### Skeleton and shell

Start from the closest existing frame and change only what the new state changes. The Accounts frames start from `gm-accounts.html`. Each frame has this skeleton:

```html
<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>gm-accounts</title>
<link rel="stylesheet" href="../../shared/kit.css">
<link rel="stylesheet" href="../../shared/pages.css">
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
| `data-nav` | `gmail`, `downlink`, `crosslink`, `catalog`, `settings`, or absent. The highlighted item. |
| `data-plugins` | `installed` (default, Uplink only), `both` (Uplink and Downlink), `all` (with Crosslink), `none` ("None installed yet"), `off` ("None turned on"). |
| `data-ai-on` | Present when the assistant is on. The assistant button shows in the top right corner, filled if the frame has an `.ai-panel`. |
| `data-jobs` | JSON list of `[title, meta, percent]`. Empty means "Nothing running". |
| `data-title-bar` | `system` for the system's frame. Otherwise the window's own buttons are drawn in the top right corner, on every frame, `data-shell="none"` too (D-DS-173). |
| `data-shell="none"` | No shell, as on the first-run screen. |

A page starts with `<header class="fo-PageHeader-toolbar">`. Dialogs draw the page behind as `.ghost` placeholder blocks, then `<div class="fo-ConfirmDialog-overlay"><div class="fo-ConfirmDialog-dialog">`; the overlay covers the shell.

A frame draws no scrollbar: the app's thin scrollbar and the few pixels it takes are expected in a screen review (D-DS-090).

Do not draw side-by-side containers that scroll together; the scrolling rule is in [design-system.md](design-system.md#every-size-of-window-app-25), and an unclear case goes to the designer.

## One set of styles

How the frames and the app come to draw each piece from the same styles (D-DS-064, D-DS-092). Chunk 39a1 built `kit.css`, 39a2 moved the 160 frames onto it and deleted the copies from `frame.css`, and 39b1 built the gallery.

```mermaid
flowchart LR
  kit[ui-kit styles, CSS modules] --> script[pnpm design:kit]
  shell[app shell styles] --> script
  script --> kitcss[shared/kit.css, generated]
  pages[app and plugin page styles] --> script
  script --> pagescss[shared/pages.css, generated]
  kitcss --> frame[a frame's HTML]
  pagescss --> frame
  framecss[frame.css: shell, layout helpers] --> frame
  icons[icons.css] --> frame
  kit --> app[the app]
```

- **One source.** A piece's styles are written once, in its ui-kit style file. `pnpm design:kit` builds them, and the app shell's, into `frames/shared/kit.css` with the tools already installed. It is generated: never edit it by hand.
- **Readable names.** A class is `fo-<File>-<class>`, such as `fo-Button-primary` or `fo-Switch-knob`, so a frame says which piece it draws.
- **Page styles.** `pnpm design:kit` also builds the app's and each plugin's page styles into `frames/shared/pages.css`. A page's class is `<area>-<File>-<class>` with the frames' prefixes: `gm-Guides-row`, `dr-Overview-blocks`, `app-Settings-swatch` (D-DS-097). A new plugin adds its prefix to `AREAS` in `tools/design/kit-css.mjs`.
- **A composed class is written twice.** Where a style `composes` another file's class, the frame writes both names, as the app does: `app-FolderMissing-page app-FirstRun-page`.
- **Kept in step.** Both files are committed, as `icons.css` is. `pnpm check` runs `pnpm design:kit --check` and `pnpm design:pieces --check`, which fail when a file is not what the ui-kit builds to now.
- **A frame writes the piece's own HTML.** The same elements and attributes the component renders: a real `button`, `disabled`, `aria-pressed`, `aria-selected`. Copy it from `shared/pieces.html`.
- **A drawn state.** Hover, pressed, and focus are `data-show="hover"`, `"pressed"`, or `"focus"` on the element that has that state in the app. `kit.css` draws it as the real one (D-DS-109).
- **Icons stay as they are.** A frame draws an icon as `<span class="i i-mail">` from `icons.css`, and the gallery writes each icon that way. An icon `icons.css` lacks stops the gallery's build, naming it.
- **What `frame.css` keeps.** The shell that `shell.js` draws, the layout helpers such as `hstack` and `grow`, the text helpers, and a page's own layout. It draws no piece.

### The gallery

Every ui-kit piece in every form and state, and the assistant panel's parts (D-DS-065, D-DS-112). The shell's sidebar and status bar join in chunk 36 (gap 31).

- **One list.** The samples are in `apps/desktop/src/gallery`, as screens in its `sheets.ts`. A new piece, form, or state gets its sample there in the same change.
- **Three outputs.** `pnpm design:pieces` renders the real components into `shared/pieces.html`, each sample with its HTML to copy, and into a screen a sheet in `frames/app/gallery`. The debug app draws the same sheet at `#/gallery/<sheet>`, for the screen review. A release build holds no gallery (D-DS-111).
- **Stale frames.** `pnpm design:stale` fails a frame that writes a piece other than the gallery draws it: another element, outside its part, without a class it always has beside it, or a bare control (D-DS-119). After a piece's markup changes, run `pnpm design:pieces`, then fix the frames it names.
- **Pictures.** `pnpm design:snapshots` keeps a hash for each sample, with a fresh install's settings and no combinations (D-DS-122).
  - A changed, new, or dropped picture fails. `--show` writes each change, main's before against after, for an ask page.
  - `--accept D-DS-NNN [piece]` keeps the new pictures, once the designer's decision is logged (D-DS-110).
  - On a computer that draws text differently it compares nothing and says so.
  - It and the kit styles check run when a UI, frame, or design tool file changed, and with `pnpm check --all` (D-DS-134).

### What a frame may set itself

A frame follows the rule a page follows (D-DS-091). `pnpm design:frames` checks it, in `pnpm check`.

- **Known classes only.** A class in none of `kit.css`, `pages.css`, `frame.css`, and `icons.css` fails, unless the frame's own style block defines it.
- **Layout only, inline.** An inline style may set a width, a height, a padding, or where something sits. A color, a border, a font, or an opacity fails. A custom property, such as a swatch's color, is data and passes.
- **A style block holds layout only.** The check fails a look value in a frame's own style block, as inline (D-DS-098, D-DS-099). Eight frames keep a block for layout alone.

### What a frame adds

A drawing is still, and its fields hold fixed words, so `frame.css` and `shell.js` add four things the app does not need.

- **No motion.** The motion tokens are zero, so a dialog is drawn open, not fading in, and a loading Placeholder shows at once (D-DS-104). An animation is held at its start, so a frame renders the same each time.
- **A field as wide as its words**, unless the frame sets its width. One too narrow for them ends in an ellipsis.
- **A partly ticked box** is `<input type="checkbox" data-mixed>`; `shell.js` sets it, since HTML has no attribute for it.
- **A link first in the stylesheets.** A frame links `kit.css`, then `pages.css`, then `frame.css`, so a page style wins over a piece and a layout helper over both.

### What frame.css still holds

`frame.css` draws no piece and no page part now (D-DS-098). It holds the shell that `shell.js` draws, where the assistant panel sits, `whole` for a frame that shows a scrolling part whole, the ghost blocks behind a dialog, the layout helpers such as `hstack`, `split`, and `fill`, and the text helpers such as `small` and `muted`.

## Frames

The frames are a first pass. They are expected to be redrawn as the requirements and the understanding grow. They follow the [design system](design-system.md), drawn in the default [Freeorbit look](looks/freeorbit.md) (D-DS-164).

Desktop frames are drawn for 1280 by 800, dark, in the Freeorbit look, with one muted accent and a separate danger color for delete. Each one must also work in the smallest window, 800 by 560 (APP-25). The narrow rules live once, at the end of `frame.css`. Light is not a second copy of every frame. The shell is 220 wide on the left. The content starts 40 to the right of it. Confirmations are 540-wide dialogs over a dimmed screen. The page behind a dialog is drawn as plain placeholder blocks.

Each frame sits in its section's folder: `frames/<area>/<section>/<frame>.html`, where the section is its `##` heading in the screen list as a slug, such as `ask-and-send` for "Ask and send". `pnpm doc:check` fails a frame or PNG outside its section's folder, so moving a row to another section means moving its files too. Tools find a frame by name, so nothing else needs its folder.

Each row's Reach, which the kit's `design-frames` and `screen-review` skills cover, is how the screen review puts the app beside the frame.

To redraw a frame to the app, as a designer's "redraw the frame" asks, run `pnpm design:capture <screen>`, or with `--panel` for the assistant panel too. It starts the app on the row's Reach, takes the page, names its classes as the frames do, and writes it into the frame. Render it, read it beside the app, and trim what a still frame cannot show, such as rows past a list's scroll.

Screen lists:

- [App screens](../app/design/screens.md)
- [Uplink screens](../plugins/uplink/design/screens.md)
- [Downlink screens](../plugins/downlink/design/screens.md)
- [Crosslink screens](../plugins/crosslink/design/screens.md)

## Review PNGs

`pnpm design:render` renders each frame to a 1280 by 800 PNG at the same path under `review/`, which the designer reviews. `pnpm design:check` opens every frame at both 1280 by 800 and 800 by 560 and lists anything that runs past the window or is cut off inside its box. No narrow PNG is kept. A layout change to the narrow window is checked in the app, with a screenshot at 800 by 560 from the `app-testing` skill. A PNG is never edited by hand. The HTML and its PNG are committed together.

Each area's review folder has a `storyboard.md`: a contents line with each section and its count, then every PNG in the order a user meets it, two to a row under each heading, with its stories, and what it shows in a numbered list under the grid. `pnpm design:storyboard` writes it from the screen list, in the list's order and under its `##` headings, so the order lives in one place. It also prints the frames changed since `main`, in that order, which is the order to review them in. `pnpm doc:check` fails when a storyboard is out of date.

- [docs/design/review/app](review/app), [storyboard](review/app/storyboard.md)
- [docs/design/review/uplink](review/uplink), [storyboard](review/uplink/storyboard.md)
- [docs/design/review/downlink](review/downlink), [storyboard](review/downlink/storyboard.md)
- [docs/design/review/crosslink](review/crosslink), [storyboard](review/crosslink/storyboard.md)

How a frame looks is in the [Freeorbit look](looks/freeorbit.md), and the icon sizes, which every look shares, in the [Breeze look](looks/breeze.md). Each piece's HTML is in the gallery, `shared/pieces.html`. An icon is `<span class="i i-mail"></span>`, with `md` (18px) or `lg` (22px). A frame that needs a new icon adds its name to `tools/design/icons.mjs` and runs it.
