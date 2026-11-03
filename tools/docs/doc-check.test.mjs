import assert from "node:assert/strict";
import { test } from "node:test";

import { anchor, anchors, chunkRows, links, storyIds } from "./doc-check.mjs";

test("links in code are not links", () => {
  const text = "See [a](a.md) and `[b](b.md)`.\n\n```\n[c](c.md)\n```\n";
  assert.deepEqual(links(text), ["a.md"]);
});

test("an anchor matches the way headings link", () => {
  assert.equal(anchor("Every size of window (APP-25)"), "every-size-of-window-app-25");
  assert.equal(anchor("Chunks 14 and 14b: move"), "chunks-14-and-14b-move");
});

test("a heading in a code block is not an anchor", () => {
  assert.deepEqual([...anchors("# One\n\n```\n# Two\n```\n")], ["one"]);
});

test("a chunk row keeps its group and status, and other tables do not count", () => {
  const text = [
    "### Waiting",
    "",
    "| Chunk | Stories | Status | Detail |",
    "| --- | --- | --- | --- |",
    "| 7. Provider | GM-03 | Waiting | Awaits review. |",
    "",
    "### Other",
    "",
    "| Provider | What to try |",
    "| --- | --- |",
    "| Tuta | The same |",
  ].join("\n");
  assert.deepEqual(chunkRows(text), [{ chunk: "7. Provider", group: "Waiting", status: "Waiting" }]);
});

test("only two-digit story IDs count", () => {
  assert.deepEqual([...storyIds("GM-29, DR-05, APP-04, GM-1, SEC-020")], ["GM-29", "DR-05", "APP-04"]);
});
