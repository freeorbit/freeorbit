import assert from "node:assert/strict";
import { test } from "node:test";

import type { FoundService } from "@dealphabet/plugin-client";

import { dayLabel, rowLine, splitServer } from "./format.ts";

test("a day reads as a day and a month", () => {
  assert.equal(dayLabel("2026-11-02"), "2 November");
});

test("a typed server keeps its port", () => {
  assert.deepEqual(splitServer("imap.example.test:1143"), { host: "imap.example.test", port: 1143 });
  assert.equal(splitServer("imap.example.test").host, "imap.example.test");
});

test("a row says its kinds, then which guide it has", () => {
  const row = (guide: string, kinds: string[]) => ({ kinds, guide, added: false }) as unknown as FoundService;
  assert.match(rowLine(row("yours", ["receipt"])), /Your own guide\./);
  assert.match(rowLine(row("none", ["receipt"])), /No guide yet\./);
});
