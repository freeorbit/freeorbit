import assert from "node:assert/strict";
import { test } from "node:test";

import { formatBytes, isWebAddress, percent } from "./format.ts";

test("a size counts in thousands, as core does", () => {
  assert.equal(formatBytes(999), "999 B");
  assert.equal(formatBytes(1_500), "2 KB");
  assert.equal(formatBytes(2_500_000), "2.5 MB");
  assert.equal(formatBytes(25_000_000), "25 MB");
  assert.equal(formatBytes(1_500_000_000), "1.5 GB");
});

test("a percent stops at 100, and an unknown total says so", () => {
  assert.equal(percent(1, 4), "25%");
  assert.equal(percent(9, 4), "100%");
  assert.equal(percent(1, 0), "Running");
});

test("only http and https are web addresses", () => {
  assert.ok(isWebAddress("https://help.example.test/a"));
  assert.ok(isWebAddress("http://help.example.test"));
  for (const address of ["javascript:alert(1)", "mailto:a@example.test", "file:///etc/passwd", "example.test"]) {
    assert.equal(isWebAddress(address), false, address);
  }
});
