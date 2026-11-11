import assert from "node:assert/strict";
import { test } from "node:test";

import { filterOptions, startsGroup } from "./selectOptions.ts";

const options = [
  { value: "AT", label: "Austria", group: "Covered: GDPR" },
  { value: "DE", label: "Germany", group: "Covered: GDPR" },
  { value: "GB", label: "United Kingdom", group: "Covered: UK GDPR" },
  { value: "AX", label: "Åland Islands", group: "Other countries" },
  { value: "NG", label: "Nigeria", group: "Other countries" },
];

test("search keeps matches in their order, ignoring case and accents", () => {
  assert.deepEqual(
    filterOptions(options, "GER").map((option) => option.value),
    ["DE", "NG"],
  );
  assert.deepEqual(
    filterOptions(options, "aland").map((option) => option.value),
    ["AX"],
  );
  assert.equal(filterOptions(options, "  ").length, options.length);
  assert.equal(filterOptions(options, "zzz").length, 0);
});

test("a heading goes above the first option of each group, and only of a group with matches", () => {
  const shown = filterOptions(options, "ger");
  assert.deepEqual(
    shown.map((_, index) => startsGroup(shown, index)),
    [true, true],
  );
  assert.deepEqual(
    options.map((_, index) => startsGroup(options, index)),
    [true, false, true, true, false],
  );
  assert.equal(startsGroup([{ value: "a", label: "A" }], 0), false);
});
