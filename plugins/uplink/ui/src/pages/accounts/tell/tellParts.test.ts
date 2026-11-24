import assert from "node:assert/strict";
import { test } from "node:test";

import type { Person, Tell } from "@freeorbit/plugin-client";

import { draftLine, messageRefused, searchPeople, settleRead, tellHelp, tellPeople, withPicks, writtenPicks, type PendingPick } from "./tellParts.ts";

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
  assert.deepEqual(searchPeople(people, " ANA ").map((p) => p.person.name), ["Ana Li"]);
  assert.deepEqual(searchPeople(people, "example").map((p) => p.person.name), ["Ana Li"]);
  assert.deepEqual(searchPeople(people, "bo").map((p) => p.person.name), ["Bo"]);
});

// PERF-064: a row's key came from its place in the filtered list, so each
// keystroke gave rows new keys and remounted them.
test("a row keeps its key whatever the search", () => {
  const people = [person("Ana Li", "ana@example.org"), person("Bo", null), person("Cy", "cy@example.org")];
  const all = new Map(searchPeople(people, "").map((p) => [p.person.name, p.key]));
  for (const shown of searchPeople(people, "cy")) assert.equal(shown.key, all.get(shown.person.name));
  assert.equal(new Set(all.values()).size, 3);
});

// PERF-066, D-GM-182: a tick shows at once, and the people it leaves alone
// keep their objects, so only the ticked row redraws.
test("a pick flips only the people it names, or everyone with an address", () => {
  const tell = { people: [person("A", "a@example.org"), person("B", null), person("C", "c@example.org", true)] } as unknown as Tell;
  const one = withPicks(tell, ["a@example.org"], true);
  assert.deepEqual(one.people.map((p) => p.picked), [true, false, true]);
  assert.equal(one.people[1], tell.people[1]);
  assert.equal(one.people[2], tell.people[2]);
  assert.deepEqual(withPicks(tell, null, true).people.map((p) => p.picked), [true, false, true]);
  assert.deepEqual(withPicks(tell, null, false).people.map((p) => p.picked), [false, false, false]);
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

// ERR-088: a read that began before a tick's write landed brought the old
// pick back, and the row flickered until the next read, up to 500 ms later.
test("a read that began before a tick's write keeps the tick, and a later read retires it", () => {
  const before = { people: [person("A", "a@example.org"), person("B", "b@example.org")] } as unknown as Tell;
  const second: PendingPick = { seq: 2, emails: ["b@example.org"], picked: true, written: false };
  const stale = settleRead(before, [second], writtenPicks([second]));
  assert.deepEqual(stale.tell.people.map((p) => p.picked), [false, true]);
  assert.equal(stale.pending.length, 1);

  const written = { ...second, written: true };
  const after = { people: [person("A", "a@example.org"), person("B", "b@example.org", true)] } as unknown as Tell;
  const fresh = settleRead(after, [written], writtenPicks([written]));
  assert.deepEqual(fresh.tell.people.map((p) => p.picked), [false, true]);
  assert.equal(fresh.pending.length, 0);
});

// UI-031, D-GM-180: after a send with failures, one person picked since and
// one a paused send did not reach: a retry sends to all four left, not only
// the two it failed for (TEST-059: the rule's test sits with the rule).
test("everyone picked and not yet sent is pending, the failed among them", () => {
  const people = [
    person("Ada", "ada@example.org", true, "sent"),
    person("Zoe", "zoe@example.org", true, "failed"),
    person("Hanako", "hanako@example.org", true, "failed"),
    person("Ola", "ola@example.org", true),
    person("Jurgen", "jurgen@example.org", true),
    person("Kim", "kim@example.org"),
  ];
  const { pending, failed, sent } = tellPeople({ people });
  assert.deepEqual(pending.map((p) => p.name), ["Zoe", "Hanako", "Ola", "Jurgen"]);
  assert.equal(failed.length, 2);
  assert.equal(sent.length, 1);
});
