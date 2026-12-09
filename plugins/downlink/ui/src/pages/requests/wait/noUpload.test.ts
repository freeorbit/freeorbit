import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";

// R-DR-75, DR-11.5: the Wait step never takes a file, so proof of who I am
// can never be uploaded or kept. Every Wait screen is drawn from this folder.
test("no Wait screen has a file input or a drop target (R-DR-75, DR-11.5)", () => {
  const folder = new URL(".", import.meta.url);
  const files = readdirSync(folder).filter((name) => name.endsWith(".tsx"));
  assert.ok(files.length > 5, "the Wait step's files are here");
  for (const name of files) {
    const text = readFileSync(new URL(name, folder), "utf8");
    assert.doesNotMatch(text, /type=["{]?\s*["']?file\b/, `${name} has a file input`);
    assert.doesNotMatch(text, /\bon(Drop|DragOver)\b/, `${name} takes a dropped file`);
  }
});
