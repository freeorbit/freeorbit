import assert from "node:assert/strict";
import { test } from "node:test";

import type { FoundService, Tell } from "@dealphabet/plugin-client";

import { accountsPart } from "./overviewParts.ts";

const row = (status: string) => ({ status }) as FoundService;
const told = { nobody: true, people: [] } as unknown as Tell;
const notYet = { nobody: false, people: [] } as unknown as Tell;

test("before a scan, Accounts has not started", () => {
  const part = accountsPart([], false, notYet);
  assert.equal(part.status, "Not started");
  assert.equal(part.services, "After the scan");
});

test("handled services count, and any status but to do is handled", () => {
  const part = accountsPart([row("done"), row("skipped"), row("todo")], true, notYet);
  assert.equal(part.status, "In progress");
  assert.equal(part.services, "2 of 3");
  assert.equal(part.servicesState, "progress");
});

test("Accounts is done only when the services and the people both are", () => {
  assert.equal(accountsPart([row("done")], true, notYet).done, false);
  assert.equal(accountsPart([row("todo")], true, told).done, false);
  const part = accountsPart([row("done")], true, told);
  assert.equal(part.done, true);
  assert.equal(part.status, "Done");
});
