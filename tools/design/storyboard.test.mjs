import assert from "node:assert/strict";
import { test } from "node:test";

import { changed, frames, grid, screenLists, storyboard } from "./storyboard.mjs";

const LIST = [
  "# Demo screens",
  "",
  "## Start",
  "",
  "| Frame | Stories | What it shows |",
  "| --- | --- | --- |",
  "| `d-start` | D-01 | Nothing yet. |",
  "",
  "## Later",
  "",
  "| Frame | Stories | What it shows |",
  "| --- | --- | --- |",
  "| `d-later` | D-02, D-03 | A | B. |",
].join("\n");

test("screen lists are found by the repo's shape", () => {
  const tracked = ["docs/app/design/screens.md", "docs/plugins/demo/design/screens.md", "docs/plugins/demo/overview.md"];
  assert.deepEqual(screenLists(tracked), [
    ["app", "docs/app/design/screens.md"],
    ["demo", "docs/plugins/demo/design/screens.md"],
  ]);
});

test("frames keep their order and the heading above them", () => {
  assert.deepEqual(
    frames(LIST).map((row) => [row.frame, row.section, row.caption]),
    [
      ["d-start", "Start", "Nothing yet."],
      ["d-later", "Later", "A | B."],
    ],
  );
});

test("a Reach column between the stories and the caption is skipped", () => {
  const list = "## Wait\n\n| Frame | Stories | Reach | What it shows |\n| --- | --- | --- | --- |\n| `d-wait` | D-02 | `d-scenario › go #/x` | Waiting. |\n";
  assert.deepEqual(frames(list).map((row) => [row.frame, row.stories, row.caption]), [["d-wait", "D-02", "Waiting."]]);
});

test("a table of screens with no frame gives no pictures", () => {
  const list = "## Wait\n\n| Frame | Stories | What it shows |\n| --- | --- | --- |\n| `d-wait` | D-02 | Waiting. |\n\n## Screens with no frame\n\n| Screen | Reach | Why no frame |\n| --- | --- | --- |\n| `d-fresh` | `d-fresh › go #/catalog` | Fresh. |\n";
  assert.deepEqual(frames(list).map((row) => row.frame), ["d-wait"]);
});

test("a storyboard numbers the frames under their headings", () => {
  const text = storyboard("demo", "docs/plugins/demo/design/screens.md", LIST);
  assert.match(text, /^# Demo screens: storyboard$/m);
  assert.match(text, /\(\.\.\/\.\.\/\.\.\/plugins\/demo\/design\/screens\.md\)/);
  assert.match(text, /## Start\n\n<table>\n<tr>\n<td [^>]*><a href="d-start\.png"><img src="d-start\.png" alt="d-start" width="100%"><\/a><br><b>1\. d-start<\/b><br>D-01<\/td>\n<\/tr>\n<\/table>/);
  assert.match(text, /^1\. \*\*d-start\*\* \(D-01\)\. Nothing yet\.$/m);
  assert.match(text, /## Later\n\n<table>[\s\S]*<b>2\. d-later<\/b>/);
});

test("frames to review follow the story order, from HTML or PNG changes", () => {
  const paths = ["docs/design/review/demo/d-later.png", "docs/design/frames/demo/d-start.html", "docs/design/frames/other/d-start.html"];
  assert.deepEqual(changed("demo", frames(LIST), paths), ["d-start", "d-later"]);
  assert.deepEqual(changed("demo", frames(LIST), ["docs/design/frames/shared/frame.css"]), []);
});

test("the grid puts two frames in a row", () => {
  const rows = Array.from({ length: 5 }, (_, i) => ({ frame: `f-${i}`, stories: "D-01", n: i + 1 }));
  const lines = grid(rows);
  assert.equal(lines.filter((line) => line === "<tr>").length, 3);
  assert.equal(lines.filter((line) => line.startsWith("<td")).length, 5);
});
