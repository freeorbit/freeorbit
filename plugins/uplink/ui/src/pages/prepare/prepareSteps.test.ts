import assert from "node:assert/strict";
import { test } from "node:test";

import type { PrepareStatus, Setup } from "@freeorbit/plugin-client";

import { openingStep, prepareSteps, type StepId } from "./prepareSteps.ts";

const status = (over: object) => ({ phase: "none", mailFromGmail: false, ...over }) as unknown as PrepareStatus;
const step = (id: StepId, steps: ReturnType<typeof prepareSteps>) => steps.find((item) => item.id === id);
const gmail = (phase: string, connected: boolean) => status({ phase, mailFromGmail: true, gmail: { connected } });

test("Gmail over IMAP says where the connection stands, and that what was read stays", () => {
  const note = (from: PrepareStatus) => step("connect", prepareSteps(from, undefined, null, "connect"))?.note;
  assert.equal(note(gmail("ready", false)), "Disconnected. What was read stays.");
  assert.equal(note(gmail("ready", true)), "Connected with IMAP. Read-only.");
  assert.equal(note(gmail("failed", true)), "Could not read Gmail");
  assert.equal(note(gmail("reading", true)), "Reading Gmail…");
});

test("the provider step shows the pick, or that it is open", () => {
  assert.equal(step("choose", prepareSteps(null, "Proton", null, "connect"))?.note, "Proton");
  assert.equal(step("choose", prepareSteps(null, undefined, null, "choose"))?.note, "In progress");
  assert.equal(step("choose", prepareSteps(null, undefined, null, "size"))?.state, "none");
});

test("setup needs a provider, then waits, then shows the address", () => {
  const setup = { address: { address: "me@new.example" } } as unknown as Setup;
  assert.equal(step("setup", prepareSteps(null, undefined, null, "setup"))?.note, "Needs a provider picked.");
  assert.equal(step("setup", prepareSteps(null, "Proton", null, "setup"))?.state, "waiting");
  assert.equal(step("setup", prepareSteps(null, "Proton", setup, "setup"))?.note, "me@new.example");
});

test("the page opens on setup while the address waits, else on the size once the mail is read", () => {
  const waiting = { address: null } as unknown as Setup;
  const kept = { address: { address: "me@new.example" } } as unknown as Setup;
  const rows: [string, PrepareStatus, Setup | null, StepId][] = [
    ["nothing read, no provider", status({}), null, "connect"],
    ["read, no provider", status({ phase: "ready" }), null, "size"],
    ["a paused signup", status({ phase: "ready" }), waiting, "setup"],
    ["the address kept, still reading", status({ phase: "reading" }), kept, "connect"],
  ];
  for (const [what, from, setup, open] of rows) assert.equal(openingStep(from, setup), open, what);
});
