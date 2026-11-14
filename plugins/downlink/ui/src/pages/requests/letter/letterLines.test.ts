import assert from "node:assert/strict";
import { test } from "node:test";

import { blanksLine, moveNoteLine } from "./letterLines.ts";

test("one blank is it, two are them, and the first word takes a capital (TEST-009)", () => {
  assert.equal(blanksLine(["your name"]), "Your name is still blank. You can send without it.");
  assert.equal(
    blanksLine(["the address you use with them", "your name"]),
    "The address you use with them and Your name are still blank. You can send without them.",
  );
});

test("the move note names the move, the law the letter was written under, and what to do", () => {
  // DR-02.7
  assert.equal(
    moveNoteLine({ country: "Germany", fromLaw: "UK GDPR", law: "GDPR" }),
    "You now live in Germany. This letter keeps your own words, written under UK GDPR. Check it, or use the template for GDPR.",
  );
  // DR-02.10
  assert.equal(
    moveNoteLine({ country: "Switzerland", fromLaw: "UK GDPR", law: null }),
    "You now live in Switzerland, which this version does not cover. This request is kept by hand, with no due date. Check the letter still says what you want.",
  );
  assert.equal(
    moveNoteLine({ country: "the Netherlands", fromLaw: null, law: "GDPR" }),
    "You now live in the Netherlands. This letter keeps your own words, written when this request was kept by hand. Check it, or use the template for GDPR.",
  );
});
