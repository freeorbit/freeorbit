import assert from "node:assert/strict";
import { test } from "node:test";

import type { Manifest_Serialize } from "@freeorbit/plugin-client";

import { permissionLines } from "./permissionLines.ts";

// R-APP-35: each kind of install line is its own line, marked required or optional.
test("only an AI action or a tool line is optional", () => {
  const manifest = {
    accounts: [{ id: "source", label: "Source mailbox", access: "read-only", reason: "Read it." }],
    hosts: [],
    storage: [],
    ai_actions: [{ id: "explain", label: "Explain a row" }],
    tool_uses: [{ id: "search", kind: "search", label: "Search the web", sends: "Sends a name." }],
  } as unknown as Manifest_Serialize;
  const lines = permissionLines(manifest);
  assert.deepEqual(
    lines.map((line) => [line.id, line.optional]),
    [
      ["account:source", false],
      ["ai:explain", true],
      ["tool:search", true],
    ],
  );
});

test("a hand-over line is shown and is not optional", () => {
  const manifest = {
    accounts: [],
    hosts: [],
    storage: [],
    hands_over: [{ kind: "services", label: "Your services", fields: ["name", "domains"], from: [] }],
    takes: [{ kind: "notes", label: "Notes", fields: ["name"], from: ["uplink"] }],
    ai_actions: [],
    tool_uses: [],
  } as unknown as Manifest_Serialize;
  assert.deepEqual(
    permissionLines(manifest).map((line) => [line.id, line.optional, line.trailing]),
    [
      ["hands-over:services", false, "Local"],
      ["takes:notes", false, "Local"],
    ],
  );
});
