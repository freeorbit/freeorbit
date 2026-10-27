# Lunacy project

The Dealphabet design lives in one Lunacy document, [docs/Dealphabet.free](../Dealphabet.free). That path is the current location. A later move is expected. When the file moves, update this page and leave the file where it was put. Do not keep a second copy.

The tools draw into the open document. They do not write this file by themselves. Save in Lunacy after a drawing session so the file on disk matches the canvas.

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

Desktop frames are 1280 by 800, dark, with one muted accent and a separate danger color for delete. The shell is 220 wide on the left. The content starts 40 to the right of it. Confirmations are 540-wide dialogs over a dimmed screen.

Screen lists:

- [App screens](../app/design/screens.md)
- [De-Google Gmail screens](../plugins/degoogle-gmail/design/screens.md)

## PNG copies

The Lunacy export call returns a picture to the chat. It does not write a PNG into the repo. Until that changes, the frames in `docs/Dealphabet.free` are the saved design. Do not treat a missing PNG as a missing screen.
