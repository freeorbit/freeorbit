import assert from "node:assert/strict";
import { test } from "node:test";

import type { Person, Tell } from "@freeorbit/plugin-client";

import { draftLine, messageRefused, searchPeople, tellHelp, tellPeople } from "./tellParts.ts";

const person = (name: string, email: string | null, picked = false, outcome: string | null = null) =>
  ({ name, email, picked, outcome }) as unknown as Person;

test("a draft says where it goes, and when that is not encrypted", () => {
  assert.match(draftLine(true, null, false), /runs on this computer/);
  assert.match(draftLine(false, "ai.example", true), /to ai\.example\.$/);
  assert.match(draftLine(false, "ai.example", false), /to ai\.example, not encrypted\.$/);
});

test("search matches a name or an address, and ignores case and spaces", () => {
  const people = [person("Ana Li", "ana@example.org"), person("Bo", null)];
  assert.equal(searchPeople(people, "  ").length, 2);
  assert.deepEqual(searchPeople(people, " ANA ").map((p) => p.name), ["Ana Li"]);
  assert.deepEqual(searchPeople(people, "example").map((p) => p.name), ["Ana Li"]);
  assert.deepEqual(searchPeople(people, "bo").map((p) => p.name), ["Bo"]);
});

test("a person with no address cannot be picked into the counts", () => {
  const tell = { people: [person("A", "a@example.org", true), person("B", null, true), person("C", "c@example.org")] };
  const { withEmail, picked, pending, noEmail } = tellPeople(tell as unknown as Tell);
  assert.equal(withEmail.length, 2);
  assert.equal(picked.length, 1);
  assert.equal(pending.length, 1);
  assert.equal(noEmail, 1);
});

test("someone already sent to is no longer pending", () => {
  const tell = { people: [person("A", "a@example.org", true, "sent"), person("B", "b@example.org", true, "failed")] };
  assert.deepEqual(tellPeople(tell as unknown as Tell).pending.map((p) => p.name), ["B"]);
});

test("the help names the site when the user sends, and the address when the app does", () => {
  assert.match(tellHelp(true, "Proton", "me@new.example"), /cannot send from Proton/);
  assert.match(tellHelp(false, "Proton", "me@new.example"), /from me@new\.example/);
});

// GM-20.8, GM-20.9
test("a blank or blanks-only subject or message is refused, with the reason", () => {
  assert.equal(messageRefused("New address", "Hi"), null);
  assert.equal(messageRefused("", "Hi"), "Write a subject before sending.");
  assert.equal(messageRefused("New address", " \n\t "), "Write a message before sending.");
  assert.equal(messageRefused("   ", ""), "Write a subject and a message before sending.");
});
