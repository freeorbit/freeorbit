# Lunacy project

The Dealphabet design lives in one Lunacy document, [docs/design/Dealphabet.free](Dealphabet.free). Do not keep a second copy.

The tools draw into the open document. They do not write this file by themselves. Save in Lunacy after a drawing session so the file on disk matches the canvas.

If Lunacy is not open with MCP enabled, the `lunacy` skill checks [docs/design/review/export.json](review/export.json). When the saved design file is unchanged since that export, the PNG and SVG may be used. If the file changed, or a frame was never exported, the skill stops and asks. The `.free` file is not read as a substitute. Drawing and exporting still need Lunacy open.

## Sections

The document cannot grow a new page from the tools, so each area is a section. A section is a root group on the page.

| Section | What belongs there |
| --- | --- |
| `App` | The shell component, and every app-shell frame. |
| `degoogle-gmail` | Every De-Google Gmail frame. |

A later plugin gets its own section, named with its plugin id (`docs/plugins/<plugin-id>/`). It does not share a section with the app or with another plugin.

The shell is a component in `App` and is the master copy. Each screen holds its own plain copy of the shell at its left edge, with the current nav item highlighted. The drawing tools cannot give an instance per-screen state, and instances made inside a frame render broken. After changing the component, update the copies by hand. Default screens show "Assistant off" in the shell. Frames whose name ends in `-ai` add an assistant panel to a screen that already works without it.
## Frames

The frames in this file are a first pass. They are expected to be redrawn as the requirements and the understanding grow. Layout choices are in [choices.md](choices.md). The App and Gmail frames are drawn to [direction.md](direction.md).

Desktop frames are 1280 by 800, dark, with one muted accent and a separate danger color for delete. Light is not a second copy of every frame. The shell is 220 wide on the left. The content starts 40 to the right of it. Confirmations are 540-wide dialogs over a dimmed screen.

Screen lists:

- [App screens](../app/design/screens.md)
- [De-Google Gmail screens](../plugins/degoogle-gmail/design/screens.md)

## Review copies

Each frame is also saved under [docs/design/review](review), as a PNG and an SVG at 1280 by 800, named with the frame name.

- [docs/design/review/app](review/app)
- [docs/design/review/degoogle-gmail](review/degoogle-gmail)

A later plugin gets a folder here named with its plugin id. Refresh the copies with the `lunacy-export` skill. Save the Lunacy document first. The script writes `export.json` beside the copies: when `Dealphabet.free` was last saved, when the PNG and SVG were exported, and a hash of the saved file. A frame is in sync when that hash still matches. Check with `python3 .cursor/skills/lunacy/scripts/review_status.py <frame>`.

The Lunacy file is the source. These copies are the export kept for review. When a frame changes, replace both files for that frame. A missing copy is not a missing screen if the frame is still in the Lunacy file.
