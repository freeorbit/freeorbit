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

// The whole draft address, as RFC 6068 writes it, before any is left out.
function whole(to: string, subject: string, body: string): string {
  return `mailto:${to}?subject=${encodeURIComponent(subject)}&body=${encodeURIComponent(body.replace(/\r?\n/g, "\r\n"))}`;
}

// A body whose whole draft address is exactly `length` characters, from
// repeats of `unit`, padded with ASCII letters to land on it.
function bodyFor(to: string, subject: string, length: number, unit: string): string {
  let body = "Dear Moss & Pike,\n";
  for (const next of unit.repeat(length)) {
    if (whole(to, subject, body + next).length > length) break;
    body += next;
  }
  while (whole(to, subject, body).length < length) body += "x";
  return body;
}

// The `mailto-draft` input classes of the test data's formats.md (DR-08,
// R-DR-41, R-DR-69, R-DR-70): each row names its class.
test("each mailto-draft class opens as its row says", () => {
  const to = "privacy@mosspike.test";
  const subject = "Request for a copy of my personal data";
  const names = "Małgorzata Kühn Ζωή Παπαδοπούλου محمد العلي 김민준 Zoë ";
  const rows: { cls: string; length: number; unit: string; opens: boolean }[] = [
    { cls: "At the limit", length: MAX_DRAFT, unit: "SYNTHETIC letter text ", opens: true },
    { cls: "At the limit", length: MAX_DRAFT, unit: names, opens: true },
    { cls: "Past the limit", length: MAX_DRAFT + 1, unit: "SYNTHETIC letter text ", opens: false },
    { cls: "Past the limit", length: MAX_DRAFT + 1, unit: names, opens: false },
  ];
  for (const { cls, length, unit, opens } of rows) {
    const body = bodyFor(to, subject, length, unit);
    assert.equal(whole(to, subject, body).length, length, `${cls}: the whole URI is ${length}`);
    const { address, bodyLeftOut } = mailDraft(to, subject, body);
    assert.equal(bodyLeftOut, !opens, cls);
    assert.equal(address.includes("&body="), opens, cls);
  }
  const reserved = { subject: "Data & you? 100% #1 = a+b ☕", body: "Line one & two?\n100% sure #hash = a+b\nEmoji 🚀 and مرحبا \u202Eabc" };
  const { address } = mailDraft(to, reserved.subject, reserved.body);
  const query = new URLSearchParams(address.slice(address.indexOf("?") + 1).replace(/\+/g, "%2B"));
  assert.equal(query.get("subject"), reserved.subject, "Reserved and non-ASCII characters: subject");
  assert.equal(query.get("body"), reserved.body.replace(/\n/g, "\r\n"), "Reserved and non-ASCII characters: body");
  assert.ok(address.includes("%0D%0A"), "line breaks as %0D%0A");
});

test("the subject names what is asked", () => {
  assert.equal(draftSubject(["A copy of my data", "Delete my data"]), "Data protection request: a copy of my data, delete my data");
});
