import assert from "node:assert/strict";
import { test } from "node:test";

import type { AssistantPanel, ChatState } from "@dealphabet/plugin-client";

import { modelPlace, whereItGoes } from "./panelNotes.ts";

const panel = (over: object) =>
  ({ cloud: false, onThisComputer: false, server: "ai.example", encrypted: true, ...over }) as unknown as AssistantPanel;
const chat = (tool: string | null) => ({ proposal: tool ? { toolInUse: true } : null }) as unknown as ChatState;

test("on this computer, nothing is sent, unless a tool is in use", () => {
  const here = panel({ onThisComputer: true });
  assert.equal(whereItGoes(here, chat(null)), "Runs on this computer. Nothing is sent anywhere.");
  assert.equal(whereItGoes(here, chat("search")), "Runs on this computer. The service name goes to your tool.");
  assert.equal(modelPlace(here), "This computer");
});

test("a cloud model names its host, and the tool too", () => {
  const cloud = panel({ cloud: true, onThisComputer: true });
  assert.equal(whereItGoes(cloud, chat(null)), "Runs at ai.example. What you ask goes there.");
  assert.equal(whereItGoes(cloud, chat("search")), "Runs at ai.example. What you ask goes there. The service name goes to your tool.");
  assert.equal(modelPlace(cloud), "Cloud");
});

test("another computer says when the text is not encrypted", () => {
  assert.equal(whereItGoes(panel({}), chat(null)), "What you ask goes to ai.example.");
  assert.equal(whereItGoes(panel({ encrypted: false }), chat(null)), "What you ask goes to ai.example and is not encrypted.");
  assert.equal(modelPlace(panel({})), "Another computer");
});
