// D-APP-081, TYPES-001: the desktop app sends changed data under the event
// name the plugin client listens for, and with the shape it reads. A
// mismatch would compile on both sides and only fail at run time.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const read = (path) => readFileSync(join(root, path), "utf8");

test("the event name is the same on both sides", () => {
  const sent = read("apps/desktop/src-tauri/src/lib.rs").match(/pub const DATA_CHANGED: &str = "([^"]+)";/)?.[1];
  const heard = read("packages/plugin-client/src/live.ts").match(/export const DATA_CHANGED = "([^"]+)";/)?.[1];
  assert.ok(sent, "lib.rs names the event");
  assert.equal(heard, sent);
});

test("a change has the fields the client reads, as core sends them", () => {
  const core = read("crates/core/src/changes.rs").match(/pub struct Changed \{([^}]*)\}/)?.[1] ?? "";
  const client = read("packages/plugin-client/src/changes.ts").match(/export interface Changed \{([^}]*)\}/)?.[1] ?? "";
  const fields = (body) => [...body.matchAll(/(?:pub )?(\w+):/g)].map((m) => m[1]).sort();
  assert.deepEqual(fields(client), fields(core));
});
