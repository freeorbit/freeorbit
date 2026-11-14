import assert from "node:assert/strict";
import { test } from "node:test";

import type { Due } from "@freeorbit/plugin-client";

import { dueLine } from "./sendLines.ts";

const due = { received: "2026-06-04", receivedIsGuess: true, due: "2026-07-06" } as Due;

test("email and forms count from the day sent, post from a guessed arrival (DR-08, DR-09)", () => {
  // C-DR-167
  assert.equal(
    dueLine(false, { ...due, received: "2026-11-05", due: "2026-12-07" }, "email", true),
    "Today. For email and web forms, the company gets it the same day, so it is due 7 Dec 2026.",
  );
  assert.equal(dueLine(false, due, "post", false), "By post it should arrive by 4 Jun 2026, a guess, so it is due 6 Jul 2026.");
});

test("a request by hand has no due date, and nothing is said before the due date is known", () => {
  assert.equal(dueLine(true, null, "email", false), "No due date is worked out for a request by hand.");
  assert.equal(dueLine(false, null, "email", true), "Today.");
});
