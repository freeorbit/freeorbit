import assert from "node:assert/strict";
import { test } from "node:test";

import { MAX_DRAFT, draftSubject, mailDraft } from "./mailDraft.ts";

test("a draft is addressed to the privacy email, with the letter encoded and line breaks kept (DR-08)", () => {
  const { address, bodyLeftOut } = mailDraft("privacy@streamly.example", "Data protection request", "Dear Streamly,\nMałgorzata Kühn");
  assert.equal(bodyLeftOut, false);
  assert.ok(address.startsWith("mailto:privacy@streamly.example?subject=Data%20protection%20request&body="));
  assert.ok(address.includes("Dear%20Streamly%2C%0D%0AMa%C5%82gorzata%20K%C3%BChn"));
});

test("a letter too long for a mail draft opens with the subject only, never cut short", () => {
  const long = "Ω".repeat(400);
  const { address, bodyLeftOut } = mailDraft("a@b.example", "S", long);
  assert.equal(bodyLeftOut, true);
  assert.ok(!address.includes("body="));
  assert.ok(address.length <= MAX_DRAFT);
});

test("the subject names what is asked", () => {
  assert.equal(draftSubject(["A copy of my data", "Delete my data"]), "Data protection request: a copy of my data, delete my data");
});
