import assert from "node:assert/strict";
import { test } from "node:test";

import { keepLetter } from "./keepLetter.ts";

test("a failed save is not marked kept, so the next keep tries again (ERR-015)", async () => {
  const kept = { current: "template" };
  const saved: string[] = [];
  let fail = true;
  const save = async (text: string) => {
    if (fail) throw new Error("disk full");
    saved.push(text);
  };
  await assert.rejects(keepLetter(kept, "my edit", save));
  assert.equal(kept.current, "template");
  fail = false;
  await keepLetter(kept, "my edit", save);
  assert.deepEqual(saved, ["my edit"]);
  assert.equal(kept.current, "my edit");
  // The same text, or a blank one, is not saved again. DR-07.11
  await keepLetter(kept, "my edit", save);
  await keepLetter(kept, "  ", save);
  assert.deepEqual(saved, ["my edit"]);
});
