---
name: lunacy
description: >-
  Read and change Dealphabet frames in the open Lunacy document through its
  MCP tools. Use when implementing or changing a screen that has a Lunacy
  frame, comparing the running app to the design, exporting review copies,
  drawing or editing frames, or when a Lunacy MCP call fails. If Lunacy is
  not answering, use the review PNG and SVG when review_status.py says they
  are in sync. Otherwise stop and ask the user to open Lunacy with MCP enabled.
---

# Lunacy

The design is the open Lunacy document, `docs/design/Dealphabet.free`, read and changed through the Lunacy MCP tools. A screenshot of the frame shows layout, spacing, color, and which row is selected. Frame names are in `docs/app/design/screens.md` and each plugin's `design/screens.md`.

## Before any of that work

Call one Lunacy MCP tool, such as the viewport. Then:

- It answers. Continue from the open document. Screenshot the frame and read its layers. The open document can be ahead of the saved file.
- The namespace needs auth. Authenticate it once and retry. If it still fails, follow "When Lunacy is not answering" below.
- It fails, including connection refused on port 31415. Follow "When Lunacy is not answering" below.

## When Lunacy is not answering

For each frame you need to read or compare, run:

```bash
python3 .cursor/skills/lunacy/scripts/review_status.py <frame> [<frame> ...]
```

`docs/design/review/export.json` records, per frame, when `Dealphabet.free` was last saved, when the PNG and SVG were exported, and a hash of that saved file. The `lunacy-export` skill writes it.

- Every frame you need says `in sync`. Use that frame's PNG and SVG. They match the saved design. Say the export time from the script.
- Any frame says `drift`, `missing copy`, or `not exported`. Stop and ask, using the sentence below. Do not use those copies.

Ask with this sentence and wait:

> Open Lunacy on docs/design/Dealphabet.free with MCP enabled, then tell me to continue.

Drawing and exporting still need Lunacy open. Stop only the work that needs a frame you cannot read. Unrelated work can continue.

## Do not

- Do not start Lunacy yourself. `lunacy` and `lunacy --help` hang. Cursor starts the server as `/usr/bin/lunacy -mcp` from `.cursor/mcp.json`. That server talks to Lunacy on localhost:31415, and connection refused means Lunacy is not open with MCP enabled.
- Do not unzip `docs/design/Dealphabet.free` or read it as JSON. It is not a substitute for the open document or for an in-sync export.
- Do not use a review PNG or SVG when `review_status.py` does not say that frame is in sync.
- Do not keep implementing, comparing, drawing, or exporting while waiting on Lunacy.
