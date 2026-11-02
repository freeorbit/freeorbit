import assert from "node:assert/strict";
import { test } from "node:test";

import type { JourneyPlace, PluginSummary_Serialize as PluginSummary } from "@dealphabet/plugin-client";

import type { PermissionLine } from "../permissionLines.ts";
import { lineDeclined, moveDetail, pluginNote } from "./catalogParts.ts";

const plugin = (over: object) =>
  ({
    installed: true,
    enabled: true,
    new_lines: [],
    declined_ai_actions: [],
    manifest: { id: "p", summary: "Summary" },
    ...over,
  }) as unknown as PluginSummary;
const place = (part: string, item: string | null = null) => ({ pluginId: "p", part, item }) as JourneyPlace;
const line = (id: string, optional: boolean) => ({ id, optional }) as PermissionLine;

test("a line picked here shows as declined, before or after install", () => {
  assert.equal(lineDeclined(plugin({ installed: false }), line("ai:x", true), new Set(["ai:x"])), true);
  assert.equal(lineDeclined(plugin({ installed: false }), line("ai:x", true), new Set()), false);
});

test("an AI action declined at install stays declined once installed", () => {
  const off = plugin({ declined_ai_actions: ["x"] });
  assert.equal(lineDeclined(off, line("ai:x", true), new Set()), true);
  assert.equal(lineDeclined(off, line("ai:x", false), new Set()), false);
  assert.equal(lineDeclined(plugin({ installed: false, declined_ai_actions: ["x"] }), line("ai:x", true), new Set()), false);
});

test("the move says where it left off, in this plugin only", () => {
  const label = (part: string) => (part === "move" ? "Move" : undefined);
  assert.equal(moveDetail(null, "p", label), "Not started.");
  assert.equal(moveDetail(place("move"), "other", label), "Not started.");
  assert.equal(moveDetail(place(""), "p", label), "Left off on the overview.");
  assert.equal(moveDetail(place("move"), "p", label), "Left off on Move.");
  assert.equal(moveDetail(place("move", "Mail"), "p", label), "Left off on Move, at Mail.");
  assert.equal(moveDetail(place("gone"), "p", label), "Left off on gone.");
});

test("the list line puts a pending OK before off, and off before a move", () => {
  const here = place("move");
  assert.equal(pluginNote(plugin({ new_lines: ["a"], enabled: false }), here), "Needs your OK. Your data is kept.");
  assert.equal(pluginNote(plugin({ enabled: false }), here), "Turned off. Your data is kept.");
  assert.equal(pluginNote(plugin({}), here), "Your move is in progress.");
  assert.equal(pluginNote(plugin({}), null), "Summary");
});
