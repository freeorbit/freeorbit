import assert from "node:assert/strict";
import { test } from "node:test";

import { compare, routeFor } from "./sweep.mjs";

test("a scenario opens where its journey was left", () => {
  assert.equal(routeFor("degoogle-gmail|move\n"), "#/plugins/degoogle-gmail/move");
  assert.equal(routeFor(""), "#/catalog");
});

test("only a new picture is listed, once per look", () => {
  const result = compare([
    { name: "same", hash: "a", accepted: "a" },
    { name: "changed", hash: "b", accepted: "old" },
    { name: "repeats-changed", hash: "b", accepted: "older" },
    { name: "added", hash: "c", accepted: null },
    { name: "repeats-added", hash: "c", accepted: null },
  ]);
  assert.deepEqual(result, { added: ["added"], changed: ["changed"], same: 1, repeats: 2 });
});
