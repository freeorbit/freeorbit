import assert from "node:assert/strict";
import { test } from "node:test";

import type { ToolUseState } from "@dealphabet/plugin-client";

import { hostOf, usesNote } from "./toolLines.ts";

const line = (over: Partial<ToolUseState>) =>
  ({ chosen: null, options: [], reach: "listed", ...over }) as ToolUseState;
const choice = { server: "http://127.0.0.1:8931/mcp", tool: "web_search" };

test("a line says the tool it uses, by its host", () => {
  assert.equal(usesNote(line({ chosen: choice })), "Uses web_search on 127.0.0.1.");
  assert.equal(hostOf("not an address"), "not an address");
});

test("a line with no tool names what stands in its way", () => {
  assert.match(usesNote(line({ reach: "assistantOff" })), /assistant on/);
  assert.match(usesNote(line({ reach: "noServers" })), /No tool server/);
  assert.match(usesNote(line({ reach: "notAnswering" })), /not answering/);
  assert.match(usesNote(line({ options: [choice] })), /Pick/);
  assert.match(usesNote(line({})), /fits/);
});
