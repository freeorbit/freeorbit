import assert from "node:assert/strict";
import { test } from "node:test";

import { report, toolRows } from "./doctor.mjs";

const TABLE = [
  "| Tool | What it is for | Need | Runs on | Without it |",
  "| --- | --- | --- | --- | --- |",
  "| `cargo` | Builds it. | required | all | Nothing builds. |",
  "| `gh` | Pull requests. | optional | all | Use the website. |",
  "| `Xvfb` | A hidden display. | optional | linux | The window shows. |",
].join("\n");

test("the table gives each tool and leaves the header out", () => {
  assert.deepEqual(
    toolRows(TABLE).map((row) => row.name),
    ["cargo", "gh", "Xvfb"],
  );
});

test("only a required tool fails", () => {
  const rows = toolRows(TABLE);
  assert.equal(report(rows, (name) => name === "cargo", "linux").failed, false);
  assert.equal(report(rows, () => false, "linux").failed, true);
});

test("a tool for another system is not missing", () => {
  const { lines } = report(toolRows(TABLE), (name) => name !== "Xvfb", "darwin");
  assert.deepEqual(lines, []);
});
