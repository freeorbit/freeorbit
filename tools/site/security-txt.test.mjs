import { test } from "node:test";
import assert from "node:assert/strict";
import { NOTICE_DAYS, daysLeft, expires, siteExpires } from "./security-txt.mjs";

test("reads the Expires line", () => {
  const date = expires("Contact: mailto:a@b.c\nExpires: 2027-11-29T00:00:00.000Z\n");
  assert.equal(date.toISOString(), "2027-11-29T00:00:00.000Z");
});

test("a missing or unreadable Expires is null", () => {
  assert.equal(expires("Contact: mailto:a@b.c\n"), null);
  assert.equal(expires("Expires: soon\n"), null);
});

test("counts whole days left, negative once past", () => {
  const date = new Date("2027-11-29T00:00:00Z");
  assert.equal(daysLeft(date, new Date("2027-10-30T00:00:00Z")), 30);
  assert.equal(daysLeft(date, new Date("2027-11-30T00:00:00Z")), -1);
});

test("freeorbit.org's security.txt is renewed before it lapses (D-APP-168)", () => {
  const date = siteExpires();
  assert.ok(date, "site/public/.well-known/security.txt has no readable Expires line");
  const left = daysLeft(date);
  assert.ok(
    left > NOTICE_DAYS,
    `security.txt expires ${date.toISOString().slice(0, 10)}, in ${left} days: move Expires a year on (D-APP-168)`,
  );
});
