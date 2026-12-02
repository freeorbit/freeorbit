import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import { SECTIONS, sectionOf } from "./sections.ts";

test("Settings' six sections, in order, and an unknown address opens General (APP-45)", () => {
  assert.deepEqual(
    SECTIONS.map((section) => section.label),
    ["General", "Appearance", "Assistant", "Data", "Updates", "About"],
  );
  assert.equal(sectionOf("assistant").label, "Assistant");
  assert.equal(sectionOf("nowhere").id, "general");
  assert.equal(sectionOf(undefined).id, "general");
});

const ROOT = join(import.meta.dirname, "../../../../..");
const DIRS = ["apps/desktop/src", "crates/core/src", "plugins", "site/src/pages", "README.md"];
const KINDS = /\.(ts|tsx|rs|md|astro)$/;

function files(path: string): string[] {
  const full = join(ROOT, path);
  if (KINDS.test(path)) return [full];
  return readdirSync(full, { recursive: true })
    .map(String)
    .filter((name) => KINDS.test(name) && !name.includes("node_modules") && !name.includes("bindings"))
    .map((name) => join(full, name));
}

// MOD-373: a message that sends the user to "Settings, Data" or "Settings,
// under Assistant" names a section the list has, so a renamed section is
// caught here, not by a user who cannot find it.
test("every Settings section a message names is one the list has", () => {
  const labels = new Set<string>(SECTIONS.map((section) => section.label));
  const named = new Map<string, string>();
  for (const file of DIRS.flatMap(files)) {
    for (const match of readFileSync(file, "utf8").matchAll(/(?<![A-Za-z])Settings, (?:under )?([A-Z][a-z]+)/g)) {
      named.set(match[1]!, file.slice(ROOT.length + 1));
    }
  }
  assert.ok(named.size > 0, "the scan finds the messages");
  for (const [label, file] of named) assert.ok(labels.has(label), `${file} names Settings, ${label}, which is no section`);
});
