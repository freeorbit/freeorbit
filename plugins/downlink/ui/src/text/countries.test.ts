import assert from "node:assert/strict";
import { test } from "node:test";

import type { CountryChoice, Residence } from "@freeorbit/plugin-client";

import { readPick, residenceStep } from "./countries.ts";

const law = { id: "gdpr", name: "GDPR", fullName: "", ruleWords: "", extensionWords: "" };
const regulator = { name: "R", complaintPage: "https://r.test" };
const choices = [
  { code: "NL", name: "Netherlands", inSentence: "the Netherlands", law, regulator, states: [] },
  {
    code: "DE",
    name: "Germany",
    inSentence: "Germany",
    law,
    regulator: null,
    states: [{ code: "DE-BY", name: "Bavaria", regulator }],
  },
  { code: "CA", name: "Canada", inSentence: "Canada", law: null, regulator: null, states: [] },
] as unknown as CountryChoice[];

test("a country with states is ready only once a state is picked (DR-02)", () => {
  // R-DR-86
  assert.equal(readPick(choices, "DE", "").ready, false);
  const pick = readPick(choices, "DE", "DE-BY");
  assert.equal(pick.ready, true);
  assert.equal(pick.useLabel, "Use Germany, Bavaria");
});

test("a state left over from another country is ignored", () => {
  const pick = readPick(choices, "NL", "DE-BY");
  assert.equal(pick.state, null);
  assert.equal(pick.useLabel, "Use the Netherlands");
});

test("a country not covered can still be picked, and nothing is ready before a pick", () => {
  assert.equal(readPick(choices, "CA", "").ready, true);
  assert.equal(readPick(choices, "", "").ready, false);
});

test("the Where you live step reads the same on every page", () => {
  const lives = (over: object) =>
    ({ country: "DE", countryName: "Germany", state: null, stateName: null, law, regulator, ...over }) as Residence;
  assert.deepEqual(residenceStep(null), { note: "Not started", state: "none" });
  assert.deepEqual(residenceStep(null, "covered"), { note: "In progress", state: "progress" });
  assert.deepEqual(residenceStep(null, "uncovered"), { note: "Not covered yet", state: "waiting" });
  assert.deepEqual(residenceStep(lives({ law: null, countryName: "Canada" })), {
    note: "Not covered yet",
    state: "waiting",
  });
  assert.deepEqual(residenceStep(lives({ state: "DE-BY", stateName: "Bavaria" })), {
    note: "Germany, Bavaria",
    state: "done",
  });
});
