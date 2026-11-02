import assert from "node:assert/strict";
import { test } from "node:test";

import type { Manifest_Serialize } from "@dealphabet/plugin-client";

import { permissionLines } from "./permissionLines.ts";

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
