import assert from "node:assert/strict";
import { test } from "node:test";

import type { AssistantSettings, FoundModels, ModelOption, ModelStatus } from "@freeorbit/plugin-client";

import { downloadNote, modelNote, modelPlan, whereLabel, whereNote } from "./assistantNotes.ts";

const settings = (over: object = {}) =>
  ({ on: true, onThisComputer: true, cloudHost: null, defaultModel: null, ...over }) as unknown as AssistantSettings;
const found = (ollamaAnswering: boolean, choices: object[] = []) => ({ ollamaAnswering, choices }) as unknown as FoundModels;
const served = { id: "m", label: "m", downloaded: false, cloud: false };

test("the model note says what the app knows, in order", () => {
  assert.equal(modelNote(found(true), settings(), null, true), "Looking for models…");
  assert.match(modelNote(found(false), settings({ cloudHost: "ai.example" }), null, false), /Your local models stay/);
  assert.match(modelNote(found(true), settings(), "5 GB", false), /Remove frees 5 GB\./);
  assert.match(modelNote(found(false), settings(), null, false), /Start it, then check again/);
  assert.match(modelNote(found(false, [{ ...served, downloaded: true }]), settings(), null, false), /its models are not listed/);
  assert.match(modelNote(found(true), settings(), null, false), /has no models yet/);
});

test("the model note counts only what Ollama serves, and says where", () => {
  const two = found(true, [served, served, { ...served, cloud: true }, { ...served, downloaded: true }]);
  assert.match(modelNote(two, settings(), null, false), /^2 models found in Ollama on this computer\./);
  assert.match(modelNote(found(true, [served]), settings({ onThisComputer: false }), null, false), /^1 model found in Ollama at that address\./);
});

test("where it runs names the cloud first, and says nothing of the cloud while off", () => {
  assert.equal(whereNote(settings({ on: false, cloudHost: "ai.example" })), "A cloud model is a separate choice.");
  assert.match(whereNote(settings({ cloudHost: "ai.example" })), /goes to ai\.example\./);
  assert.equal(whereNote(settings()), "Nothing leaves this computer.");
  assert.equal(whereNote(settings({ onThisComputer: false })), "What you ask goes to the address below.");
  assert.equal(whereLabel(settings({ cloudHost: "ai.example" })), "In the cloud");
  assert.equal(whereLabel(settings({ onThisComputer: false })), "Another computer");
});

test("the download list offers the pick, then the recommended, then the first", () => {
  const status = (options: object[]) => ({ options }) as unknown as ModelStatus;
  const a = { id: "a", downloaded: false, recommended: false, sizeLabel: "1 GB" };
  const b = { id: "b", downloaded: false, recommended: true, sizeLabel: "2 GB" };
  const c = { id: "c", downloaded: true, recommended: false, sizeLabel: "3 GB" };
  const options = status([a, b, c]);
  assert.equal(modelPlan(found(true), settings(), options, "a").option?.id, "a");
  assert.equal(modelPlan(found(true), settings(), options, null).option?.id, "b");
  assert.equal(modelPlan(found(true), settings(), status([a, c]), "c").option?.id, "a");
});

test("only the chosen downloaded model can be removed, and it says what that frees", () => {
  const status = { options: [{ id: "c", downloaded: true, sizeLabel: "3 GB" }] } as unknown as ModelStatus;
  const choices = found(true, [{ ...served, id: "c", downloaded: true }]);
  const plan = modelPlan(choices, settings({ defaultModel: "c" }), status, null);
  assert.equal(plan.canRemove, true);
  assert.equal(plan.freed, "3 GB");
  assert.equal(modelPlan(choices, settings(), status, null).canRemove, false);
});

test("the Download note warns, never blocks, when memory or disk is short (APP-13.11, D-APP-061)", () => {
  const option = {
    id: "m",
    label: "Model",
    sizeLabel: "5.2 GB",
    memoryLabel: "about 8 GB",
    recommended: true,
    downloaded: false,
    shortOfMemory: false,
    shortOfDisk: false,
  } as ModelOption;
  assert.ok(!downloadNote(option).includes("less"));
  assert.match(downloadNote({ ...option, shortOfMemory: true }), /less memory than that/);
  assert.match(downloadNote({ ...option, shortOfDisk: true }), /less free space than the 5\.2 GB download/);
});
