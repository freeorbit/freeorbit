import assert from "node:assert/strict";
import { test } from "node:test";

import type { FindRow } from "@freeorbit/plugin-client";

import { capCents, dollars, ticked } from "./guidesText.ts";

// D-GM-120: $0.10 to $100, rounded to cents; outside is refused.
// GM-37.2: the cap the confirmation takes.
test("the cap takes ten cents to a hundred dollars, rounded to cents", () => {
  for (const [typed, cents] of [
    ["$5.00", 500],
    ["5", 500],
    ["0.10", 10],
    ["100", 10_000],
    ["2.345", 235],
    ["0.09", null],
    ["0.004", null],
    ["100.01", null],
    ["five", null],
    ["", null],
  ] as const) {
    assert.equal(capCents(typed), cents, typed);
  }
});

function row(estimateCents: number, isTicked: boolean, held: string | null = null): FindRow {
  return {
    organization: `o${estimateCents}`,
    name: "",
    category: "",
    categoryId: "",
    tasks: [],
    why: "",
    estimateCents,
    ticked: isTicked,
    held,
  };
}

// GM-36.6: the total counts the ticked rows only.
// GM-37.2: the estimated total the confirmation shows.
test("the total counts ticked rows that are not held", () => {
  assert.deepEqual(ticked([row(6, true), row(8, false), row(8, true), row(9, true, "Marked done")]), {
    count: 2,
    cents: 14,
  });
  assert.equal(dollars(93), "$0.93");
});
