import assert from "node:assert/strict";
import { test } from "node:test";

import { joinAnd } from "./format.ts";

test("words join with commas and a last and", () => {
  assert.equal(joinAnd([]), "");
  assert.equal(joinAnd(["name"]), "name");
  assert.equal(joinAnd(["name", "domains"]), "name and domains");
  assert.equal(joinAnd(["a", "b", "c"]), "a, b and c");
});
