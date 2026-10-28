---
name: lunacy-export
description: >-
  Export Dealphabet Lunacy frames as PNG and SVG review copies under
  docs/design/review, including later plugin sections. Use when the user
  asks to export Lunacy frames, refresh review copies, or save PNG or SVG
  snapshots of App, degoogle-gmail, or another plugin's screens.
---

# Lunacy export

Follow the `lunacy` skill first. If Lunacy is not answering, stop and ask. Do not run the export until it is.

Refresh the review copies of frames in the open Lunacy document. The source file is `docs/design/Dealphabet.free`. The copies are the export kept for later review.

## Run

From the repo root:

```bash
python3 .cursor/skills/lunacy-export/scripts/export_reviews.py
python3 .cursor/skills/lunacy-export/scripts/export_reviews.py app-privacy gm-overview
```

No names exports every frame in every section. Names export only those frames. A later plugin is a section named with its plugin id. Its copies go in `docs/design/review/<plugin-id>/`. The App section is stored as `docs/design/review/app/`.

Each frame is written as `<frame-name>.png` and `<frame-name>.svg` at 1280 by 800. The script skips the Shell component and section titles.

Save the document in Lunacy before exporting. The stamp hashes the file on disk, and an unsaved canvas would not match that file. Lunacy must already be open on this document. Do not run `lunacy --help`. Do not rewrite the script's client. It sends one JSON line per message. A Content-Length header is rejected.

## After a run

The script records each exported frame in `docs/design/review/export.json`: when the saved design was last updated, when the PNG and SVG were written, and a hash of `Dealphabet.free`. A later change to that file makes those frames drift. The record belongs with the copies.

The Lunacy file stays the source. When a frame changes, replace both copies. When a new plugin section appears, add its review folder to the list in `docs/design/lunacy.md`. Do not commit unless the user asks.
